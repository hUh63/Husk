# 日常 bug 手册（遇到什么 → 怎么修）

> 只记**真机上真出现过、并且真修好了**的问题。每条写四件事：你会看到什么、原因是什么、
> 具体怎么修（文件/命令/开关）、修完怎么确认。
>
> 不写benchmark 口径、不写审计结论、不写"待验证清单"——那些在 `LEDGER.md`。
> Agent 版精简清单在 LinuxHub `AGENT_BRIEF.md`，两份冲突时以本文件为准。

---

## 0. 先判断是哪一层（改错层 = 白改）

| 症状 | 层 | 去哪改 |
|---|---|---|
| 进程起不来、`rc=159`、`Cannot fork`、找不到 `.so` | 运行时 | Husk（`runtime/`） |
| 花屏、黑边、鼠标两个、窗口卡死 | 呈现协议 | HuskWD |
| 初始化卡住、图标不对、远程桌面、键条、无障碍 | Android App | LinuxHub（本机 `LinuxHub-2.0/`） |
| 某个应用单独坏、别的都正常 | **先怀疑它自己**，再怀疑 shim | 最后一个才是 App 侧补丁 |

---

## 1. 打不开 / 一开就崩

### 1.1 应用里点「用浏览器打开」→ 弹崩溃报告、网页空白、二维码出不来

**你会看到**：微信「仅传输文件」、别人弹的二维码、应用内的网页登录，弹出来的浏览器窗口什么都不显示，
或者直接弹崩溃报告。自己手动开浏览器反而正常。

**原因**：应用是用**裸二进制路径**拉起浏览器的，走了和正常启动**不同的那条入口**，没经过 exec 策略
（缺 `--no-sandbox`、缺 GPU 兜底），所以必崩；而且它拉起的实例不带会话环境（locale/证书/代理），
页面能开、资源拉不下来 → 二维码白框。

**怎么修**：统一入口，不要在应用侧打补丁。
1. 确认 exec 策略生效：`grep inject <rootfs>/tmp/nr-execpolicy.log` 要有 `inject|chromium|--no-sandbox,…`；
2. 没有这一行 → 检查 `chromium_like()` 是否认得这个包（名字表 / 同目录 `chrome-sandbox` /
   `chrome_100_percent.pak` 或 `resources/app.asar` + 目标本身是 ELF）；
3. 应用内跳转统一走 app 内 WebView 或系统 MIME 入口，禁止应用自己拼二进制路径。

**确认**：从应用里点进去，同一个页面能正常出二维码，`logcat` 里没有 `Trace/breakpoint`。

---

### 1.2 点图标没反应 / Dock 没图标 / 图标显示成一个 exe

**你会看到**：应用列表里有名字有图标，点开能跑，但 Dock 是空白或者直接显示可执行文件图标。

**原因**：`.desktop` 里 `Name`/`Icon`/`Exec` 没写全，`Exec` 指裸二进制，桌面只能拿文件本身当图标。

**怎么修**：改 `.desktop` 三个字段——`Name`（人看的）、`Icon`（主题图标名或绝对路径）、
`Exec`（全路径，最好指向包装器）。别在 App 侧给这个应用单开特例。

**确认**：从抽屉启动和从 Dock 启动，图标一致。

---

### 1.3 CC Switch 之类的 WebKitGTK 应用，一开就是纯白窗口

**原因**：WebKit 的 DMABUF renderer 和容器 GPU 合成不兼容。

**怎么修**：给它包一层启动脚本，导出
```sh
WEBKIT_DISABLE_DMABUF_RENDERER=1
```

**确认**：窗口出内容，不再全白。

---

### 1.4 CC Switch 切换供应商后报「无法加载配置」/ `os error 2`

**原因**：CC Switch 每次切换供应商都会**重写** `~/.codex/config.toml`，把 `model_catalog_json`
写回一个 `$HOME/...` 的 guest 绝对路径；而 codex 是**静态程序**，路径不翻译，于是打不开。

**怎么修**（二选一，长期用第二个）：
1. 一次性：把那一行改成 rootfs 前缀的真路径（`$NR_ROOTFS/home/<user>/.codex/…`）；
2. 一劳永逸：在 CC Switch 里编辑该供应商，把「模型目录 / model catalog」一栏**清空**，
   让 codex 回落内置目录（官方号就是这么跑的）。

**确认**：`codex login status` 能正常输出（`Not logged in` 也算配置加载成功）。

---

### 1.5 codex / 自建供应商发消息一直「重连中」，不回复

**原因**：`base_url` 少了 `/v1`。请求打到站点首页拿到一坨 HTML，解析失败，前端表现就是一直转。

**怎么修**：`~/.codex/config.toml` 里 `base_url = "https://<host>/v1"`（**必须带 `/v1`**）。

**确认**：
```sh
curl -s -o /dev/null -w '%{http_code} %{content_type}\n' -X POST https://<host>/v1/responses
# 要 200 + application/json；拿到 text/html 就是还少一段路径
```

---

### 1.6 LibreOffice（Office）打不开 / 打开是空白

按这个顺序查，三个都是真出现过的独立原因：

1. **`exec: /usr/bin/oosplash: not found`** —— `soffice` 靠 `[ -h "$f" ]` 自定位，我们的
   `lstat` 曾经跟随软链，循环不执行。修法在 `stat_like_inner`：只有 `AT_SYMLINK_NOFOLLOW`
   才走父目录快路，miss 分支用不跟随的 `resolve_parent`（`b836369`）。
2. **`Failed to open display`** —— 会话是纯 Wayland，环境里没有 `DISPLAY`/`XAUTHORITY`，
   而 LO 24.2 只有 X11 后端。修法：会话启动时导出
   `DISPLAY=:0` + `XAUTHORITY=/tmp/runtime-husk/.mutter-Xwaylandauth.*`。
   **这条不是 Office 专属，所有 X11 应用都吃它。**
3. **渲染后端** —— 只给 LibreOffice 加 `SAL_USE_VCLPLUGIN=gtk3`（这是唯一一个真正的 per-app 变量）。

**确认**：`xdpyinfo` 能连；`soffice --writer` 出窗口；文档能编辑保存。

---

### 1.7 VS Code / Claude 桌面 / ChatGPT 桌面 打不开

四个不同原因，按日志分流：

| 日志里的关键行 | 原因 | 修法 |
|---|---|---|
| `setuid_sandbox_host.cc` / `No usable sandbox` / `rc=133` | 没有 user namespace，`--no-sandbox` 没注入 | exec 策略幂等补 `--no-sandbox`（子进程 `--type=` 不重复补） |
| `FATAL:proc_util.cc(76)` | `/proc/<pid>/status` 返回成可写 memfd；`openat(proc_fd,"self/fd/")` 被拒 | 合成文件改真 `O_RDONLY`；放行同进程 `self/fd`、`thread-self/fd` |
| `EnsureLocaleEquals` | fd 复用竞态：权限检查二次反查最终 fd 拿到 memfd，误判 EACCES | 父目录 X 权限检查改成按 guest 路径逐级解析（`0813937`） |
| `bootstrap failed` / `EROFS` / `codex: ... ENOENT` | 静态 ELF 路径不翻译 | `static_elf()` 判定 + 给 `HOME`/`CODEX_HOME`/`XDG_*`/`TMPDIR`/`PWD` 加 rootfs 前缀 |
| 子进程 SIGSEGV（Electron） | V8 的 `MADV_DONTFORK` VMA 被继承 | fork 窗口内临时 DOFORK，`fork` 与 `forkpty` 共用同一事务（`b34ef45`） |
| HTTPS 全失败 / 一直连不上 | 静态程序拿不到信任锚 | 注入 5 个 CA 变量，且**探到证书才补**（`c14fe23`） |

**确认**：进程常驻、窗口出来、日志里 `inject|chromium|…` 和 `static-elf` 两类行都在。

---

### 1.8 `claude` 报 `cd: can't cd to /sdcard/.../tmp/home` 或 `mkdir: 无法创建目录`

**原因**：这是 `/sdcard` 上 `..` 词法折叠的**下游**，加上这个 CLI 自己会 `mkdir /tmp/claude-<uid>`
（`EEXIST` 直接退出）。它内含**内联 `svc`**，绕过 shim，所以绝对路径一套看到宿主、dirfd 一套看到 guest。

**怎么修**（两条一起）：
1. `/sdcard` 树内 `..` 折叠后放行，折出界仍拒绝（`fe26a42`）；
2. 用 `husk-agent` 包装器启动这类 CLI：`HOME`/`TMPDIR`/cwd 都指向 **rootfs 前缀的真路径**，
   两条链看到同一个目录，分歧消失。

**确认**：`claude --version`、`claude -p hi` 走到 `Not logged in · Please run /login` 即通过。

---

## 2. 系统级报错

### 2.1 `/bin/sh: 1: Cannot fork`

**原因**：guest 跑的是**发行版原版 glibc**，fork 时调 `set_robust_list`/`clone3`，被 Android seccomp 杀。

**怎么修**：确认在用的是打过补丁的 libc（`LIBC_PATCHED_SHA256` 前 12 位 `49a8d4150510`），
看 `ensureInstalled` 日志里 `tree=` 和 `want=` 是否一致。

---

### 2.2 `Bad system call` / 退出码 159

**原因**：子进程把环境清空了（`env -i` 之类），丢了加载器变量 → 绕过加载器直接跑真 ELF → 撞 seccomp 黑名单。
黑名单：`rseq(293)`、`set_robust_list(99)`、`get_robust_list(100)`、`open_by_handle_at(265)`、
`kcmp(272)`、`clone3(435)`、`futex_waitv(449)`、`io_uring_setup(425)`。

**怎么修**：`ExecEnv::prepare` 跨 `env -i` 传播加载器参数（`17f1ba8`）。

**边界**：`gcc -static` 的 glibc 静态程序**必死、无解**（启动必调 `rseq`）。要静态就用 musl / Rust / bionic。

---

### 2.3 冷启动首帧崩（`SIGSEGV` / 139）

**原因**：三层性能缓存与"全新容器首帧"强相关，具体层没定位。

**怎么修**（不要一上来就关死缓存）：
1. `NR_NOCACHE=1` 跑一次对照，确认是缓存相关；
2. 逐位开 `NR_PERF_CACHE`（`1|2|4`）定位是哪一层；
3. 出厂用**分阶段**：首启发 `0`，预热 marker 落地后每会话发 `7`。

---

### 2.4 `mkdir: 无法创建目录 "…/files/tmp": 权限不够` / `mkdir -p` 返回 0 但没建

**原因**：共享存储里含 `..` 的路径曾被一律拒绝，`mkdir -p` 的父目录探测返回 ENOENT。

**怎么修**：`/sdcard` 树内折叠后放行、折出界拒绝（`fe26a42`）；目录尽量由 **App 在宿主侧**建好，
脚本里用不带 `-p` 的 `mkdir` 兜底。

---

## 3. 显示 / 视频

### 3.1 花屏、竖条纹噪声

**原因**：编码器/呈现链把 vendor buffer 当线性 RGBA 读，stride / format / modifier 不匹配。

**怎么修**：压紧 stride（`d38055eb`）。**先查这三个，别先怀疑浏览器。**

---

### 3.2 小窗或比例不对就花屏，全屏正常

**原因**：编码尺寸与窗口尺寸不一致。

**怎么修**：canvas `width/height:100%`，任意尺寸不锁比例（`d38055eb`）。

---

### 3.3 画面有黑边

**原因**：链路里做了等比缩放。**怎么修**：删掉缩放。

---

### 3.4 视频每几秒顿一下（声音不卡、音画对得上）

**原因**：不是音频、也不是主机呈现（都实测无丢帧）。是 guest 里**纯 CPU 合成**
（Software WebRender 的 `SwComposite`：YUV→RGB + 缩放 + 混合），叠加 swap 快满，两者互相放大。

**怎么修**：
1. 先把最贵的软解关掉：`media.av1.enabled=false`，站点回落 H.264/VP9；
2. 根治方向是让浏览器能上 GPU（Chromium 走 ANGLE + Turnip；Firefox 自己探测失败，靠 pref 掰会崩）。

**别做**：往 `user.js` 灌 `gfx.webrender.all` + `software=false` → Firefox 启动即 minidump 崩。

---

### 3.5 玻璃背景是白板或黑板

**原因**：玻璃画的是录制纹理，而桌面是 SurfaceView —— 独立 surface，不进 Compose 的 RenderNode 树。
page 槽采到浅底 = 白板；overlay 槽采到 page 的黑底 = 黑板。

**怎么办**：这环境下不做真折射。按"半透明 + 主题色"实现，别承诺折射效果。

---

## 4. 输入

### 4.1 软键盘按 Ctrl+C 没反应（单键正常）

**原因**：**输入法不一样**。Gboard 走 `commitText()`；微信输入法走
`InputConnection.sendKeyEvent()`（按键事件），不调 `commitText`。而 `sendKeyEvent` 里
`if (event.isPrintingKey) return false` 把这些键直接丢了。

**怎么修**：`sendKeyEvent` 全部转进同一条通路，按「有无 Ctrl/Alt/Meta」分流：
- 可打印 + 无修饰 → 当文本（有锁则按组合键发）；
- 其余（带修饰 / 控制键）→ 按键码。

**规矩**：不要只兼容某一家输入法，所有 IME 都必须生效。

**确认**：微信输入法 + Gboard 下，Ctrl+C / Ctrl+Z / Ctrl+A 都要能用。

---

### 4.2 蓝牙 / 外接键盘打不出中文

**原因**：Android 的 IME 不接管硬件键盘。

**怎么修**：与远程桌面同一套语义——中文走**宿主输入法整词确认后回灌**，不要一个键一个键塞。

---

### 4.3 出现两个鼠标

**原因**：宿主指针和 guest 指针同时在画。
**怎么修**：只留 guest 光标（`localCursor=false`），坐标直接驱动 guest 指针。

---

### 4.4 鼠标移到窗口下方再回来就卡死

**原因**：重新进入窗口时指针重定位丢了。
**怎么修**：重新 attach 后按最后位置补投一次绝对坐标（`reassertPointer()`）；
`blur` / `lostpointercapture` / `pointercancel` / `visibilitychange` 只松按键，不松通道。

---

### 4.5 双指捏合呼不出功能键条 / 键条被键盘盖住

四个坑，都是布局问题：
1. 双指手势要挂在**整个显示层之上**，不能挂在 guest 内部，否则收不到；
2. 键条必须 `imePadding` 跟着键盘走，固定贴底就会被键盘盖住；
3. 尺寸是"按键簇的包围盒"，不是一整屏的板；
4. 形状/配色别自己发挥：半透明直角板、常驻两行、矢量箭头、`⌨` 常驻淡紫底、`✕` 纯紫字符无背景（`05f6b997`）。

---

### 4.6 每次重装 / 重启都要重新开无障碍

**原因**：Android 不允许应用自动开无障碍，这是系统限制，不是 bug。

**怎么修**：初始化第二页引导用户手动开一次；再做自愈检查，掉了就提示。
**别承诺**"装完即用"，也别去做"自动授权"。

---

## 5. 相机

### 5.1 画面被切成三份、下半片绿

**原因**：App 侧把预览封顶 1280×720，宿主侧 v4l2-shim 却按相机真实尺寸枚举（最高 1920×1080）。
guest 按 1920 协商并 mmap，`STREAMON` 只回 1280×720 → 消费者按 1920 宽读 1280 宽的撑行 = 三份；
Y 平面只铺 720 行，其余和 UV 全 0 = 下半绿。

**怎么修**（`runtime/crates/v4l2-shim`）：
1. 把 `1280*720` 上限写进 shim 的 `sizes=` 解析（超上限丢掉；整表都超就退回最小一档，别让相机消失）；
2. `open_session()` 不要再改写 `d.w/d.h`（那是 guest 已 mmap 的契约），不一致只打日志；
3. `DQBUF`/`read()` 加 `nv12_letterbox()`：几何不一致时居中 1:1 画进去，边框填 Y=16 / UV=128。

**确认**：相机看到的是单份正常画面；日志里若有
`STREAMON: app serves AxB while guest negotiated CxD` 说明还在协商不一致。

---

## 6. 远程桌面

### 6.1 画面突然卡死，再也不恢复

**原因**：`Socket.write` 没有超时 → writer 线程永久阻塞 → 页面收不到 `onclose` → 不重连。

**怎么修**：4 s 写看门狗（`8c3f7891`）。
**确认**：日志里能看到「远程推送卡住 XXXXms」，之后自动恢复。

### 6.2 用完远程回本地，本地桌面卡死

**原因**：最后一个客户端断开时只改了码率，编码器仍攥着远程 Surface。

**怎么修**：断开时 `videoEncoder.stop()` + `detachRemoteSurface()`。

### 6.3 远程一直「等待首帧」

**原因**：mutter 在会话启动时已用本地那套完成 buffer pickup，远程 attach 再推 `BUFS_READY`
被 `receive_dmabufs()` 的 `if (ctx->buf_count > 0) return 1;` 直接忽略。

**怎么修**：支持二次 `BUFS_READY` 并重建 framebuffer（`d38055eb`）。
**不要**用"切远程就重启会话"这条——会杀掉桌面应用。

### 6.4 从远程切回本地是黑屏

**已知限制**：远程会接管显示后端，切回要重开 App。**写进发行说明**，不要当 bug 修。

---

## 7. 装东西 / 传东西 / 调东西

### 7.1 `run-as: package not debuggable`

正式包不可调试。走 content provider：

```bash
adb -s <serial> shell "content call --uri content://com.linuxhub.myth.diagnostics --method execute --arg <base64>"
```

### 7.2 上传大文件：`HTTP 408` / `connection reset`（约 631 s 断）

**原因**：GitHub 单资产上限 2 GB；代理单连接约 631 秒被掐。1.95 GB 要在 631 s 内传完 → 需 ≥3.1 MB/s。

**怎么修**：用 `curl POST https://uploads.github.com/...`（`gh release upload` 慢很多）；
换实测 ≥3 MB/s 的节点。同名资产冲突报 `422` 就先删掉再传。

### 7.3 往 guest 注入中文命令，`/` 变成 `、`

**原因**：转换发生在 adb 注入路径（`input text` → app → guest），不是 guest 输入法。
**怎么修**：别用 `input text` 打长命令，写脚本进 `/sdcard/*.sh` 执行。
**不要**改 fcitx 的 `DefaultIM`（会把默认中文输入删掉，且没用）。

### 7.4 `adb shell ps` 看不到 guest 里的进程

**原因**：整个 guest 只有 `husk-bridges` 一个进程对 adb 可见。**所以"用 adb ps 判断进程在不在"一律无效**。

**怎么修**：走 §7.1 的 execute 通道，或看 `/sdcard/out.txt` 这类落盘输出。

### 7.5 装了新包 / 换了 assets，行为却没变

**原因**：`ensureInstalled()` 只比较「设备上的文件 hash == `LOADER_SHA256` 常量」。
只换 assets 不改常量 = 应用认为已装好，继续跑旧 loader。

**怎么修**：`LOADER_SHA256`、`LIBC_PATCHED_SHA256`、`ASSET_REVISION` 三个必须同源一起改。

**确认**：`grep` 出实际 loader 的 sha256，和 APK 里写的常量逐个字符对。

---

## 8. 这几件事不要再试（都试过了）

- 用 `ptrace` / `seccomp` 当常规实现路径（项目硬约束，且和提速方向相反）
- 给 Chrome 系做"真沙箱"（本机内核没有 user namespace）
- 让 `gcc -static` 的 glibc 程序跑起来（seccomp 必杀）
- 靠 `user.js` 强制项打开 Firefox GPU（启动即崩）
- 在 SurfaceView 上做玻璃折射
- 在 App 侧给单个应用加 `chown`/`chmod` 补丁（应该修 shim 的归属语义）
