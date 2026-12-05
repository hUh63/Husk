# 396 · Chromium locale 首次 access 的 fd 复用竞态（2026-12-06）

## 1 · 测试对象与反证

guest 测试树安装的是 Debian bookworm 原生 Chromium：

```text
chromium 150.0.7871.100-1~deb12u1
chromium-common 150.0.7871.100-1~deb12u1
chromium --version PASS
```

未修改 Chromium，默认 Husk fake-root 启动在 `variations::VariationsService::EnsureLocaleEquals()`
处 `SIGTRAP`，退出码 133。已排除：

- locale 环境变量组合：`LANG` / `LC_ALL` / `LANGUAGE` 全部仍 133；
- `--lang=en-US`、`en_US`、`zh-CN`、`en`、`C` 全部仍 133；
- resources/PathProvider 正常，`/usr/lib/chromium/locales/en-US.pak` 真实存在且可读；
- `NR_FAKE_ROOT=0` 时同一条 headless 启动 `RC=0`，并输出
  `<html><head></head><body></body></html>`。

因此根因锁定在 Husk fake-root 的 `access()` 路径，不是 Chromium locale 数据或动态链接。

## 2 · 精确根因

在 `fake_access_path()` 中给目标路径插桩，记录 `resolve_final()` 返回值及其
`fstat(dev, ino)`；随后在 `fake_access_parents()` 记录再次读取 `/proc/self/fd/<N>`
得到的路径。关键序列：

```text
FA after-resolve fd=23 dev=65097 ino=3835447
FA after-own-patch fd=23 dev=65097 ino=3835447
FA final_fd=23
FA final=/memfd:husk-virt (deleted)
FA parents prefix mismatch
FA result ERR=13
```

另一个并发调用随后得到 `fd=25`，同一路径正常。结论（FACT）：

1. `resolve_final()` 返回的 fd 在刚拿到时确实指向 `en-US.pak`；
2. 多线程 Chromium 在两次检查之间关闭/复用了这个 fd 号；
3. `fake_access_parents()` 用 `/proc/self/fd/<N>` 第二次反查路径，拿到的是新 fd 的
   `memfd`，于是误判为逃出 rootfs 并返回 `EACCES`；
4. Chromium 把第一次 `PathExists=false` 缓存成空 application locale，后面的
   `access()` 成功已经来不及，最终 `CHECK_EQ(locale, application_locale())` SIGTRAP。

这不是权限位、owner 表或 fake uid 问题。

## 3 · 修复

Husk `0813937`：父目录 X 权限检查改为对已经规范化的 guest 路径逐级
`rc::resolve_final(rootfd, prefix, true)`，每个父目录立即 `fstat` 并做
`fake_access_mode(X_OK)`；不再通过最终 fd 号反查宿主路径。这样不会依赖一个会被
并发复用的 fd 号，同时仍保留 chroot 的 symlink/`..` 边界语义。

loader SHA256：

```text
553be72ae841854ceefd5dff8058cc7b0cc285d4d791fba445400343703a2f31
```

## 4 · 真机验证

修复 loader 在 guest 真机、`NR_FAKE_ROOT=1`、默认 fake-root 身份下，Chromium
headless about:blank 连续 5 次：

```text
RUN=1 RC=0 DOM=1
RUN=2 RC=0 DOM=1
RUN=3 RC=0 DOM=1
RUN=4 RC=0 DOM=1
RUN=5 RC=0 DOM=1
PASS_RUNS=5/5
```

同时跑 `runtime-probe coverage`：

```text
ACCESS_ROOT read=-1/13 write=-1/13 exec0=-1/13 exec5=0/0
ACCESS_USER parent=0/0 owned=0/0
...
```

以及 rootfd 并发 close_range 回归：

```text
ROOTFD_RACE stat_ok=8 stat_fail=0 access_ok=8 access_fail=0 range_ok=500 range_fail=0 first_errno=0
```

## 5 · 默认 exec-policy 与真实 Wayland 窗口

修复 loader 作为外层加载器启动 `usr/bin/env`，再由 `env` 执行 Chromium；命令本身
**没有**传 `--no-sandbox`，且没有设置 `NR_EXEC_POLICY_OFF=1`。真机 `/proc/<pid>/cmdline`
实际变成：

```text
chromium --no-sandbox --in-process-gpu --password-store=basic   --ozone-platform=wayland --disable-gpu   --enable-features=NetworkServiceInProcess2 ...
```

说明默认 exec-policy 已在实际启动链上补 `--no-sandbox` / Wayland / GPU 保底。

真实 Wayland（非 headless）窗口也通过：

- `WAYLAND_DISPLAY=wayland-0`、`XDG_RUNTIME_DIR=/tmp/runtime-husk`；
- 进程持续存活；
- DevTools `/json/version` 返回 `Browser: Chrome/150.0.7871.100`；
- `/json/list` 有 `page about:blank`；
- `adb screencap` 实际看到 Chromium 窗口、地址栏和页面。

进一步用本地 HTML 验证 JS/中文：

```text
TARGET page file:///tmp/chromium-smoke.html 'Chromium JS OK 中文'
PROC_ALIVE=1
```

页面脚本把 `<title>` 从 `PENDING` 改成 `Chromium JS OK 中文`，证明页面 JS、DOM 和
中文字体链在本机真实 Chromium 窗口里工作。截图时 Android 的“检测到 LinuxHub 获取
无障碍权限”系统模态框覆盖在下层，但不影响 Chromium 进程、窗口和 DevTools page target；
这不是 Chromium 渲染故障。

## 6 · 边界

这证明 **Chromium 已越过启动崩溃点，并可用真实 Wayland 窗口加载/执行本地网页**，
不等于 Chrome 全链路完成。仍待验/待做：

- 真实网络网页、登录态、多标签与长稳；
- renderer/network child 的完整进程矩阵和长期资源曲线；
- 输入法、剪贴板、文件选择器等桌面集成；
- ANGLE/SwiftShader/GPU 路径（当前默认仍是 `--disable-gpu` 保底）；
- Debian Chromium 包尚未 vendor 进 LinuxHub 初始化资产；
- 尚未把修复 loader 重新打进 APK 资产并跑全新初始化。
