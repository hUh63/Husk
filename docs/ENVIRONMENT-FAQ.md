# 环境说明书 · 踩坑总汇（现象 → 根因 → 修法 → 怎么验）

> **给谁看**：给人也看，也给 Agent 看。Agent 的极简版在 LinuxHub 仓库的
> `AGENT_BRIEF.md`（安装到 `$CLAUDE_CONFIG_DIR/CLAUDE.md` 与 `~/AGENTS.md`，见
> `LinuxContainerManager.ensureAgentBaseline`）——**两份必须一致，改一边就改一边**。
>
> **证据源**：本文每条都对应 `LEDGER.md` 的节号（§30–§55）或一个 commit。凡标
> **UNVERIFIED** 的是没在真机上确认过的，不许当结论用。
>
> 最后核对：2026-12-06（Husk 0.0.40 / LinuxHub Myth-Zeus）。
>
> 标注约定：**FACT** 直接观察/工具输出；**INFERENCE** 由证据推出；**UNVERIFIED** 没验。

---

## 0. 这是个什么环境

Husk 是**原生用户态**：`libld.so` 自己当加载器，`path-shim` 在 libc 符号层 + 20 个裸
syscall 号 + GOT 改写上翻译路径。它**不是** PRoot，没有 ptrace，没有 root，没有 chroot，
容器里也没有 adb。

三条由此推出的硬规则：

1. **不要在 App 侧堆 `chown`/`chmod` 补丁**，也不要给单个应用开特例。语义在 shim 里修一次，所有程序一起受益。
2. **改不了内核**：seccomp、SELinux、mount 都是既成事实，只能适配。
3. **没有设备可 debug 时**，结论必须有日志或探针输出支撑，不能靠推理下结论。

第 1 条不是口号：§42 那条「默认浏览器设了不是默认」和 §31「claude 找不到目录」,
根因都是 App 侧权限补丁漏了一处，最后是靠 `own_lookup()` 统一归属才真正消失。

---

## 0.1 怎么用这份文件（排障三步）

1. **先查 §1 索引**找到编号，别从头读。
2. **读该条的「根因」**，确认现象对得上同一个机制。现象像、机制不同 = 照抄修法会白改。
3. **只改一层**：运行时去 Husk 改，协议/呈现去 HuskWD 改，App 编排去 LinuxHub 改。
   在错层打补丁是本项目历史上最贵的一类返工。

---

## 1. 快速索引

| 现象 / 报错原文（截断） | 看哪条 |
|---|---|
| `/bin/sh: 1: Cannot fork` | A1 |
| `Bad system call` / `rc=159` | A2 |
| `gcc -static` 产物直接 159 | A3 |
| `Trace/breakpoint trap` / `rc=133` / `setuid_sandbox_host.cc` | A4 |
| `FATAL:proc_util.cc(76) Check failed` | A5 |
| `FATAL:...EnsureLocaleEquals` | A6 |
| `mkdir: 无法创建目录 … EEXIST` 紧跟 `… ENOENT` | A7 |
| `exec: /usr/bin/oosplash: not found` | A8 |
| `Failed to open display` | A9 |
| `mkdir: 无法创建目录 "…/files/tmp": 权限不够` | B1 |
| `mkdir -p` 返回 0 但目录没建 / `cd: can't cd to …` | B2 |
| 点「设为默认」没反应、Firefox 说「不是默认浏览器」 | B3 / F1 |
| `chdir` 之后相对路径落到上一级 | B5 |
| 相对路径 `faccessat` 假失败 / 解析成别的文件 | B6 |
| 静态程序报 `EROFS`、`bootstrap failed` | B7 |
| 静态程序 HTTPS 全失败、一直「重连中」 | B8 |
| 点图标起不来、日志里没 `inject|chromium` | B9 |
| 改了 assets 但行为没变 | B10 |
| 花屏 / 竖条纹 | D1 |
| 小窗花屏、全屏正常 | I4 |
| 视频每几秒顿一下 | D3 |
| 相机三份 / 下半绿 | E1 |
| 玻璃背景是白板或黑板 | D6 |
| WebKitGTK 应用纯白窗口（CC Switch） | C3 |
| 只出一个图标、Dock 没有 / 图标是个 exe | C4 |
| 软键盘 Ctrl+C 没反应，单键正常 | G1 |
| 蓝牙键盘打不出中文 | G2 |
| 出现两个鼠标 | G3 |
| 鼠标移出窗口再回来卡死 | G4 |
| 双指捏合呼不出功能键条 / 键条被键盘盖住 / 铺满全屏 | G6 |
| 远程画面突然卡死、再也不恢复 | I1 |
| 远程用完本地桌面卡 | I2 |
| 远程一直「等待首帧」 | I3 |
| 上传 `HTTP 408` / `connection reset`（约 631 s） | J1 |
| 上传 `HTTP 422` | J2 |
| `run-as: package not debuggable` | J3 |
| `adb shell ps` 里看不到 guest 进程 | J4 |
| 往 guest 注入命令，`/` 变 `、` | J5 |

---

## 2. 进程起不来（A）

### A1 · `Cannot fork`

**现象**：guest 里任何程序 fork 都失败，`/bin/sh: 1: Cannot fork`。

**根因（FACT）**：guest 用的是**发行版原版 glibc**，它启动/fork 时调 `set_robust_list`、
`clone3`，这两个号被 Android app seccomp 直接 `KILL_PROCESS`。带补丁的 `libc.so.6`
在 libc 内部就把这两个绕过了，原版没有。

**修法**：查 `HuskRuntime.LIBC_PATCHED_SHA256`（前 12 位 `49a8d4150510`）是否与设备上的
`libc.so.6` 一致；`ensureInstalled` 日志里 `tree=` 与 `want=` 同不同。不一致 = 又在跑原版。

**验证**：`/bin/sh -c 'true'` 返回 0；`env | grep LIBC` 能看到补丁路径。

---

### A2 · `Bad system call`，`rc=159`

**现象**：`env -i` 之类的程序把环境清空后，子进程立刻被 SIGSYS 打死（128+31=159）。反证：
`env -i NR_ROOTFS=… NR_LD=… NR_LIBRARY_PATH=… /bin/sh` 是活的 —— 差的就是那几条加载器变量。

**根因（FACT）**：seccomp 是内核态、TRAP 型策略；子进程丢了加载器变量 → 绕过加载器直接跑真
ELF → 撞黑名单。§55 的探针（每个 syscall 单开一个 `fork()` 子进程，父进程看是 SIGSYS 还是
返回，全程零 ptrace）测出的黑名单：

```
rseq(293)  set_robust_list(99)  get_robust_list(100)  open_by_handle_at(265)
kcmp(272)  clone3(435)  futex_waitv(449)  io_uring_setup(425)
放行：getrandom statx membarrier perf_event_open bpf userfaultfd pidfd_open
      set_tid_address prlimit64 brk mmap clock_gettime
```

**修法**：`ExecEnv::prepare` 跨 `env -i` 传播加载器参数（`17f1ba8`）。

**验证**：`env -i /bin/sh -c 'echo ok'` 有输出。

---

### A3 · `gcc -static` 的 glibc 静态程序必死（159）

**根因（FACT）**：glibc 启动早期**必调** `rseq` + `set_robust_list` → 必死。`GLIBC_TUNABLES=glibc.pthread.rseq=0`
试过，仍死。

**这不是 bug，是边界，而且无解**（除非改二进制本身）。execpolicy 能修静态 ELF 的**路径和证书**
（B7/B8），修不了 seccomp。

**对外口径**：`musl / Rust / bionic 静态 ELF 可用；gcc -static 的 glibc 静态在 Android app seccomp 下不可用。`
写错这一句，就会有人拿 `gcc -static` 来试然后怪 Husk。

---

### A4 · `Trace/breakpoint trap`（133），日志 `setuid_sandbox_host.cc`

**根因（FACT）**：Chromium 系启动时检查 `chrome-sandbox` 是否 `root:root 4755`。容器里没有
setuid 语义，本机内核也没有 user namespace（`unshare --user` → EINVAL），这个检查永远过不了。

**修法**：exec 层**幂等**补 `--no-sandbox`（`execpolicy.rs`）。**子进程也要补**（`--type=` 的
子进程不重复补，但父进程注入会继承），否则 network service 反复崩。开关 `NR_EXEC_POLICY_OFF=1`。

**验证**：`grep inject <rootfs>/tmp/nr-execpolicy.log` 有 `inject|chromium|--no-sandbox,…`；
`ps` 里进程常驻不退出。

> 注意：`--no-sandbox` 是**被迫**的，不是安全设计。发行说明不许写成「有沙箱」。

---

### A5 · `FATAL:proc_util.cc(76) Check failed … Permission denied`

**根因（FACT，两件事看起来一样）**：
1. `/proc/<pid>/status` 被我们返回成一个 `O_RDWR` 的 memfd，Chromium 的 `ReadOnlyFile` 检查直接 SIGTRAP；
2. Chromium 会 `openat(proc_fd, "self/fd/", …)`，而我们防 dirfd 逃逸把含 `fd` 的相对路径一律拒了。

**修法**：合成文件重开成真 `O_RDONLY`；只放行**同进程**的 `self/fd`、`thread-self/fd`，
`self/root`、`self/cwd`、`..` 仍然拒绝。

**验证**：Chromium headless 跑到输出 HTML，不再有 `proc_util.cc` 行。

---

### A6 · `FATAL:...EnsureLocaleEquals`（Chromium 启动即崩）

**根因（FACT，fd 复用竞态）**：`resolve_final()` 刚返回 fd=23（正指向 `en-US.pak`），同一进程
并发 `open` 复用了 23 号；随后「父目录 X 权限检查」用 `/proc/self/fd/23` 反查，拿到的是
`memfd:husk-virt` → 误判 EACCES → Chromium 缓存了空 locale → `CHECK` 崩。

**修法（`0813937`，根因修复，无 Chromium 特判）**：父目录 X 权限检查改为按规范化 guest 路径
**逐级 `resolve_final`**，不再二次反查最终 fd 号；保留 chroot symlink 边界。

**验证**：`NR_FAKE_ROOT=1` 下 Chromium headless 连续 5/5 `RC=0`。

---

### A7 · 自带加载的 CLI 起不来：`EEXIST` 紧跟 `ENOENT`（claude / codex 类）

**现象（FACT，strace）**：
```
mkdirat(11, "claude-1001", 0700)              = -1 EEXIST
newfstatat(AT_FDCWD, "/tmp/claude-1001", ...) = -1 ENOENT
```

**根因（FACT）**：带 dirfd 的调用走**已映射的客人侧 fd**（说"有"），绝对路径调用落**宿主**（说"没有"）。
因为这些二进制是 Zig/Rust 的 **内联 `svc #0`**（`/opt/claude-code/claude` 可执行段里 973 处
`svc`），既不经过 libc 符号层，也不经过我们补的 20 个裸号。

**修法（不改拦截层，当天可用）**：**宿主路径对齐**。shim 对 `under_root()` 的路径原样透传，
所以把 `HOME`/`TMPDIR`/cwd 给成 rootfs 前缀的真路径（`$NR_ROOTFS/home/<user>`），两条链看到同一个目录。
已做成 `/usr/local/bin/husk-agent` 通用包装器（对所有"自己发号"的 CLI 通用，不做单应用特判）。

**验证**：`claude --version`、`claude -p hi` → 走到鉴权（`Not logged in · Please run /login`）即通过。

> 另一条同族但独立的问题：`/opt/claude-code` 是 `root:root 0700`（Android 上 `mkdirs()` 受
> umask 077），普通用户进不去，报的是「找不到目录」。修法是 `clampClaudePermissions()`
> 每次 `ensureClaudeCodeCli()` 顺手归位 0755/0644。§31

---

### A8 · `exec: /usr/bin/oosplash: not found`（LibreOffice）

**根因（FACT）**：`soffice` 脚本靠 `while [ -h "$sd_res" ]` 自定位。我们的
`lstat`/`fstatat(AT_SYMLINK_NOFOLLOW)` 会**跟随软链**，循环一次都不执行 → `sd_prog=/usr/bin`
→ 找不存在的 `/usr/bin/oosplash`。

真因不是「分支没传 NOFOLLOW」（每条分支都传了），而是 `stat_like_inner` 的**父目录缓存快路**
（12-05 12:10 引入）用 `resolve_parent_follow` 解析"文本上的父目录"，把最后一段软链一起跟随，
还把 `/usr/bin` 这个缓存键写成了**链接目标**的 fd，缓存从此永久是歪的。

**修法（`b836369`）**：只有 `AT_SYMLINK_NOFOLLOW` 才走快路；miss 分支改用不跟随的
`resolve_parent`；`stat`（要跟随）退回逐段手工解析。副作用：`stat` 因此拿不到 5×（见 §11）。

**验证**：真机 dash `[ -h ]`、perl `-l` 由 NOLINK → LINK；`[ -f ]`/`[ -d ]` 无回归；Office 能开。

---

### A9 · `Failed to open display`

**根因（FACT）**：会话是纯 Wayland，`gnome-shell` 环境里**没有** `DISPLAY`/`XAUTHORITY`，
而 LibreOffice 24.2 没有 Wayland VCL 后端，只能走 X11。

**修法**：会话启动时导出 `DISPLAY=:0` + `XAUTHORITY=/tmp/runtime-husk/.mutter-Xwaylandauth.*`。
这是**所有 X11 应用**的公共前置，不是一个应用的事。

**验证**：`xdpyinfo` 能连；LibreOffice 出窗口。

> §36 先记过「悬空 DISPLAY 导致全软件合成」，后来被推翻（§38）：`Xwayland` 一直在跑。当时的
> 取证手段是错的——**`adb shell ps` 看不见 guest 进程**（只有 `husk-bridges` 对 adb 可见，见 J4）。

---

## 3. 路径与身份（B）

> 这一类最容易被误判成"某个应用的 bug"。共同特征：**同一件事有两套身份/两套真值**。

### B1 · `/sdcard` 上 `mkdir -p` / `realpath` / `cd ..` 全坏

**根因（FACT）**：共享存储里含 `..` 的路径曾被一律拒绝（防爬出宿主根），于是 `stat X/..` 返回
ENOENT，`mkdir -p` 的父目录探测和重定向跟着失败。

**修法（`fe26a42`）**：**树内**词法折叠后放行；折出界（`/sdcard/../../system/hack`）仍然拒绝。

**验证**：`stat …/tmp/..` 成功；`mkdir -p fold2/sub` 真的建出来；越界路径仍被拒。

---

### B2 · `mkdir -p` 返回 0 却什么都没建

同一族的另一面：脚本以为建好了，下一句 `cd` 立刻失败（`can't cd to …`）。
B1 之后再出现的同类现象，先确认目录是不是由 **App 在宿主侧**建的；guest 脚本里用不带 `-p` 的 `mkdir` 兜底。

---

### B3 · 家目录文件在 guest 里是 `root:root`

**现象（FACT）**：`/home/<user>/.config` 是 `777`、`mimeapps.list` 是 `666`、`/tmp/runtime-husk` 报
"属于 uid 0"。

**根因（FACT）**：宿主写出来的文件属主是 App uid，guest 里显示成 root。GIO 改默认程序 = 写临时
文件 + `rename` 覆盖，卡的是**目录写权限**，失败时**静默返回 FALSE** → 用户点一次「设为默认」什么都不会发生。

同族问题出现过四次（`/tmp/runtime-husk`、`/tmp/claude-1001`、`mimeapps.list`、
`~/.local/share/applications`）。**不是四处 bug，是一个机制缺口。**

**修法（P0，`31d80e16` App 侧 chown 清零）**：`own_lookup()` 按路径前缀给默认归属：
`/home/<user>/**`、`/tmp/**`、`/run/user/**` → 会话用户；`/usr` `/etc` `/opt` 仍 `0:0`。

**验证（真机）**：`stat` 归属 `1000:1000`；`/tmp` 1777、`/tmp/runtime-*` 700、`mimeapps.list` 644、
`/usr /etc /opt` 仍 `0:0 755`；新文件自动 `1000:1000`。

---

### B4 · dirfd 相对路径静默落到宿主树

**根因（FACT）**：`resolve_dirfd_rel()` 旧接口用 `None` **同时**表示"宿主透传"和"不知道"，
调用点缺省就把相对路径原样交给内核。

**修法**：收敛为 `Guest` / `HostPass` / `Err(EACCES)` 三态，除明确白名单树外一律拒绝，不再裸跑。

---

### B5 · `chdir` 之后相对路径落到上一级

**根因（FACT）**：`chdir("/home/qwer")` 成功后，同进程下一条相对 `mkdirat("child")` 仍消费旧 cwd `/home`。

**修法**：`chdir()` / `fchdir()` 成功前后都失效路径缓存；裸 `syscall(50)` 也转进同一实现。

---

### B6 · 相对 `faccessat` 假失败 / 把 A 解析成 B

**根因（FACT，fd 号复用）**：内部 helper 用裸 `close` 归还 fd 后，新 `open` 复用同号目录 fd，
fd→路径缓存仍返回上一对象的真实路径。真机表现：`/tmp/husk-access-probe/dangling` 被解析成
`/etc/os-release/dangling`。

**修法**：每次成功 `open/openat` 发布新 fd 前，按 fd 号清缓存。

**验证**：`dirfd-probe` `checks=41 fail=0`（**必须 App 上下文跑**；ADB 裸上下文有 3 项因缺
scoped-storage 身份而失败，不能算产品失败，也不能代替 App 上下文验收）。

---

### B7 · 静态 ELF 报 `EROFS` / `bootstrap failed`（ChatGPT 桌面端）

**现象（FACT）**：
```
$ readelf -d /usr/lib/chatgpt/resources/codex
There is no dynamic section in this file.        ← 静态，287,913,376 B
mkdirat(AT_FDCWD, "/home/husk/.codex", 0777) = -1 ENOENT
mkdirat(AT_FDCWD, "/",                 0777) = -1 EROFS   ← Android 的 / 只读
```

**根因（FACT）**：静态程序里没有我们的代码，路径不翻译，`$HOME/.codex` 落到真 `/` → EROFS →
`Codex app-server process closed`。

**修法（通用规则，无应用特判）**：
1. `execpolicy::static_elf()`：ELF64 LE + 程序头无 `PT_INTERP` ⇒ 静态；读失败一律 fail-open false。
2. `ExecEnv::prepare(envp, static_target)`：命中静态时把 `HOME`/`CODEX_HOME`/`XDG_{CONFIG,DATA,CACHE,STATE}_HOME`/`TMPDIR`/`PWD`
   里**绝对 guest 路径**的值加 `$NR_ROOTFS` 前缀；已经是真实路径的跳过。动态程序 envp 不动。
3. 记账 `static-elf|real-paths|<path>` → `tmp/nr-execpolicy.log`；`NR_EXEC_POLICY_OFF=1` 可整层关。

**边界**：硬编码 `/usr/lib/…` 的静态程序救不了；Android 直接 exec、不经过加载器的进程不在覆盖范围。

---

### B8 · 静态程序 HTTPS 全失败（一直「重连中」）

**根因（FACT）**：静态链接的 rustls 在 Android 上找不到信任锚，**每个** HTTPS 请求都
`error sending request`。

**修法（`c14fe23`）**：注入 `SSL_CERT_FILE` / `SSL_CERT_DIR` / `CODEX_CA_CERTIFICATE` /
`REQUESTS_CA_BUNDLE` / `CURL_CA_BUNDLE` → `$NR_ROOTFS/etc/ssl/certs`。

**并且改成「探到才补」（§55）**：`ca_bundle_present()` 先 `openat` 证书；打不开 → **一个 CA 变量都不注入**，
让程序走自己的默认信任库。这样"缺证书 → 指向坏路径 → 谁也看不懂的 TLS 错"这条路直接不存在了。
代价：每次静态 exec 多一次 `openat`（2–3 µs）。

**验证（真机 A/B/C/D）**：证书在 → 5 个变量全注入；移走 → 全 unset；恢复 → 回来；文件未损。

---

### B9 · Chromium 系没被认出（点图标起不来，日志里只有 static-elf 行）

**根因（FACT）**：`chromium_like()` 原来只有「名字表」和「同目录有 `chrome-sandbox`」两条。
`/usr/lib/chatgpt/ChatGPT` 两条都不满足 → 没人补 `--no-sandbox` → SIGTRAP 133。

**修法（`b140b49`，结构特征，不是加白名单名字）**：同目录存在 `chrome_100_percent.pak` 或
`resources/app.asar`，且目标本身是 ELF ⇒ Chromium 系。脚本仍被 `is_elf` 挡住（fail-open，
`skip|chromium|pak-but-not-elf`）。

---

### B10 · 换了 assets，行为却没变

**根因（FACT）**：`ensureInstalled()` **只比较「设备上的文件 hash == `LOADER_SHA256` 常量」**。
只换 assets 不改常量 = 应用认为已装好，继续跑旧 loader。这个坑踩过至少两次（§52/§53）。

**规矩**：`LOADER_SHA256`、`LIBC_PATCHED_SHA256`、`ASSET_REVISION` 三个必须同源，改一个就是整套失配。

---

## 4. 应用兼容（C）

### C1 · Chromium / Electron 起不来 → A4 / A5 / A6 / B9

四条完全不同的原因都表现为"点开就退/就崩"，按日志分流：
`setuid_sandbox_host` → A4；`proc_util.cc` → A5；`EnsureLocaleEquals` → A6；日志里压根没有
`inject|chromium` → B9。

### C2 · Electron 子进程 SIGSEGV

**根因（FACT）**：V8 在 fork 窗口内有 513 个 `MADV_DONTFORK` 的 VMA，子进程继承到的映射是坏的。

**修法（`b34ef45`）**：fork 窗口内临时改成 DOFORK 再改回；**普通 fork 与 `forkpty` 共用同一事务**
（VSCode 集成终端走 `pty.node` 的 `forkpty@GLIBC_2.17`，必须一起修）。

**验证**：修复后 `EXIT 0`；`NR_FORK_DOFORK=0` 对照回 SIGSEGV；VSCode 集成终端命令真实跑出
`INTEGRATED_TERMINAL_OK`、编辑保存 `applied=true saved=true`；Claude Desktop 进到 `Get started`。

**顺带两条**：`chrome_crashpad_handler` 不能被当浏览器（否则 `unrecognized option '--no-sandbox'`）；
VSCode 首次「目录信任」模态框会被误判成 `processId timeout`，那是交互问题不是 ptyHost 问题。

### C3 · WebKitGTK 应用纯白窗口（CC Switch 等）

**根因**：DMABUF renderer + 容器 GPU 合成。
**修法**：`WEBKIT_DISABLE_DMABUF_RENDERER=1` 包一层启动脚本。

### C4 · Dock 没图标 / 图标是个 exe

**根因（FACT）**：`.desktop` 的 `Exec` 是裸二进制，`Name`/`Icon`/`Exec` 字段没补齐，桌面只能拿
可执行文件当图标。

**修法**：修 `.desktop`——`Name` 给人看、`Icon` 走主题图标名或绝对路径、`Exec` 全路径。
同一族：应用「显示应用」列表里完整，点开才错 = 启动路径和展示路径不是同一条。

---

## 5. 图形 / 显示 / 视频（D）

### D1 · 花屏 / 竖条纹噪声

**根因（FACT）**：编码器或呈现链把 vendor buffer 当线性 RGBA 读，布局/stride 不匹配。

**修法**：`d38055eb` 压紧 stride。**先查 `stride / format / modifier`，别先怀疑浏览器。**

---

### D2 · 黑边 / 上下左右留条

**根因**：链路里做了等比缩放。**修法**：删掉缩放（`d38055eb`）。

---

### D3 · 视频每几秒顿一下（音画是同步的）

**先排除的（都是 FACT）**：
- 音频桥没饿：AudioTrack `Underruns 94040 → 94040` 不涨，`FrmRdy` 一直有货；
- 主机呈现没丢帧：HuskWD 心跳 171 个、fps 中位数 60.4、`stall=0 drop=0`。

**根因（INFERENCE）**：视频帧在 guest 里走**纯 CPU 合成**（Software WebRender 的 `SwComposite`：
YUV→RGB + 缩放 + 混合全在 CPU，26.6% 线程占用），叠加 swap 用掉 8.7/10.2 GB，两者互相放大。

**已做的**：`media.av1.enabled=false`（AV1 是最贵的软解，内容进程里跑的就是 `dav1d-worker`），
站点回落 H.264/VP9。H.264 实测正常播放。

**未解**：周期性顿一下仍在。上游卡点见 D4。

---

### D4 · Firefox 拿不到 GPU 加速（`FEATURE_FAILURE_GLXTEST_FAILED`）

**关键对照（FACT）**：

| 谁去 init EGL | 结果 |
|---|---|
| Firefox 自带 `gfxtest glx -w` | `libEGL initialize failed` / `EGL test failed`，Mesa/Vulkan 调试日志一声不响 |
| 我自己写的 C 程序（同样 dlopen+dlsym+eglInitialize） | `init=1 vendor=Mesa Project`，wayland 平台也通 |
| python3 + ctypes 直调 | wayland/surfaceless/x11 三平台 `init=1`，`GL_RENDERER = zink Vulkan 1.4(Adreno 825 MESA_TURNIP)` |

**结论**：平台是通的，是 Firefox 自己的探测起不来 → gfxInfo 把整张 feature 表拉黑。
**差别在 gfxtest 内部，不在系统/驱动/环境。**

**别做的事**：往 `user.js` 加强制项（`gfx.webrender.all` + `software=false` + `webgl.force-enabled`）
→ Firefox 启动即 `ExceptionHandler::GenerateDump`，主进程死。已回滚。

**换浏览器是正解**：Chromium 走 ANGLE 可直连 Vulkan(Turnip)，绕开 gfxInfo 那套 Linux blocklist
—— 这跟"很多应用需要 Chrome 内核"是同一件事。

---

### D5 · 硬解在 Qualcomm 上是死的

**现象**：OPEN 失败、一帧都解不出来，而 socket 照建、`capabilities.txt` 照写 `ready`（静默失败）。

**根因（FACT）**：视频桥**写死联发科组件名**。`AMediaCodec_createCodecByName("c2.mtk.avc.decoder")`
在高通上返回 null。天玑上这名字真实存在，所以只有换平台才暴露。

两道闸门：白名单只收 MTK 名字；给了高通名 `create_by_name` 也拿不到；`actual != wanted` 还被当错误打死。

**修法（最小面，只改 `app-rs/src/video/bridge.rs`）**：`codec=` 变可选（空/auto 不按名字找）→ 先
`createCodecByName`，拿不到就 `createDecoderByType(mime)` 兜底；删两条白名单；`actual != wanted`
改成记 `codec-substituted` 日志；`OPEN_READY` 里报**实际**组件名。

**附带纠正的假证据**：`vainfo` 不带参数直接 SIGSEGV(139)，带上 `--device /dev/dri/renderD128` 才正常。
**不带参数跑 vainfo 得到的"本机不能硬解"是错的。**

> 硬解通了 ≠ 播放不卡：合成仍是软件（D4），AV1/HEVC/VP9 的 profile 表也还没补。

---

### D6 · 玻璃背景永远采不到画面（别再试）

**口径（FACT，两条路都真机试过）**：库的玻璃画的是录制纹理，SurfaceView 是独立 surface，不进
Compose 的 RenderNode 树。page 槽采到浅底 ⇒ 白板；overlay 槽采到 page 的黑底 ⇒ 黑板。
要真折射只能换 TextureView（掉延迟）或系统级 blur-behind（全屏窗口被系统拒）。

**结论**：桌面上的液态玻璃按"半透明 + 主题色"做，不要承诺折射。

---

## 6. 桌面关联与默认应用（F）

### F1 · 「设了默认，但不是默认」

**三层归因（FACT，缺一层都不好）**：
1. **写不进去**：家目录文件归属 root、目录 0700 → GIO 写 `mimeapps.list` 静默失败（见 B3）；
2. **两个 desktop id 打架**：用户点击会让 GLib 生成 `userapp-Firefox-<hash>.desktop`，那是浏览器
   自己的 id；我们过去把它当"隐藏副本"删掉并把 mime 改回 `firefox.desktop` → 系统说默认是
   `firefox.desktop`、浏览器说"我的 id 是 userapp-xxx" → 永远不是默认。**删得越勤，越对不上。**
3. **`mimeinfo.cache` 没重建**：mimeapps 指向 `userapp-Firefox-…desktop`，GIO 判它"不在候选表里"
   → 回退 `/etc/xdg/mimeapps.list` → 同一份配置两个答案。

**修法**：P0 归属统一（B3）+ `update-desktop-database` 缺失时按 `.desktop` 自建 `mimeinfo.cache`
+ `userapp-Firefox-*` **不再删除**，就地归一化内容（Exec 走包装器、有 `MimeType`、无 `NoDisplay`）
+ `applyMimeDefaults` 只在「键缺失」或「关联的 .desktop 已不存在」时才写（不覆盖用户选择，`1e3a9d77` 删掉全部默认浏览器补丁）。

**验证**：Firefox 设置页亲眼从"不是默认"变"是默认"，**重启容器后仍是默认**。

---

## 7. 输入（G）

### G1 · 软键盘 Ctrl+C 没反应，但单键正常

**根因（FACT）**：**输入法不一样**。Gboard 走 `commitText()`；**微信输入法走
`InputConnection.sendKeyEvent()`（按键事件）**，根本不调 `commitText`。而我们在 `sendKeyEvent`
里写了 `if (event.isPrintingKey) return false` —— 把字母直接丢掉。

**修法（照上游 Termux:X11 `LorieView.java` + `InputEventSender`）**：`sendKeyEvent` 全转进去，
按「有无 Ctrl/Alt/Meta」分流：可打印 + 无修饰 → 文本（有锁则按组合键发），其余 → 键码。

**规矩**：不要只对某一家输入法做兼容——所有 IME 都必须生效。

### G2 · 蓝牙 / 外接键盘打不出中文

**根因（FACT）**：Android 的 IME 不接管硬件键盘（要外接输入法才行）。
**修法**：与远程桌面同一套语义——中文走宿主输入法，**整词确认后回灌**，而不是把每个按键直接塞进去。

### G3 · 出现两个鼠标

**根因**：宿主指针和 guest 指针同时画。**修法**：只保留 guest 光标（`localCursor=false`），
坐标直接驱动 guest 指针。

### G4 · 鼠标移到窗口下方再回来卡死

**根因**：指针重定位丢了。**修法**：重新 attach 后按最后位置补投一次绝对坐标（`reassertPointer()`）；
`blur`/`lostpointercapture`/`pointercancel`/`visibilitychange` 只松按键不松通道。

### G5 · 无障碍每次都要重新授权

**根因**：Android 不允许应用自动开启无障碍（这不是 bug）。
**修法**：初始化第二页引导手动开一次；覆盖安装/重启不应丢（自愈脚本兜底）。
**别承诺**"装完就能用"，也别去申请"自动开启"那条路。

---

### G6 · 桌面功能键条（双指捏合呼出的 Ctrl 条）

**踩过的四个坑**（都是"看起来像功能 bug，其实是布局/坐标"）：
1. 双指捏合**没触发** → 手势识别挂在错误的层级（要挂在整个 SurfaceView 之上，而不是 guest 内部）；
2. 键条**被键盘盖住** → 必须 `imePadding` 跟随键盘上移，而不是固定贴底；
3. **铺满全屏** → 尺寸要是"按键簇"的包围盒，不是一整屏的板；
4. 形状/配色反复返工 → 定稿口径：**半透明直角板**（不是圆角卡片、不是紫色实心块）、常驻两行、
   矢量箭头、`⌨` 常驻淡紫底、`✕` 纯紫字符无背景。`05f6b997`

**规矩**：这类 UI 只按**参考图**对齐尺寸和间距，不要"再设计一套"。用户给了参考图就照着量。

---

## 8. 相机（E）

### E1 · 画面被切成三份、下半片绿

**根因（FACT，两处口径不一致）**：App 侧把预览封顶 1280×720 并 `clamp`，宿主侧 `v4l2-shim`
却按相机真实尺寸表枚举（最高 1920×1080）。guest 按 1920 协商并 mmap，`STREAMON` 只回 1280×720；
旧代码直接把 `d.w/d.h` 改成 1280×720，而 `bytesperline`/mmap 早已按 1920 定 → 消费者按 1920 宽读
1280 宽的撑行 = 横排三份；Y 平面只铺 720 行，其余和整块 UV 为 0 = 下半片绿。

**修法（`runtime/crates/v4l2-shim/src/lib.rs`）**：
1. 把 `PREVIEW_MAX_PIXELS = 1280*720` 写进 shim 的 `sizes=` 解析（超上限丢掉；整表都超就退回最小一档，不让相机消失）；
2. `open_session()` 不再改写 `d.w/d.h`（那是 guest 已 mmap 的契约），不一致只打日志；
3. `DQBUF`/`read()` 两条路径加 `nv12_letterbox()`：几何不一致时居中 1:1 画进 guest 几何，边框填 Y=16/UV=128。

**验证**：`cargo build -p v4l2-shim` + `make preloads` + `audit-preload-exports.sh` 全绿；
几何边界用等价 Python 跑 4 组（含两个方向互换），最大写入下标 < 目标长度；真机开相机看
`[v4l2] STREAMON: app serves AxB while guest negotiated CxD` 有没有打出来。

---

## 9. 远程桌面（I）

### I1 · 画面突然卡死，再也不恢复

**根因（FACT）**：`Socket.write` 没有超时 → writer 线程永久阻塞 → 页面收不到 `onclose` → 不重连。

**修法（`8c3f7891` / merge `376c331c`）**：4 s 写看门狗。**验证**：日志里有「远程推送卡住 XXXXms」；
USB 远程压力测试全程通过（用户验收）。

### I2 · 用完全程远程后本地桌面卡

**根因（FACT）**：最后一个客户端断开时，`setStreamingActive(false)` 只改码率，编码器仍攥着远程 Surface。
**修法**：断开时 `videoEncoder.stop()` + `detachRemoteSurface()`。

### I3 · 一直「等待首帧」

**根因（FACT）**：`receive_dmabufs()` 首行 `if (ctx->buf_count > 0) return 1;`。mutter 在会话启动时
已用本地 SurfaceView 那套完成 pickup，远程 attach 再推 `BUFS_READY` 被直接忽略。

**修法（`d38055eb`，走 B 路线）**：让 `receive_dmabufs()` 支持二次 `BUFS_READY` + 重建 framebuffer；
**不采用 A 路线**（切远程重启会话会杀掉桌面应用）。附带硬限制：编码器同一时刻只允许 1 块 in-flight
（`dequeueBuffer: attempting to exceed the max dequeued buffer count (1)`），B 路线落地时"多余槽扣留不还"
要改成每次 cancel 回队列。

### I4 · 小窗/比例不对就花屏

**根因**：编码尺寸与窗口尺寸不一致。**修法**：canvas `width/height:100%`，任意尺寸不锁比例。

### I5 · 远程切回本地黑屏（已知限制）

会话会接管显示后端，切回本地要重开 App。**发行说明必须带这一条**，不要当 bug 反复修。

---

## 10. 构建 / 发布 / 工具链（J）

### J1 · 上传 `HTTP 408 upload body timed out` / `connection reset`（约 631 s）

**根因（FACT）**：GitHub **单资产上限 2 GB**；本机 Clash 代理**单连接约 631 秒被掐**（两次失败
在 632 s / 631 s）。约 1.95 GB（1.81 GiB）要在 631 s 内传完 → 需要 **≥3.1 MB/s**。

**修法**：`curl POST https://uploads.github.com/...`（`gh release upload` 慢约 20 倍）；
选实测 ≥3 MB/s 的节点（`日本-三网精品优化-10-3倍` 实测 5.37 MB/s、362 s 成功）。

### J2 · 上传 `HTTP 422 Unprocessable Entity`

同名资产已存在且没 `--clobber`，或超 2 GB。**修法**：先删同名资产。

### J3 · `run-as: package not debuggable`

正式包不可调试。**修法**：走 content provider 的 execute 通道：

```bash
adb -s <serial> shell "content call --uri content://com.linuxhub.myth.diagnostics --method execute --arg <base64>"
```

### J4 · `adb shell ps` 里看不到 guest 进程

**FACT**：整个 guest 只有 `husk-bridges` 一个进程对 adb 可见。**所以任何"用 adb ps 判断进程在不在"
的结论都无效**（§38 就因此得出过一个错判）。

### J5 · 往 guest 注入命令，`/` 变 `、`、`.` 变 `。`

**根因（FACT）**：转换发生在 **adb 注入路径**（`input text`/`input keyevent` → app → guest），
不在 guest 输入法。用户本人用键盘打同一条命令完全正确。

**修法**：不要用 `input text` 打长命令；写脚本进 `/sdcard/*.sh` 执行，或走 guest 侧 `wtype`/`xdotool`。
**不要改 fcitx 的 `DefaultIM`** —— 那会把默认中文输入删掉，是倒退，且解决不了注入问题。

### J6 · 构建与安装

```bash
export JAVA_HOME="/Applications/Android Studio.app/Contents/jbr/Contents/Home"
sh gradlew :app:assembleRelease            # LinuxHub
adb install -r app/build/outputs/apk/release/app-release.apk   # 覆盖安装，保数据
cd ../husk && make loader DISTRO=ubuntu-24.04                   # 运行时
```

**纪律**：`构建成功 ≠ 能跑`。任何"修好了"必须附真机证据（截图 / 日志行 / 探针输出）。

---

## 11. 性能：5× 去哪了（K）

**历史数字与实测**：

| 项 | 2026-12-03 的历史数字（RMX3357） | 同机复测（出厂 loader） |
|---|---|---|
| 无缓存 | 19.13 µs | 23.63 µs |
| 全开 | **3.77 µs（5.1×）** | **13.39 µs（1.76×）** |
| 全开（PLE110） | 22.73 µs 无缓存基线 | 15.67 µs（1.45×） |

> 另有 2026-12-05 PLE110 预热版的一次记录：35.85 → 8.56 µs（4.19×），主体是挂载表节流
> `NR_MNT_EVERY 128→32`（§45）。**这三组不是同一次跑出来的，不能拼成一条"5×"。**

**第一条实锤（FACT，§50）**：`stat_like_inner()` 的父目录缓存快路进入条件是
`if nofollow && …` —— 2026-12-05 为修 LibreOffice 自定位（A8）而收窄成**只对 `AT_SYMLINK_NOFOLLOW` 开**。
Python `os.stat()` 走 follow（`flags=0`），**永远不进这条快路**；只有 `os.lstat()` 进。

同一次跑测得：`stat` 17.58 µs / `lstat` 8.37 µs（cache=7）→ follow 路径贵 2.1×。
syscall 账：200 次 `lstat` ≈ 14.6 条/次，其中 `readlinkat` 2.2 条/次 —— **即使 lstat 也在逐段走**，
说明父目录单槽快路并没有稳定命中。

**未结**：pdc 单槽为什么没命中；每条 stat 的 `gettid×2 + dup + fcntl + close×3` 能不能砍。

**规矩**：**不能拿 3.77 µs 直接换算成"比 PRoot 快多少"**——两次测的路径类型、设备、loader 都不同。
对外只写同机同 harness 的 A/B 数。

**缓存开关**：`NR_PERF_CACHE` 位掩码 `1|2|4`（`7` 全开），`NR_NOCACHE=1` 强制关。
出厂是**分阶段**：首启发 `0`，预热 marker（`~/.cache` 与 `~/.local/share/applications` 落地）后，
此后每会话发 `7`。原因：这套缓存曾与**全新容器首帧 139** 强相关。

---

## 12. 已经判死刑的方向（别再花时间）

| 方向 | 为什么不行 |
|---|---|
| 用 `ptrace` / `seccomp` 当常规实现路径 | 项目硬约束禁止；每条被拦的 stat 多一次信号，与提速方向相反 |
| 给 Chrome 系做"真沙箱"（假 namespace） | 本机内核没有 userns（`unshare --user` EINVAL、`/proc/sys/user/max_user_namespaces` 不存在） |
| 让 glibc 静态程序能跑 | seccomp 黑名单 `rseq`/`set_robust_list`，无解（A3） |
| 靠 `user.js` 强制项打开 Firefox GPU | 启动即 minidump 死（D4） |
| 玻璃背景在本环境做真折射 | SurfaceView 不进 RenderNode 树（D6） |
| 在 App 侧给单个应用加 chown/权限补丁 | 只会制造下一处漏掉的补丁（B3/F1） |
| 用 `adb ps` 判断 guest 进程存活 | 看不见（J4） |
| USB 直连另一部手机 | `untrusted_app` 打不开 `/dev/bus/usb/*`。可行路径是 **Wi-Fi adb**（guest 与宿主共享网络命名空间，`adb connect` 不需要端口映射）；USB 要在 App 内实现 adb server over `UsbDeviceConnection`（1–2 周） |
| Linux 单窗口进 Android 最近任务 | 当前是**一张** SurfaceControl，没有 per-window surface |

**远程端口**：bind `0.0.0.0`，HTTP `8080–8089` / HTTPS `8443–8452`；`/stream` 需 `?code=` 6 位配对码，
**无失败锁定**，别直接丢公网。

---

## 13. 日志在哪 / 排障纪律

| 文件 | 内容 |
|---|---|
| `<rootfs>/tmp/nr-execpolicy.log` | 每次 exec 的参数注入决策（`inject` / `skip` / `off`），静态 ELF 另有 `static-elf` 前缀行（真实路径视图） |
| `<rootfs>/tmp/nr-sigsys.log` | SIGSYS / SIGSEGV 记录（`sigsys\|nr=…`、`segv\|pc=…`） |
| `<rootfs>/tmp/doro-mimeapps.log` | 默认应用自检（归属 / `gio mime` / 四条 key） |
| `adb logcat` | 宿主侧；**看不到 guest 进程**（J4） |

排查顺序：先看有没有 `inject` 行（策略生效没），再看 `skip` 行（为什么没生效）。**不要靠二分猜。**

不要做的事：
- 不要用 `am force-stop` 操作用户的 App 进程
- 不要靠点击界面调试（桌面是触摸板模式，点不准）
- 不要为测试改产品配置；对照变量只放在单次命令里
- 不要覆盖桌面上的发布包
- 不要因为"某个应用不工作"就在 App 侧加一层补丁——先证明是 shim 的语义问题

---

## 14. 未验证清单（别当已完成）

- 16 KiB / 64 KiB 页设备（只在 QEMU 验证过）
- 5.1× 同机复现（见 §11）
- `/etc/husk/runtime-identity` 是烘焙镜像残留（`0.0.37` / `loader 5a28f920…` / `mode=upgrade`），
  运行时无读者，只让 `device-tests/23` 假失败；修法 **UNVERIFIED**
- 0.0.40 的完整设备门禁（`14-gate-a-acceptance.sh` 全量）未重跑；README 里的 38/0 仍是 0.0.39 证据
- `path-shim` 并发 / 符号链接竞争的定向压力测试
- Chromium 系真实网络、登录态、多标签、长稳、输入法/剪贴板/文件选择器
- 硬解在高通上的 A/B 复跑（确认 `OPEN_READY … codec=c2.qti.avc.decoder`）
- guest 里 apt 版 `adb` 连**宿主 adbd** 握手失败（原因未查清）
- 无障碍权限需用户手动授权（不是 bug，是 Android 限制）
