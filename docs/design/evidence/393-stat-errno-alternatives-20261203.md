# 393 · `stat()` 成功却留 `errno=ENOENT`：dpkg / update-alternatives 全线误判

- 日期：2026-12-03
- 设备：RMX3357（天玑，Android 13，1080×2400），release 包 `com.linuxhub.myth`
- 运行环境：`NR_ROOTFS` + `NR_LD` + `NR_LIBRARY_PATH` + `NR_SIGSYS=enosys` + `GLIBC_TUNABLES=glibc.pthread.rseq=0`

## 1 · 现场

`node-babel7` 每次 configure 都失败：

```
Setting up node-babel7 (7.20.15+ds1+~cs214.269.168-6build1) ...
update-alternatives: error: alternative path /usr/bin/babeljs-7 doesn't exist
dpkg: error processing package node-babel7 (--configure):
 installed node-babel7 package post-installation script subprocess returned error exit status 2
dpkg: dependency problems prevent configuration of node-babel-helper-define-polyfill-provider
E: Sub-process /usr/bin/dpkg returned an error code (1)
```

而文件是存在的：

```
$ ls -l /usr/bin/babeljs-7
lrwxrwxrwx 1 root root 50 Feb 26 2024 /usr/bin/babeljs-7 -> ../share/nodejs/@babel/cli/bin/babel.js
$ test -e /usr/bin/babeljs-7 && echo ok
ok
```

`update-alternatives` 对**任何**路径都报不存在（`/bin/nano`、`/usr/bin/python3.12`、
`/usr/share/doc` 全一样），`--display editor` 把既有候选项全标成「不存在，已移除」。
所以不是 babel 的问题，是 alternatives 的通用判断坏了。

## 2 · 根因：dpkg 用 errno 当判据

`lib/dpkg` 的 `fsys_pathname_is_missing()`：

```c
errno = 0;
if (stat(root_pathname, &st) < 0 && errno != ENOENT)
        syserr(_("cannot stat file '%s'"), root_pathname);
free(root_pathname);
if (errno == ENOENT)
        return true;          /* ← 「不存在」看的是 errno，不是返回值 */
return false;
```

shim 内部会先探宿主路径（ENOENT），再落到图里的真路径并成功 → 返回值 0、errno 停在 2。
POSIX 只要求失败时设置 errno，glibc 成功后一个字节都不动，所以调用方这样写是合法的。

实测（ctypes，同一进程，修前）：

```
stat   ret= 0 errno= 2
lstat  ret= 0 errno= 2
statx  ret= 0 errno= 2
access ret= 0 errno= 0      # access 这条本来就是干净的
```

修后：

```
stat   ret= 0 errno= 0
lstat  ret= 0 errno= 0
statx  ret= 0 errno= 0
```

## 3 · 改法

`runtime/crates/path-shim/src/lib.rs`：`stat_like()` / `statx()` 拆成入口 + `_inner`，
入口在 `r >= 0` 时把进入时保存的 errno 写回。与 `openat()` 早就有的 `entry_errno`
收尾完全一致。没有改任何路径解析逻辑，只有两条 errno 存取。

## 4 · 数字（同机、同 harness、min of 3 × 2 万次）

harness：`/tmp/bench-ld.sh <loader>` → guest 里 `python3` 循环 `os.stat()`，
`getpid()` 作参考基准。

| 项 | 出厂 `8ac037f4` | 新 `59773c63` | 倍数 |
|---|---|---|---|
| `stat` 绝对路径 | 19.13 µs | **3.77 µs** | 5.1× |
| `stat` 相对路径 | 21.23 µs | **3.82 µs** | 5.6× |
| 裸 `getpid()` | 0.26 µs | 0.26 µs | — |

差值主要不是 errno 那两条指令，而是出厂的 `8ac037f4` 还停在 §26 优化之前
（父目录 fd 缓存 / cwd 缓存 / 挂载表节流都不在）。`922e88d8` 回退的是「快但 mutter
首帧 SIGSEGV」的 `78b98b5e`，把优化一起退掉了；这次从当前 HEAD 重编，优化在、
errno 修在，真机桌面连续渲染正常。

## 5 · 真机验收

| 项 | 命令 | 结果 |
|---|---|---|
| dpkg 收尾 | `dpkg --configure -a` | 无 babel 报错 |
| 装包 | `apt-get install -y node-babel7` | `Setting up node-babel7 (...)` |
| alternatives | `update-alternatives --install /usr/bin/zzalt zzalt /usr/bin/python3.12 70` | rc=0 |
| babel 本体 | `babeljs-7 --version` | `7.20.7 (@babel/core 7.20.12)` |
| 走软链 | `babeljs --version` | `7.20.7` |
| 真实转译 | `babeljs-7 /tmp/in.js -o /tmp/out.js && node -e "require('/tmp/out.js')"` | `transpiled-require-ok` |
| node/npm 回归 | `node -v` / `npm -v` | `v22.11.0` / `10.9.0` |

## 6 · 遗留（归 0.0.40）

`lstat /etc/alternatives/babeljs` → ENOENT、`stat /usr/bin/babeljs` → ENOENT —— 部分
符号链上的 nofollow/跟随 stat 仍不对。`execve` 走链是好的（`babeljs` 能跑），
`--install` 也不受影响，只有 `--query/--display` 会打一行 EINVAL 警告。
发版前不动它，单独一轮查。
