# 环境说明书：我们踩过的坑（人读版）

> 这份是给**人**看的。给 Agent 的那份是精简版，安装到
> `$CLAUDE_CONFIG_DIR/CLAUDE.md` 与 `~/AGENTS.md`（见 `LinuxContainerManager.ensureAgentBaseline`）。
> 两边内容必须一致，改一边就改另一边。

## 0. 这是个什么环境

Husk 是**原生用户态**：`libld.so` 自己当加载器，`path-shim` 在 libc 符号层翻译路径。
它**不是** PRoot，没有 ptrace，没有 root，没有 rootfs chroot，也没有 adb 可用。

三条由此推出的硬规则：

1. **不要在 App 侧堆 `chown`/`chmod` 补丁**，也不要给单个应用开特例。语义要在 shim 里修一次，所有程序一起受益。
2. **改不了内核**：seccomp、SELinux、mount 都是既成事实，只能适配。
3. **没有设备可 debug 时**，一切结论必须有日志或探针输出支撑，不能靠推理下结论。

## 1. 常见错误 → 原因 → 修法

### `mkdir: 无法创建目录 "…/files/tmp": 权限不够`

透传路径（`/sdcard`、`/storage`）里含 `..` 的**词法折叠**曾被一律拒绝（防爬出宿主根），
于是 `mkdir -p` 的父目录探测（`stat X/..`）返回 `ENOENT`，重定向跟着失败。

> 修：在**树内**折叠后放行，折出界（`/sdcard/../../system`）仍拒绝。`fe26a42`。

### `husk-agent: 13: cd: can't cd to /sdcard/…/files/tmp/home`

同一族的另一个表现：`mkdir -p` 对单层路径**返回 0 却什么都没建**，脚本以为建好了，下一句 `cd` 立刻失败。

> 修：目录由 App 在**宿主侧**建好；guest 脚本里只用不带 `-p` 的 `mkdir` 兜底。

### `Bad system call`，退出码 159

`env -i` 把环境清空后，子进程丢了加载器变量，绕过加载器直接跑真 ELF，撞上 Android 的
app seccomp 策略（它是 TRAP 不是 EPERM），被 SIGSYS 打死。

> 修：`ExecEnv::prepare` 跨 `env -i` 传播加载器参数。`17f1ba8`。

### `Trace/breakpoint trap`，退出码 133，日志里 `FATAL:setuid_sandbox_host.cc`

Chromium 系启动时检查 `chrome-sandbox` 是不是 `root:root` + `4755`；容器里没有 setuid
语义，这个检查永远过不了，于是自杀。

> 修：exec 层幂等补 `--no-sandbox`（`execpolicy.rs`）。**子进程也要补**，否则
> network service 反复崩。开关：`NR_EXEC_POLICY_OFF=1`。

### `FATAL:proc_util.cc(76) Check failed … Permission denied`

两件事，看起来一样：

1. `/proc/<pid>/status` 被返回成一个 `O_RDWR` 的 memfd，Chromium 的 `ReadOnlyFile` 检查直接 SIGTRAP；
2. Chromium 会 `openat(proc_fd, "self/fd/", …)`，而我们为防止 dirfd 逃逸把含 `fd` 的相对路径一律拒了。

> 修：合成文件重开成真 `O_RDONLY`；只放行**同进程**的 `self/fd`、`thread-self/fd`，
> `self/root`、`self/cwd`、`..` 仍然拒绝。

### `exec: /usr/bin/oosplash: not found`

LibreOffice 的 `soffice` 启动脚本靠 `while [ -h "$sd_res" ]` 自定位。我们环境里
`lstat`/`fstatat(AT_SYMLINK_NOFOLLOW)` 对 `/usr/bin/soffice` 会**跟随软链**，
于是循环一次都不执行，`sd_prog` 算成 `/usr/bin`，去找根本不存在的 `/usr/bin/oosplash`。

> 现状：**已修（2026-12-05 `b836369`）**。根因不是「分支没传 NOFOLLOW」——每条
> 分支都传了。真正的原因是 `stat_like_inner` 的**父目录缓存快路**（同日 12:10
> 引入）用 `resolve_parent_follow` 解析「文本上的父目录」，把最后一段软链一起
> 跟随：拿到的 `st_mode` 是链接目标（`S_IFREG 6656`），而且它把 `/usr/bin` 这个
> 缓存键写成了**链接目标**的 fd，缓存从此永久是歪的。
> 现在只有 `AT_SYMLINK_NOFOLLOW` 才走快路，miss 分支改用不跟随的
> `resolve_parent`；`stat`（要跟随）退回逐段手工解析，顺带堵住「绝对目标软链被
> 内核按宿主根解析」这条逃逸。
> 真机（PLE110）：dash `[ -h ]`、perl `-l` 由 NOLINK → LINK，`[ -f ]`/`[ -d ]` 无回归。

### `Failed to open display`

会话是纯 Wayland：`gnome-shell` 的环境里**没有** `DISPLAY` / `XAUTHORITY`，
而 LibreOffice 24.2 没有 Wayland VCL 后端，只能走 X11。

> Xwayland 确实在跑（`:0`，auth 在 `/tmp/runtime-husk/.mutter-Xwaylandauth.*`）。
> 绕行：`DISPLAY=:0 XAUTHORITY=… soffice --writer`（实测 `xdpyinfo` 能连上）。
> 根治：会话启动时把这两个变量导出去——否则**所有 X11 应用**都不只 Office。

### `claude` 起不来：`mkdir: 无法创建目录 …/tmp` / `cd: can't cd to …`

就是上面 `/sdcard` 那条的下游。另外 `claude` 自己会 `mkdir /tmp/claude-<uid>`，
`EEXIST` 会直接退出。

> 修：修 `/sdcard` 的 `..` 折叠 + 身份统一。**没有**给 claude 单独开特例。

## 2. 日志在哪

| 文件 | 内容 |
| --- | --- |
| `<rootfs>/tmp/nr-execpolicy.log` | 每次 exec 的参数注入决策（`inject` / `skip` / `off`） |
| `<rootfs>/tmp/nr-sigsys.log` | SIGSYS / SIGSEGV 记录（`sigsys\|nr=…`、`segv\|pc=…`） |

排查顺序：先看有没有 `inject` 行（策略生效没），再看 `skip` 行（为什么没生效）。**不要靠二分猜。**

## 3. 不要做的事

- 不要用 `am force-stop` 操作用户的 App 进程
- 不要靠点击界面调试（桌面是触摸板模式，点不准）
- 不要为测试改产品配置；对照变量只放在单次命令里
- 不要覆盖桌面上的发布包
- 不要因为"某个应用不工作"就在 App 侧加一层补丁——先证明是 shim 的语义问题
