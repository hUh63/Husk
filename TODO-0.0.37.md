# Husk 总待办清单 · 0.0.37（rev2 · 2026-11-27）

> 本文件只针对 **Husk 仓库和 Husk 运行时**。另一个仓库（PRoot 宿主 App）不改、不读源码，只作黑盒运行容器；它覆盖 Husk 配置时记「外部阻塞」。

## 0 · 本版口径（先看这一段）

- **0.0.37 = 冻结范围版**：先把 2026-11-27 已做的补丁和门禁收尾，然后打包发布。本版**不改 X11、不换 Wayland、不动渲染后端**。
- Wayland + `org.gnome.Mutter.ScreenCast` / PipeWire 零拷贝呈现，是一条多步工程，**归 0.0.38**；0.0.37 只留量化与归因结论，不启用。
- 不用 PRoot 的解法（`virgl_test_server`）：需要跨仓库改动，且与已经调通的 PanVK/Zink 链互斥。
- 不提交 git：改动留工作区；可切 `codex/...` 分支或 worktree，但不 commit/push/tag。
- 不用编译成功冒充运行成功；不利数字照写；没验证写 NOT VERIFIED。

## 0.1 · 已修完，只剩留证和复跑（2026-11-27）

- [x] **PanVK kbase 2 秒热身补丁**：`.rodata` 偏移 `0x53a570`，`timespec{2,0}→{0,0}`。
  - `vulkan-probe` 4067 ms → **59 ms**
  - `glxinfo -B` 4300 ms → **339 ms**
  - 桌面冷启动 16.11 s → **11.35 s**（10.57 / 11.35 / 11.48，中位 11.35）
  - 补丁后 SHA `f73600da109ea301ad77663cdab5fcf2b1931ecd2e623a9d30b1b72136e25ee5`（上游 `587d77b5…`）
- [x] 安装器内置补丁步骤：核对上游 SHA → 按字节打补丁 → 复核补丁后 SHA；`HUSK_PANVK_KEEP_WARMUP=1` 可关。
- [x] 源码等价补丁 `docs/design/patches/fristonerr-kbase-warmup-skip.patch` + `.meta`。
- [x] `vendor/panvk/fristonerr-1.2.0-mali-g77/PROVENANCE.md` 记录本仓库施加的二进制补丁与风险边界。
- [x] `tools/ci/audit-panvk-bundle.sh` 独立复算补丁后 SHA + 校验安装器步骤/开关/provenance → PASS。
- [x] `make check` 全绿（EXIT=0，374 个 md、0 断链，PanVK 审计 PASS，loader 复现 PASS，version ok 0.0.37）。
- [x] **补写 `docs/design/evidence/357-panvk-kbase-2s-warmup-20261127.md`**（PROVENANCE 与 `.meta` 已引用它，原来断链，已补：152 行，含 A/B 4075→68 ms、4306→271 ms、冷启 11.13 s）。
- [x] 补丁驱动上重跑 19 项 readback 门禁并留证：**PASS=19 FAIL=0**，`READBACK_AUDIT PASS=6 FAIL=0`，renderer 仍 `zink Vulkan 1.3(Mali-G77 MC9 (MESA_PANVK))`（evidence 358）。
- [ ] 整屏抓帧 md5 逐字节相同（`4ff819c0…`）写进 evidence 357 —— **本轮未复现**，357 里已按“早前轮次实测”标注，复现后才能改成已验证。

---

## 0.2 · 本轮（2026-11-27 夜）真机门禁实测

| 门禁 | 结果 |
|---|---|
| `make check` / `make test` | EXIT=0 / EXIT=0（374 md、0 断链） |
| `20-tree-integrity.sh` | PASS=14 FAIL=0 |
| `14-gate-a-acceptance.sh` | **PASS=38 FAIL=0 SKIP=0** |
| `15-gpu-global-audit.sh` | PASS=3 FAIL=0 SKIP=0 |
| `18-gpu-loader-defaults.sh` | PASS=9 FAIL=0 SKIP=0 |
| `19-readback-suite.sh` | PASS=19 FAIL=0 / READBACK_AUDIT 6/0 |
| `24-icd-canonical.sh`（新增） | PASS=15 FAIL=0 |
| `21-gpu-soak-audit.sh` 4×300 s | PASS=19 FAIL=0（四路 582 fps、errors=0） |
| `run-camera-fixture.sh` | PASS（raw + GStreamer） |
| `17-gate-a-hw.sh` | PASS=4 FAIL=11 → **外部阻塞**：未授权 + 宿主未建 `/run/husk/*.sock` |
| `make audio-audit` | PASS=1 FAIL=3 → 同上 |
| `--upgrade` 安装 | INSTALL_RC=0，运行身份 version 0.0.37 / loader `67f543b9…` / PanVK `f73600da…` |
| `--fresh` 空目录安装 | RC=0（stock `ubuntu-base-24.04.3` 28 MB）；TREE_INTEGRITY 10/4、Gate A 31/2/2，失败项全是基础包缺 `locales`/`gdk-pixbuf`/`shared-mime-info` |
| `make test-device` / `01-functional-matrix` / `16-umount-legacy` | UNIT_TESTS PASS / 31-0 / 12-0 |
| Overview 黑色三角（10 次开关 + 像素统计） | **未复现**（近黑像素 0.0000，缩略图亮度 61.5 vs 桌面 58.4，evidence 359） |
| 桌面点击（`adb input tap`） | **外部阻塞**：事件不进宿主窗口；guest 内 `xdotool` 正常 |
| `make dist` | 最终产物 `husk-arm64.tar.gz` = `e6d4e2c3d3a767b39f332be9d0801f55a713ed1f1c340bed9c78b53f14e04a5b` |

本轮顺手修掉的三个缺陷：**H43**（过期 ICD/驱动副本，安装器清理 + `24-icd-canonical.sh` 门禁）、
**H44**（`--upgrade` 安装器把自己的进程当残留会话 kill 掉，输出停住但退出码 0）、
**H45**（空目录 `--fresh` 装必死在 pass 2：库搜索路径在解包前按“目录是否存在”二选一，空目录下塌成
`$DEST/usr/lib`，Ubuntu 的 libc 在 `usr/lib/aarch64-linux-gnu/`）。
**H41 已结案**：根因就是 PanVK 的 2 秒热身，见 evidence 357。

还没做的：卸载重装、`make release-audit`（要 tag/网络）、A-hw 与音频（外部阻塞）、
桌面点击注入（宿主侧，H48）、满屏 32 fps 的修复（归 0.0.38）。
Overview 三角：当前组合下 10 次未复现，但没有做 10 组单变量对照，所以只能记"未复现"，不算修复。

## P0 · 先纠正测试对象

- [ ] 冻结旧环境结论：Overview 三角、旧 ICD、启动 1 秒/4–5 秒，只算旧环境现场，不算最新 Husk 验收。
- [ ] 确认工作区：`/Users/l/Documents/Codex/2026-08-10/husk`，分支 `main`。
- [ ] 给 Husk 单独建 `codex/...` 分支或 worktree，不再把未提交改动堆在 `main`。
- [ ] 保住未提交的 PanVK/0.0.37 改动，不能丢：
  - `runtime/crates/gpu-env/src/lib.rs`
  - `tools/guest/install-husk.sh`
  - `tools/ci/audit-panvk-bundle.sh`
  - `tools/device-tests/15-gpu-global-audit.sh`
  - `vendor/panvk/fristonerr-1.2.0-mali-g77/*`
  - `docs/design/defect-ledger.md`
  - evidence 348/349
- [ ] 生成新的 Husk runtime 资产，不用旧 App 里的旧 runtime。
- [ ] 每次部署产出运行身份：git commit / VERSION / `libld.so` SHA256 / rootfs 内 `gpu-env` SHA256 / PanVK driver SHA256 / ICD SHA256。
- [ ] 设备上必须能证明“跑的是这份 Husk”，否则结果无效。
- [ ] 清掉设备上测试留下的错误变量 `COGL_DEBUG=disable-software-clipn`（拼错值，恢复正确配置或删除）。
- [ ] 明确测试宿主只是运行容器，不改它源码；它覆盖 Husk 配置时记“外部阻塞”。

---

## P1 · 构建、打包、安装

- [ ] `make loader`
- [ ] `NDK=/Users/l/Library/Android/sdk/ndk/28.2.13676358/toolchains/llvm/prebuilt/darwin-x86_64/bin GUEST_SYSROOT=/tmp/nr-toolchain/root make check`
- [ ] `cargo test -p gpu-env`
- [ ] `sh tools/ci/audit-panvk-bundle.sh`
- [ ] `make test`
- [ ] 安装器不能吞掉 tar 解包失败。
- [ ] 安装器自动处理绝对符号链接。
- [ ] 安装器装齐：`husk-usermgr`、`husk-su`、`husk-ldconfig`、`wallpaper-scale`、`husk-wallpaper-fit.sh`、`husk-ding-fallback.sh`、音频/相机/视频/传感器工具。
- [ ] `make dist` 只出 Husk runtime 资产，不夹带测试宿主组件。
- [ ] 发布包内不能有：`._*` AppleDouble、开发机私有路径、旧实验脚本、与 runtime 无关的二进制。
- [ ] 逐项断言发布包内容，缺一项就失败。
- [ ] 设备文件 SHA256 与发布包一致。
- [ ] 干净目录装一遍。
- [ ] 卸载/重装一遍，无旧文件残留。
- [ ] 升级装一遍，旧 ICD/旧驱动/旧工具不覆盖新版。

---

## P1 · GPU 与 PanVK

### ICD 和驱动

- [ ] canonical ICD：`/usr/share/vulkan/icd.d/husk_panvk_guest.json`
- [ ] 驱动：`/usr/lib/aarch64-linux-gnu/libvulkan_panfrost_husk.so`
- [ ] 旧 ICD 全部禁选：`husk_panvk_frist370_execva.json`、`husk_panvk_x11.json`、`husk_panvk_g77.json`、`husk_panvk.json`
- [ ] 负向测试：故意放旧 ICD，仍必须选新 ICD。
- [ ] `/proc/<gnome-shell>/maps` 实际加载 `libvulkan_panfrost_husk.so`。
- [ ] `/proc/<gnome-shell>/fd` 有 `/dev/mali0`。
- [ ] 进程环境：`GALLIUM_DRIVER=zink`、`MESA_LOADER_DRIVER_OVERRIDE=zink`、`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/husk_panvk_guest.json`、`PANVK_DXVK_COMPAT=0`
- [ ] 不存在静默回退 llvmpipe。
- [ ] `HUSK_GPU=llvmpipe` 仍可显式回退。
- [ ] `NR_GPU_DEFAULT_OFF=0` 不被误判成关闭。
- [ ] `PANVK_DXVK_COMPAT=1` 写成“可能崩溃的已知边界”，不当修复。

### GPU 全局继承（13 项）

- [ ] 登录 shell
- [ ] 非登录进程
- [ ] `env -i` 进程
- [ ] 嵌套 `execve`
- [ ] GNOME Shell
- [ ] GTK4 应用
- [ ] Chrome/Electron
- [ ] 多进程并发互不覆盖
- [ ] 3 进程同时读回
- [ ] 4 路并发 × 300 s
- [ ] fd 数量稳定
- [ ] RSS 不持续增长
- [ ] GL 错误 0

### Overview 缩放黑色三角

- [ ] 不复用旧壁纸预缩放方案冒充修复（它只修壁纸，不修缩略图）。
- [ ] 固定 6 步复现：进桌面 → 点左下角应用盘 → Overview 展开 → 看顶部两个工作区缩略图 → 返回桌面 → 反复缩放 10 次。
- [ ] 每次留 4 张截图：原始桌面 / Overview 展开 / 缩放中 / 返回桌面。
- [ ] 10 组单变量对照：旧 ICD+PanVK、新 ICD+PanVK、llvmpipe、`COGL_DEBUG=disable-software-clip`、`disable-software-transform`、`disable-npot-textures`、清 shader cache、热 shader cache、纯色壁纸、关闭动画。
- [ ] 判定表：新 ICD 消失→ICD/驱动；llvmpipe 也出现→不是 PanVK；纯色壁纸消失→壁纸/纹理；关闭动画消失→damage/首帧同步；全出现→合成/纹理缩放逻辑。
- [ ] 若确认 PanVK/Mesa 缺陷，必须给：触发条件、最小复现、驱动版本、修复位置或明确绕过。
- [ ] 不允许隐藏缩略图冒充修复。

### 零拷贝与读回

- [ ] readback 19 项完整重跑（宽度边界、金丝雀越界、整块读回、截图行距、三进程并发）。
- [ ] 量清 2400×1080 每帧回读耗时。
- [ ] 写清 DRI3 不可用原因（结构性：X server 是 bionic 进程、无 render node、`card0` 无权限、无 dma_heap/udmabuf、Mali 走 kbase 无 PRIME 语义；MIT-SHM 也不可达）。
- [ ] 分开写清两段：“窗口内容 → X server”和“X 合成结果 → 屏幕”是否零拷贝。
- [ ] 文档不许笼统写“零拷贝”。
- [ ] 0.0.37 只记录量化，不修；已量化数字（满屏 2400×1080）：GPU 渲染 1.8 ms/帧、XPutImage 15.1 ms/帧、整帧呈现 31 ms＝32 fps、差额≈GPU→CPU 全屏回读 ~14 ms；分辨率曲线 800×600 115 / 1024×768 78 / 1280×720 68 / 1600×900 49 / 1920×1080 40 / 2400×1080 32 fps。

### Adreno / KGSL

- [ ] 没真机写 UNKNOWN。
- [ ] 有真机后验证：KGSL 节点、Turnip ICD、zink、Vulkan、GLES、桌面、长稳。

---

## P1 · 桌面和会话生命周期

- [ ] 桌面启动收敛成唯一入口，旧实验脚本不参与正式启动。
- [ ] 启动前清掉旧 D-Bus、旧 X socket、旧 gvfs、旧 at-spi、GNOME 安全模式标记。
- [ ] 两种状态说清：**后台保留会话**（重进只 reconnect）/ **强制退出**（杀整组，下次冷启动）。
- [ ] 强退后检查 `gnome-shell`、`dbus-daemon`、X server 无残留。
- [ ] 不允许“强退后旧会话还活着”。
- [ ] 就绪判定不能只看进程活着：WM 认领 + X root 可用 + 首帧非黑 + 可响应输入。
- [ ] 首启不黑屏。
- [ ] 重复启动 20 次不进安全模式。
- [ ] 主题/Dock/壁纸/中文界面不丢。
- [ ] X11 resize 后不裁剪。
- [ ] 旋转后几何不错位。
- [ ] 切分辨率后窗口不留旧几何。
- [ ] 默认语言中文。
- [ ] GTK4 保持 `GSK_RENDERER=cairo`（GPU 缺口彻底解决前）。
- [ ] GNOME Shell 仍走 zink/PanVK，不因 GTK 用 cairo 误判全软件渲染。

---

## P1 · 启动和交互性能

- [ ] 三个指标分开：①点击程序→进程创建 ②进程创建→窗口出现 ③窗口出现→首帧可交互。
- [ ] 同程序冷启动 5 次 / 热启动 5 次。
- [ ] 同文件夹冷启动 5 次 / 热启动 5 次。
- [ ] 强退后立即重进 5 次 / 等 30 s 重进 5 次。
- [ ] 记中位数、p95、最大值、4–5 s 异常次数。
- [ ] 当前不达标：仍有 1 s / 4–5 s 波动（已测冷启动中位 11.35 s，PRoot 对照 9.79 s，慢 1.16×；瓶颈在应用侧“点按钮→stage=outer-root”5.9 s）。
- [ ] 波动来源逐项排除：旧会话残留、D-Bus 冷启动、shader cache、页缓存、首次 GPU 上下文、文件管理器目录枚举、Tracker/GVFS、CPU 调度/温度。
- [ ] 交互单独测：空闲 60 s、连续点击、连续滑动、连续拖动窗口、连续缩放窗口、反复开关 Overview、多应用并发。
- [ ] 记输入事件→响应时间、帧时间、掉帧数。
- [ ] 不用 GPU soak 结果证明桌面交互流畅（0.0.37 只记录，修复归 0.0.38）。

---

## P1 · 输入

- [ ] 默认触摸板模式，不悄悄改成直接触摸。
- [ ] 点击位置与屏幕坐标一致。
- [ ] 拖动第一次就能动。
- [ ] Overview 缩放后坐标正确。
- [ ] 旋转后坐标正确。
- [ ] 全屏/分屏坐标正确。
- [ ] 双客户端不串扰。
- [ ] 键盘输入正常。
- [ ] fcitx5 中文输入正常，候选框位置正确。
- [ ] 触摸/鼠标/触摸板三种模式分别测。

---

## P1 · 硬件接口

### 相机（11 项）
- [ ] V4L2 节点映射
- [ ] Camera2 → V4L2 中转
- [ ] 前后摄像头切换
- [ ] `read`/`readv`/`mmap` 三种读取
- [ ] 裁剪语义
- [ ] 时间戳单调
- [ ] GStreamer `v4l2src`
- [ ] 相机 fixture
- [ ] 权限拒绝时错误明确
- [ ] 权限恢复后能重开
- [ ] 不能只在 ADB 手动授权下通过

### 音频（7 项）
- [ ] PulseAudio module
- [ ] 音频中转
- [ ] 输出
- [ ] 麦克风输入
- [ ] 并发客户端
- [ ] 断开重连
- [ ] `/dev/snd` 不可用的限制写清楚

### 视频（7 项）
- [ ] VA-API 驱动
- [ ] MediaCodec 桥
- [ ] 1080p30
- [ ] 十分钟长稳
- [ ] 音视频同步
- [ ] 解码帧交给桌面
- [ ] 播放器兼容性

### 传感器和定位（9 项）
- [ ] IIO sysfs
- [ ] `iio-sensor-proxy` D-Bus
- [ ] 加速度 / 陀螺仪 / 磁力计 / 环境光 / 距离
- [ ] GPS last-known
- [ ] gpsd
- [ ] 权限不足时明确不可用

### 其他
- [ ] USB 分类：直连/中转/权限限制
- [ ] 蓝牙分类
- [ ] NFC 分类
- [ ] 指纹分类
- [ ] 不把“不需要”写成“未实现”

---

## P2 · 运行时核心

- [ ] Path Shim 按模块拆分（不能继续 14k 行单文件堆）。
- [ ] 符号链接 40 层语义回归 + 竞态。
- [ ] `dirfd` 越界 + fd 生命周期。
- [ ] `dup2/dup3` 后设备身份。
- [ ] errno 保持。
- [ ] 只读挂载补 `chmod/chown/utimensat`。
- [ ] 用户/组数据库四文件事务化。
- [ ] `sync_all` 与权限设置失败不能吞。
- [ ] DRM 假 fd 识别不能只匹配 `mali` 字符串。
- [ ] 静态 ELF 边界写清。
- [ ] raw syscall 边界写清。
- [ ] 安全文档不把 Husk 说成恶意代码沙箱。
- [ ] libc 升级后自动重打补丁 + 版本校验。
- [ ] 补丁失败阻止会话启动。
- [ ] 16K/64K 页真机 + 4K 回归。

---

## P2 · CI 和测试门禁

- [ ] CI 检查整个 workspace（不是手写几个 `-p`）。
- [ ] CI 跑所有可运行单测。
- [ ] CI 编译 Android Rust。
- [ ] CI 构建 APK 或 Husk 相关产物。
- [ ] CI 检查 runtime 资产边界 / shell 语法 / 文档链接 / 版本一致 / 发布包 SHA / PanVK 驱动与 ICD。
- [ ] 每个 bug 修复配负向测试。
- [ ] `make check`、`make test`、CI 三者覆盖一致。
- [ ] coverage-sweep 缺 `strace` 标 SKIP，不算 PASS。
- [ ] 单机通过不代替跨设备结论。

---

## P2 · 文档

- [ ] 全中文优先。
- [ ] README 只介绍 Husk 这个 Linux 运行环境。
- [ ] 不绑 Ubuntu / 不绑某台手机 / 不绑 GNOME。
- [ ] 硬件接口写成：直连 / 中转 / 不需要 / 权限或厂商限制。
- [ ] 环境要求写在主页前面，不只写在下载页。
- [ ] 写清装完发行版后必须改什么。
- [ ] 版本徽章、Rust 比例、平台支持同步。
- [ ] 修正 evidence 349 的错误口径。
- [ ] 修正“Husk 没有 X server”的过期表述（现状：显示载体不在 Husk 资产内，由宿主提供）。
- [ ] 区分：已实现 / 已验证 / 仅静态检查 / 环境跳过 / 未验证。
- [ ] 不利数字照写。
- [ ] 不能靠改 README 宣布修复。

---

## P2 · Rust 化和清理

- [ ] 审计剩余 Python/C/Java 文件，能 Rust 化的全部 Rust 化。
- [ ] 保留：必要汇编、最小 bootstrap shell。
- [ ] 删除：旧实验脚本、重复探针、旧备份 loader、临时日志、过期 ICD/驱动副本、私有路径。
- [ ] 删除前确认不被安装器和门禁引用。
- [ ] 清理后重跑全部门禁。

---

## 发布 0.0.37 前必须全部满足

- [ ] 最新 Husk runtime 已部署到测试环境。
- [ ] 能从设备证明运行的是该版本。
- [ ] 新 ICD 已实际生效。
- [ ] Overview 三角已修复或明确阻塞。
- [ ] 启动波动已定量并修复或明确原因。
- [ ] 交互卡顿已定量（修复归 0.0.38，可接受）。
- [ ] 门禁 A 全过。
- [ ] A-hw 全过（缺真机授权写 UNKNOWN/外部阻塞）。
- [ ] GPU 全局继承全过。
- [ ] GPU soak 全过。
- [ ] readback 全过。
- [ ] 音频全过（宿主未建 `/run/husk/audio-out.sock` 记外部阻塞）。
- [ ] 相机全过或明确外部阻塞。
- [ ] 桌面/输入全过。
- [ ] 干净树安装全过。
- [ ] `VERSION`、`CHANGELOG`、README、STATUS、LIMITATIONS、COMPATIBILITY、RESULTS 一致。
- [ ] annotated tag 正确。
- [ ] Release 标题正确。
- [ ] 资产名正确。
- [ ] `SHA256SUMS` 正确。
- [ ] release audit 通过。
- [ ] 只发 Husk runtime，不夹带测试宿主。

---

## 明确不做（0.0.37）

- [ ] 不改另一个仓库的源码。
- [ ] 不把另一个仓库的改动算进 Husk 验收。
- [ ] 不用 PRoot 的解法（`virgl_test_server`）。
- [ ] 0.0.37 不改 X11、不换 Wayland、不换渲染后端（全部归 0.0.38）。
- [ ] 不用单机成功冒充跨设备兼容。
- [ ] 不用编译成功冒充运行成功。
- [ ] 不用隐藏缩略图冒充修复三角。
- [ ] 不把 GOT 路径拦截宣传成安全沙箱。

---

## 本次执行约束（用户追加，合并两次）

1. **不提交 git**：改动留工作区；可切 `codex/...` 分支或 worktree，但不 commit、不 push、不打 tag。
2. 本会话只做 **0.0.37**：补丁与门禁收尾 → 打包 → 发布。
3. 只改本仓库；另一仓库只作黑盒运行容器，不读源码、不改文件；它覆盖 Husk 配置时记“外部阻塞”。用完立刻 `am force-stop`。
4. 事实起点（2026-11-27）：HEAD `c924d62`、`main`、`VERSION=0.0.37`（已改未提交）、未提交 12 改 + 18 未跟踪；设备 `UKHMMB8PYTGECMNV`（RMX3357 / MT6893 / Mali-G77 MC9 / Android 13 / 4.19.191 / 4 KiB 页），已装测试宿主 `com.linuxhub.myth.husk`。
5. 卡顿验收口径：0.0.37 只交量化归因；≥55 fps 的修复目标写进 0.0.38。

---

## 0.0.38 待办草案（本版不开工）

- [ ] 换 WD（新渲染/驱动方案），先在测试宿主里跑通再做默认值。
- [ ] Wayland + `org.gnome.Mutter.ScreenCast` → PipeWire → dma-buf → AHB → SurfaceControl 零拷贝呈现（多步工程：pipewire 服务、ScreenCast 授权、AHB 导入、SYNC_FD）。
- [ ] 目标：满屏 2400×1080 连续拖动 ≥55 fps，且不引入回归（X11 协议保留与否届时再定）。
- [ ] 前提：0.0.37 已发布，PanVK/Zink 链路与 19 项 readback 门禁保持全绿。
