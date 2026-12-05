# 395 · Electron 子进程与集成终端：`MADV_DONTFORK` + glibc 私有 `forkpty` 路径

日期：2026-12-06（CST）。设备 PLE110 / Android / Husk guest `husk:husk`。
应用：`com.linuxhub.myth`，loader `83d700a2f1e5210b55c5f9b600aca7554dff4cfa2b1b77a4aae18100ab0ac0f4`。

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

## 5 · 仍未完成（UNVERIFIED / OPEN）

- **全新初始化尚未重跑**：本轮的 loader 已进 APK 资产并在当前已初始化会话真机通过；最终发布门禁仍需一次从零初始化。
- **真实 Chrome/Chromium 包尚未测试**：本轮证明的是共享 Electron/Chromium 启动、pty 和 exec-policy 层；
  Chrome 专用包、原生 sandbox 与 GPU 进程仍不能按“全 Chrome 完成”宣传。
- **GPU 仍不是稳定路径**：VSCode 验收显式使用 `--disable-gpu`；本轮目标为功能可用，不是 GPU 加速完成。
- `/proc/sys/fs/inotify/max_user_watches` 在 guest 读为 EACCES，Claude/VSCode 会打非致命警告，未阻塞本轮功能。
- Claude `main.log` 仍有 `[startup-perf] failed to save this run's window marks: EPERM`，属于体验/诊断持久化问题，未阻塞窗口与登录页。
