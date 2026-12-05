# 395 · Electron 子进程与集成终端：`MADV_DONTFORK` + glibc 私有 `forkpty` 路径

日期：2026-12-06（CST）。设备 PLE110 / Android / Husk guest `husk:husk`。
应用：`com.linuxhub.myth`。第 4.1–4.5 节的原始验收使用 loader
`864e84857dae18073a9b463f7385c9bf7a8a304bf5f21e796b4d6e4b94585bb4`、APK
`c33f2c83fe10dcbfd586fe32811e6fd87271a731e9fd6dd6a3fd83dc59a4a1ea`。

第 4.9 节是在随后修复 Chromium locale fd 竞态后的新 loader
`553be72ae841854ceefd5dff8058cc7b0cc285d4d791fba445400343703a2f31`、
APK `35013fcd39f327a421ba6be6e9870dd55b7ed6365c6633ab61180a67f1ca882f`
上的安装态回归。

## 1 · 现象（FACT）

Electron-as-Node 的最小 `child_process.spawn()` 在 fork 后直接 SIGSEGV：

```text
旧：EXIT null SIGSEGV
```

VSCode 的 `agentHost`、`shared-process`、`extensionHost`、`ptyHost` 曾出现 code 11。
普通 GUI 主窗口能起来后，集成终端仍然立即退出：

```text
processId: 13372
closed: Fork Test exit={"code":0,"reason":2}
/tmp/vscode-terminal-ok.txt 不存在
```

## 2 · 根因（FACT）

### 2.1 V8 把自己的大量 VMA 标成 `MADV_DONTFORK`

Electron 父进程现场：534 个 VMA 中 513 个带 `dc`（`VM_DONTCOPY`），包括 libc、loader、栈和堆。
普通 fork 子进程只剩 21 个 VMA，从 libc `_Fork()` 返回即 SIGSEGV。

### 2.2 `forkpty()` 绕过公开的 `fork()`

`node-pty/build/Release/pty.node` 的实际导入：

```text
U forkpty@GLIBC_2.17
U openpty@GLIBC_2.17
```

glibc `forkpty()` 反汇编显示它直接：

```text
bl c1a10 <__fork@@GLIBC_2.17>
```

这是 libc 内部调用，不会经过 loader 对公开 `fork` 的 interpose。因此即使普通 fork 已修，
node-pty 的子 shell 仍在 `forkpty()` 内丢掉 V8 映射，在 `execvp()` 前死亡。

## 3 · 修复

### Husk commit `b34ef45`

`runtime/crates/path-shim/src/lib.rs`：

- 普通 `fork()`：从 `/proc/self/smaps` 收集所有带 `dc` 的精确范围；
- 临时 `MADV_DOFORK`，调用原版 fork，然后父、子进程恢复 `MADV_DONTFORK`；
- 同一事务包装 glibc `forkpty()`，避免它从私有 `__fork` 绕过；
- 扫描、保存、恢复只用裸 syscall 与静态存储，不进入 malloc；
- `NR_FORK_DOFORK=0/off` 保留为回滚对照。

loader 导出门禁同时要求 `fork` 和 `forkpty`，最终 loader interpose 表也断言两者存在。

### Husk commit `9f4e33b`

`runtime/crates/path-shim/src/execpolicy.rs`：

- `ELECTRON_RUN_AS_NODE` 只在**目标是 Chromium 系 ELF** 时豁免，避免把继承该变量的
  `/usr/bin/cat`、`git`、`bwrap` 全记成 Chromium skip；
- `chrome_crashpad_handler` 明确排除，不再给它注入浏览器开关。

## 4 · 真机验证（FACT）

### 4.1 普通 fork 对照

```text
修复版：fork-dofork ranges=513
        EXIT 0 null

NR_FORK_DOFORK=0：
        EXIT null SIGSEGV
```

### 4.2 node-pty 最小复现

```text
forkpty-dofork ranges=517
NODE_PTY_PID 20508
NODE_PTY_OK
NODE_PTY_PID=20508
```

子进程后续 `signal=1` 来自测试脚本主动 `shell.kill()`，不是崩溃；修复前在 fork 后、写入文件前即 `signal=11`。

### 4.3 VSCode 集成终端

测试扩展自动创建 `vscode.window.createTerminal({ shellPath: "/bin/sh" })` 并发送命令，最终 guest 文件：

```text
INTEGRATED_TERMINAL_OK
TERMINAL_PID=31346
Name: dash
Pid: 31346
PPid: 30999
```

`PPid 30999` 是 `ptyHost` utility process。VSCode 日志 `SIGSEGV/code 11` 计数 0。

### 4.4 VSCode 编辑并保存

另一临时扩展在编辑器内插入文本并调用 `doc.save()`，读回磁盘：

```text
EDITOR_SAVE_OK
LINUXHUB_EDIT_OK
hello from LinuxHub
```

因此“打开窗口”之外，编辑、保存、集成终端三条用户路径均通过。

### 4.5 Claude Desktop

```text
claude-desktop --version
18.35363.2
```

后台启动后主进程及子进程持续存活，`main.log` 到达：

```text
topFrameUrl: 'https://claude.ai'
mainView backgroundThrottling restored (... boot: done ...)
System CA prewarm finished
```

真实窗口渲染到 Claude for Linux 的 `Get started` 登录入口。启动日志里：

```text
chrome_crashpad_handler: unrecognized option '--no-sandbox'  → 0
execpolicy electron-run-as-node false positives (cat/git/bwrap) → 0
crashpad-helper skip 记录 → 1
```


### 4.6 默认启动参数注入（2026-12-06 追加，Husk `9fe2025`）

此前 VSCode 无参数启动会先走 X11/GLX，`glXQueryExtensionsString` 返回 NULL，
两种 EGL display type 都初始化失败。通用 exec policy 现在只在调用方没显式指定时补：

```text
--ozone-platform=wayland
--disable-gpu
```

真机进程命令行确认两个参数由 shim 注入，启动命令本身没有传它们：

```text
--no-sandbox --in-process-gpu --password-store=basic \
--ozone-platform=wayland --disable-gpu
```

`--use-gl=` 或显式 `--ozone-platform=` 仍优先，保留后续 GPU 实验入口。这里的
`--disable-gpu` 是功能保底，不是“Chromium GPU 已完成”。

### 4.7 Android 占位 MAC 与 VSCode 设备身份（Husk `9fe2025`）

Android 对本域隐藏网卡真实 MAC，guest 里所有接口都报 `00:00:00:00:00:00`。
VSCode 的 `os.networkInterfaces()` 会把这个值当作禁用占位地址，抛
`Unable to retrieve mac address`，工作台初始化中止。

shim 现在只对非 loopback 的 `ARPHRD_ETHER` 占位 MAC 合成稳定的本地管理单播地址：

```text
wlan0  02:4c:48:94:68:3c
vgate0 02:4c:48:5a:e0:25
tun0   02:4c:48:00:4c:b8
tun1   02:4c:48:ee:34:38
lo     00:00:00:00:00:00
```

这是 Node 可见的元数据，不修改 Android 宿主真实网卡。修复后
`Unable to retrieve mac address` 计数 0，window、extension host 正常创建。

### 4.8 默认启动链完整验收，以及 Workspace Trust 假阴性（LinuxHub `d4e268fe`）

这轮先抓到了一个错误诊断：`ptyHost` 活着、线程/fd 正常，但终端 API 超时。
真正的阻塞不是 ptyHost 心跳，也不是 `forkpty` 再次崩溃，而是 VSCode 首次打开
非受信目录时弹出的 **Workspace Trust** 模态框：

```text
Do you trust the authors of the files in this workspace?
Creating a terminal process requires executing code
```

信任确认之前，终端模型可以创建、面板也能显示，但不会建 pty。真机同时观察到：

```text
ptyHost 进程存活，RSS ~116 MB，19 threads
全部进程 fd 中 /dev/ptmx、/dev/pts/* = 0
main.log 无 SIGSEGV / SIGTRAP / code 11
```

自动化验收用 VSCode 官方开关跳过首次交互层（不是产品补丁）：

```text
--skip-welcome --skip-sessions-welcome --skip-release-notes --disable-workspace-trust
```

启动命令仍**没有**传 `--ozone-platform` / `--disable-gpu`，由 exec policy 自动注入。
最终测试扩展结果：

```text
edit applied=true saved=true
processId=5683
terminal-sent
```

磁盘读回：

```text
DEFAULT_EDIT_OK
BEFORE
```

```text
INTEGRATED_TERMINAL_OK
TERMINAL_PID=5683
```

主日志 `SIGSEGV|SIGTRAP|code 11|crashed` 计数 0；
`unrecognized option '--no-sandbox'` 计数 0。VSCode 的编辑保存与集成终端两条
真实用户路径均通过。

结论更正：此前记录的“默认启动后 terminal `processId timeout`”是 Workspace Trust
模态框造成的假阴性，不是 ptyHost 通信故障。真实用户首次打开目录需要确认一次信任，
这是 VSCode 的正常安全行为；产品需要保留这个确认，而不是代码绕过。

## 5 · 仍未完成（UNVERIFIED / OPEN）

- **全新初始化尚未重跑**：loader 与 Kotlin asset hash 已固化进 APK，当前已初始化会话真机通过；最终发布门禁仍需一次从零初始化。
- **真实 Chrome/Chromium 包尚未测试**：本轮证明的是共享 Electron/Chromium 启动、pty 和 exec-policy 层；
  Chrome 专用包、原生 sandbox 与 GPU 进程仍不能按“全 Chrome 完成”宣传。
- **GPU 仍不是稳定路径**：默认策略自动注入 `--disable-gpu` 保底；显式 `--use-gl=` 保留为实验入口，
  Chromium GPU 进程仍 OPEN。
- `/proc/sys/fs/inotify/max_user_watches` 在 guest 读为 EACCES，Claude/VSCode 会打非致命警告，未阻塞本轮功能。
- Claude `main.log` 仍有 `[startup-perf] failed to save this run's window marks: EPERM`，属于体验/诊断持久化问题，未阻塞窗口与登录页。
- Workspace Trust 首次确认是正常安全交互，不应通过产品级代码绕过；自动化测试可用官方 `--disable-workspace-trust`。


## 4.9 · 新 loader 覆盖安装后的 Electron 回归（2026-12-06 追加）

LinuxHub `c80b3894` 把 Chromium locale fd 竞态修复后的 loader `553be72a…` 写入
APK，覆盖安装后运行时冻结清单确认为
`assets=husk-runtime-chromium-access-race-20261206`。在同一安装态重新跑了
VSCode 与 Claude Desktop，避免用 4.1–4.5 的旧 loader 结论代替当前状态。

### VSCode 1.149.0

启动命令没有显式传 `--no-sandbox`、`--ozone-platform` 或 `--disable-gpu`；实际
cmdline 仍由 exec policy 自动补齐：

```text
--no-sandbox --in-process-gpu --password-store=basic
--ozone-platform=wayland --disable-gpu
--enable-features=NetworkServiceInProcess2
```

临时开发扩展执行真实编辑和终端：

```text
edit_applied=true
edit_saved=true
DEFAULT_EDIT_OK
INTEGRATED_TERMINAL_OK
TERMINAL_PID=26469
dash
```

主日志负向检查：

```text
SIGSEGV|SIGTRAP|code 11|crashed = 0
unrecognized option '--no-sandbox' = 0
```

### Claude Desktop 18.35363.2

Claude 会拒绝 `--remote-debugging-port`，这是应用自身安全策略。去掉调试开关后
按默认方式启动，主进程及子进程存活，日志加载 `topFrameUrl: 'https://claude.ai'`，
真实 Wayland 窗口显示 `Claude for Linux` / `Get started`。启动拒绝计数 0。

截图与完整记录：

```text
LinuxHub docs/design/evidence/396-chromium-installed-apk-20261206/
```
