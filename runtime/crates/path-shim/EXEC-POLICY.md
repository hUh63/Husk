# exec 策略：特征表、保底与日志

一条 exec 该补什么参数，只在 `execpolicy.rs` 一处决定。这份文件是给**人**看的
同一份表；改规则时两边一起改。

## 覆盖面（诚实版）

| 入口 | 是否经过本策略 |
| --- | --- |
| `execv` / `execvp` / `execvpe` / `posix_spawn` / `system` | 是（都折到 `execve` 钩子） |
| `execveat` | 是（被折成一次 `execve`，含 dirfd 相对路径） |
| `execveat(AT_EMPTY_PATH)` / `fexecve` | 返回 `ENOSYS`，glibc 回退到 `/proc/self/fd/N` 再走 `execve` |
| 裸 `syscall(SYS_execveat, …)` | **否**（内核层没有拦截点） |

> 早先文件头写的是"没有任何入口能跳过它"。这句是错的，已改。

## 特征表

| 特征 | 判定 | 动作 |
| --- | --- | --- |
| 同目录存在 `chrome-sandbox` **且目标为 ELF** | `chromium_like()` 规则 1 | 补 `--no-sandbox` |
| basename ∈ {chrome, chromium, chromium-browser, google-chrome, google-chrome-stable, electron, brave, brave-browser, msedge, microsoft-edge} | `chromium_like()` 规则 2 | 补 `--no-sandbox` |
| guest 路径 == `/opt/firefox/firefox-bin` 或 `.real`，且**不是子进程** | `ensure_args()` | 补 `-profile /opt/firefox/doro-profile` |
| 其余（Claude Code 这类单文件 ELF、纯 CLI 工具） | — | **不注入**，只记日志 |

## 保底（fail-open：宁可少补，不可把应用弄起不来）

1. 分配失败、目标不可读、规则依赖的文件不存在 → **原样放行**并记 `skip|…`
2. 同目录有 `chrome-sandbox` 但目标不是 ELF（脚本/包装器）→ 不补，记 `skip|chromium|dir/sandbox-but-not-elf`
3. 参数已存在 → 一个都不加（调用方永远优先）
4. `NR_EXEC_POLICY_OFF=1` → 整层关掉，记 `off|env|NR_EXEC_POLICY_OFF`
5. `NR_EXEC_POLICY_LOG=off` → 只关日志，不影响注入

## 日志

`<rootfs>/tmp/nr-execpolicy.log`，一行一条：

```
execpolicy|pid=1234|inject|chromium|--no-sandbox|/opt/etest/electron
execpolicy|pid=1240|skip|firefox|no-profile-dir|/opt/firefox/firefox-bin
execpolicy|pid=1241|off|env|NR_EXEC_POLICY_OFF|/usr/bin/foo
```

排查顺序：先看有没有 `inject` 行（判断策略有没有生效），再看有没有 `skip` 行
（判断为什么没生效）。不要再靠二分猜。

## 已知缺口（记账，不假装已解决）

- `/opt/firefox/{firefox-bin,doro-profile}` 是硬编码。换发行版或新初始化后若不存在，
  **静默不注入**（现在至少有一条 `skip|firefox|no-profile-dir` 日志）。
- `chrome_crashpad_handler` 等同伴二进制会因规则 1 一起吃 `--no-sandbox`（无害，未验证是否有副作用）。
- 裸 `syscall(SYS_execveat)` 不可覆盖。
