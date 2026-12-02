# 394 · 拦截面地图、屏蔽规则与信息通道（代码 + 真机，2026-12-03）

- loader（采集时）：`59773c63f4…`（1328640 B，rev 51，从当前 HEAD 重编）。
  **这一版没出厂**：全新初始化后 gnome-shell 首帧 SIGSEGV（退出码 139），已于
  12-03 07:0x 回退。出厂是 `eb7c16f5…`（同尺寸 = `e48863c^` 的树 + `stat()` errno 修复）。
  拦截面本身不变，下面的地图 / 屏蔽规则 / 日志通道在 `eb7c16f5` 上同样成立。
- 设备：RMX3357（天玑 MT6893，Mali-G77，Android 13，kernel 4.19.191，4 KiB 页），
  release 包 `com.linuxhub.myth`
- 本文只写**这一版截图/命令能对上的东西**：拦了什么、屏蔽了什么、日志从哪出来。
  没验过的不写。

## 1 · 拦截面：一个进程里到底有几层

```
guest 程序
   │  ① 动态符号（GOT/PLT）  → 217 个 interposed 符号，libld.so 内嵌 shim 直接接管
   │  ② 裸 syscall（svc #0） → 20 个号在 seccomp 里被拦下，回到 shim 自己答
   │  ③ 触不到的系统调用     → SIGSYS → 按号回 ENOSYS（不是崩，是「这台机器没有」）
   ▼
Android 内核
```

构建期 `build-embedded-loader.sh` 打印的布局（这一版）：

```
"externs": 75, "interposed": 217,
"shim_span": 1048576, "out_size": 1328640
```

- **① 符号级**：`stat/lstat/fstatat/statx/open/openat/access/faccessat/readlink/...`
  等 217 个入口。`openat()` 这种还在成功返回前恢复 `entry_errno`（
  §27/证据 393 的 `stat` 修复抄的就是这条）。
- **② 裸号级**：`statx`(291)、`newfstatat`(79)、`openat`(56)、`faccessat`(48/439)、
  `readlinkat`(78)、`unlinkat`(35)、`mkdirat`(34)、`mknodat`(33)、`symlinkat`(36)、
  `linkat`(37)、`renameat`(38)/`renameat2`(276)、`fchmodat`(53)、`fchownat`(54)、
  `utimensat`(88)、`truncate`(45)、`chdir`(49)、`statfs`(43)、`execveat`(281)、
  `syscall()` 本身 —— 共 20 个。存在的理由很具体：libuv 这类库**直接发号**，
  绕开 libc 桩就等于绕开 shim；不补这一层，`node` 看到的是安卓宿主文件系统。
- **③ 屏蔽级**：`sigsys_answer()` 里 20 多个号的表白名单（`set_robust_list`、
  `membarrier`、`rseq`、`clone3`、`openat2`、`close_range`、`faccessat2`、
  `pidfd_*`、`io_uring_*`、`mount_setattr`、`landlock_*`、`memfd_secret` …）。
  这些在 Android 的 seccomp 上是 `EPERM`/`SIGSYS`，而它们的**文档语义**就是
  「没有这个调用就回退」；回 `ENOSYS` 才是老内核该有的样子，glibc/Go/Node
  各自都有回退路径。`NR_SIGSYS=enosys` 只是把这套行为整体打开的实验开关。

## 2 · 屏蔽 / 改写：不是「全放行」，也不是「全拒绝」

| 面 | 做法 | 目的 |
|---|---|---|
| 宿主路径 | 图外路径一律 `ENOENT`（`/data/local/tmp/...` 在 guest 里看不见） | 容器视图自洽 |
| 挂载表 | `/run/husk/mounts` 过滤后交给 guest，读取按批节流（128 次一读，`NR_MNT_EVERY` 可调） | 不让 guest 看见宿主挂载布局，同时不为此每次 open+read |
| `/proc` | `virt_open()` 合成 memfd；`stat`/`statx` 用 `/proc/self/fd/<n>` 对同一 inode 回答 | LibreOffice 这类会先 `stat /proc/version` 再读的程序不再误判「/proc 没挂」 |
| 设备节点 | DRM 假节点按 GPU 家族合成 `st_rdev`；`/dev/video*` 走 v4l2 直通 | 让 Mesa/相机拿到「像真的」元数据，同时不真开宿主设备 |
| 身份 | uid/gid 由 shim 回答（`NR_FAKE_UID` / `NR_FAKE_ROOT`），`su`/`sudo` 走 `husk-su` | 容器里 root 是同一个应用 uid，setuid 位不起作用，所以提权必须自己做 |
| 写权限 | `openat(O_WRONLY)` 撞 `EACCES` 时临时放宽属主写、装完 fd 立刻还原 0440 | dpkg 按包清单恢复权限，不被我们的「容器里没有真 root」卡住 |

## 3 · 信息通道（一）：shim 的调试日志

`NR_DEBUG=1` 时，shim 把路径级事件写进 **`$NR_ROOTFS/tmp/nr-exec.log`**
（`dbg_file()`，`O_WRONLY|O_CREAT|O_APPEND`，0644；`NR_DEBUG2` 再开逐条细节）。
内容形如：

```
openat widened owner write /usr/share/doc/...
openat denied errno=13 flags=0o241 /etc/shadow
statx EINVAL ...
```

不开 `NR_DEBUG` 时这条路径完全不写 —— 判断成本是一次 `env_lookup`，进程内只做一次并缓存。

## 4 · 信息通道（二）：`/dev/log` 与 `husk-logd`

guest 里 `syslog(3)` 连的是 `AF_UNIX SOCK_DGRAM` 的 `/dev/log`；没有监听者时，
dbus-daemon / pipewire / 任何用标准 helper 的守护进程**一条日志都发不出去**
（旧状态：`syslog() unusable`）。`husk-logd <guest-root>` 就是这个 sink：`no_std`、
静态、零 libc、自己拼宿主路径，所以它能在 shim 的路径翻译「还没就位」时先起来。

## 5 · 这一版真机对得上的结论

| 项 | 证据 |
|---|---|
| `stat` 成功不再留 `errno=ENOENT` → dpkg/alternatives 恢复 | 证据 393 §5（`apt-get install node-babel7` 干净收尾、`babeljs-7` 7.20.7、真实转译可执行） |
| 单次 `stat` 3.77 µs（同机同 harness，旧 loader 19.13 µs） | `docs/BENCHMARKS.md` §2026-12-03 复核 |
| 桌面渲染（**改判**） | 06:23 / 06:27 那两张截图跑的是**恢复出来的旧容器**，不是全新初始化。同一版 loader 在全新初始化的容器上首帧 SIGSEGV(139)，已回退 `eb7c16f5`——见 `LEDGER.md` §28 |
| 裸 syscall 覆盖 20 个号 | 证据 384（`NR_NOCACHE=1` 关缓存可现场复现旧列） |

## 6 · 已知没做好的（归 0.0.40）

- `lstat`/`stat` 在**部分符号链**上仍误报 ENOENT（`/etc/alternatives/babeljs` 的
  `lstat`、`/usr/bin/babeljs` 的 `stat`）。`execve` 走链正常，`--install` 正常，
  只有 `--query/--display` 会打一行 EINVAL 警告。发版前不动。
- `open` 走 `pathop`，没有父目录缓存（~10 µs），是现在最贵的一条。
