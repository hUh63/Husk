# Husk 总账（Single Ledger）

> 一份账，三源合并：`TODO-0.0.37.md`（218 框）、`docs/design/defect-ledger.md`（118 条）、
> `docs/GOALS.md` v55（A/B/C）。生成于 2026-11-28，2026-12-01 起随仓库提交（此前的「只在工作区」口径已作废）。
>
> 铁律：勾必须有证据编号（evidence 或门禁汇总行）；没证据写 ⬜；没硬件写 ❓；宿主侧写 ⛔。
> 编译通过不算运行通过，静态检查不算真机验证。
>
> **2026-11-30 更新**：天玑 WD 收口（HuskWD `0.1.8`）、H63 关闭、加载器布局推导与 PR #2 并入 §8；
> 统计口径改为按 §7–§22 表格逐行计数。

## 0 · 一页结论

- 本账 **224 行**（2026-12-01 逐行重统计，口径：表格里状态列以标记开头的行）：✅ 129 行有证据 · 🟡 31 行部分 · ⬜ 54 行未做或无证据 · ⛔ 7 行外部阻塞 · ❓ 3 行 UNKNOWN。
- 缺陷历史 118 条：**104 条已修或已验证**（96 FIXED + 5 VERIFIED + 1 CLOSED + H59 权限侧 + H63 WD 呈现链两端收口），11 条 OPEN，2 条 OUT-OF-SCOPE，1 条被纠正。
- 三份旧账对不上：TODO 里 168 个空框、ledger 里 118 条，同一件事两边状态不同；你登记的原文 483 行 / 231 框，仓库里只有 346 行 / 218 框。
- 三个最大的真缺口：
  1. **性能与交互从未按目标测**：冷热各 5 次、p95、交互帧时间、20 次循环全空（§11）。
  2. **GPU 全局继承只断言 3 个面**，13 项里 8 项从未逐条测（§9.2）。
  3. **P2 运行时核心 14 项一行没动**：Path Shim 拆模块、dirfd、dup2/dup3、只读挂载补 chmod/chown、静态 ELF 边界……（§14）
- 三个不是 Husk 欠账的：宿主无 X server（H36）、宿主无硬件桥（H59）、Android 触摸不进宿主窗口（H48）。

---

## 1 · 对账：三份旧账并成一张

| 来源 | 规模 | 处理 |
|---|---|---|
| `TODO-0.0.37.md` | 346 行 / 218 框（50 勾、168 空） | 逐条并入第 7–21 节；勾选只跟证据走 |
| `docs/design/defect-ledger.md` | 118 条：96 FIXED / 5 VERIFIED / 1 CLOSED / 11 OPEN / 2 OUT-OF-SCOPE / 1 CORRECTED / 1 DEFERRED / H59 混合 | 结论并入对应条目；全量索引留在第 22 节 |
| `docs/GOALS.md` v55 | A 6 / B 4 / C 4 | 第 4–6 节 |
| 用户登记的原文 | 483 行 / 231 框 | **仓库里没有这份原文**；现存 `TODO-0.0.37.md` 是 rev2 精简版，少 137 行 / 13 框 |

两条口径，先看清楚：

- 「⬜」不等于「没干过」，含义是**没有可引用的验收证据**。干过但没留证的，一律退回 ⬜。
- 同一件事在旧账里可能既是 FIXED 又是空格（例：GPU 全局继承 13 项）。本表只留一行。

## 2 · 图例

| 标记 | 含义 | 证据要求 |
|---|---|---|
| ✅ | 有直接实测证据 | 必须带 evidence 编号或门禁汇总行 |
| 🟡 | 部分完成：机制修了但缺验收项，或只有静态结论 | 必须写清缺哪一项 |
| ⬜ | 未做 / 无证据 | 不得写成"已完成" |
| ⛔ | 外部阻塞：宿主侧或不在本仓库 | 只记阻塞，不算 Husk 欠账 |
| ❓ | UNKNOWN：无对应真机或从未实跑 | 16K/64K 页、Adreno、GitHub Actions |
| 📌 | 约束条款，永不勾 | 「明确不做」 |

## 3 · 版本与交付

| 项 | 状态 | 证据 |
|---|---|---|
| 0.0.37 发布（tag + Release + 两个 tar） | ✅ | tag `v0.0.37` → `66bbf1e`；`husk-arm64.tar.gz` `58dfccc3…`；源码包 `dbf5ab20…` |
| 0.0.38 开版：包名统一 `com.linuxhub.myth.husk` + README 重写 | ✅ | `bafaa73`；evidence 368 |
| 0.0.38 tag / Release | ✅ | 同一 tag 补发：先发加载器修补版 `husk-loader-0.0.38-aarch64.tar.gz`（`accept`→`accept4`，修 Xwayland）；随后补发完整运行时包与桌面 rootfs 主体。`release naming audit` PASS |
| 0.0.38 长稳 | ✅ | 2026-11-29 真机：会话连续跑 30 分钟以上无崩、无闪屏、输入正常。这是观察口径，没跑 600 s 脚本化采样 |
| 0.0.38 真机门禁（包名切换后） | ✅ | 2026-11-29 真机验收：WD 桌面完整上屏、鼠标全套、键盘、直接触摸、剪贴板双向、双指三指手势、长稳 60 fps（HuskWD `0.1.7-qcom`） |
| 0.0.39 开版 | 🟡 待发布 | 目标：天玑 WD 跑通 + 两芯片共同欠账补完，一次发完整包。待办见 §20 |
| HuskWD 0.1.8（一份发布页、两个资产） | ✅ | tag `v0.1.8`；`-qcom` 与 `-mtk` 同链不同驱动。天玑首帧/输入/XWD/剪贴板/长稳见 HuskWD evidence 378–380 |
| 真机在线 | ✅ | 2026-11-30 `adb devices` → `UKHMMB8PYTGECMNV` 天玑 RMX3357（高通 `3B6585005LE00000` 上轮验收后已拔线） |

最近一次真机门禁（0.0.37 包，evidence 367 §5）：
`RUNTIME_IDENTITY 12/0`、`ICD_CANONICAL 15/0`、`READBACK_AUDIT 19/0`、`GPU_GLOBAL_AUDIT 3/0`、`A-hw 15/0`。

## 4 · 目标 A：前置六项（GOALS v55）

| # | 项 | 判定 |
|---|---|---|
| A1 | polkit「调用者可信」 | 🟡 三层修完两层（evidence 150 §4 明写"还差一层"）；电源菜单未验 |
| A2 | at-spi 无障碍总线 | ⬜ 无证据；`14-gate-a-acceptance.sh` 里没有这一项 |
| A3 | gvfs / 会话总线 | ✅ evidence 152 §1：会话总线补 `<allow user="*"/>`，`gio mount -l` 无 proxy 报错 |
| A4 | xrandr scaling 告警 | 🟡 机制已修（`SERVER_RANDR_MINOR_VERSION` 6→2，告警计数 0，evidence 152 §2）；11-28 现场仍报"缩放后右下角异常"，需复测 |
| A5 | 触控默认模式 | ✅ evidence 152 §3：默认模式 1→2，点左上角能开概览；模式 3 同样 |
| A6 | `nr-sigsys.log` 噪声 | ✅ evidence 152 §4：跨进程去重，单会话 246 行（原 5001 行 / 142 KB） |
| — | 统一判据 `14-gate-a-acceptance.sh` | 🟡 36/0 是 11-24 旧树结果；0.0.38 未重跑 |

## 5 · 目标 B：八维度对比

| # | 项 | 判定 |
|---|---|---|
| B1 | 三运行器同机、同树、轮转 | ✅ `docs/BENCHMARKS.md` 口径段 + `tools/bench/run-interleaved.sh` |
| B2 | 八维度都有数字 | 🟡 1 启动 / 2 syscall / 3 文件 I/O / 4 包管理有数；5 桌面、6 交互、7 资源、8 兼容性缺（桌面行写"不可比"） |
| B3 | ≥5 次中位数、冷热分列、脚本可重跑 | 🟡 现有 4 项 5 轮轮转；缺项同上 |
| B4 | 总表 + 为什么 + 代价 | ✅ BENCHMARKS §总表 / §为什么 / §代价 |

## 6 · 目标 C：仓库呈现

| # | 项 | 判定 |
|---|---|---|
| C1 | 必备文件 24 项 | 🟡 23 项在位；`ARCHITECTURE.md` 在 `docs/` 不在根（链接正常）；`SHA256SUMS` 只在 release 生成 |
| C2 | README 17 段固定结构 | 🟡 已重排，但**没有独立「Why Husk」章**（已并入概览）；是否恢复，你定 |
| C3 | 真徽章 | 🟡 CI / release / license / platform 在位；MSRV、PRs welcome 待核 |
| C4 | 不装 App 也能用 | 🟡 `docs/RUNNING.md` 在；"独立安装走通"仍是 ROADMAP 第 2 项未完成 |

## 7 · P0 纠正测试对象

| 项 | 状态 | 证据 |
|---|---|---|
| 冻结旧环境结论（三角 / 旧 ICD / 1 s、4–5 s） | ✅ | evidence 358 / 366 |
| 确认工作区与分支 | ✅ | `husk` / `main` |
| 建 `codex/` 分支或 worktree 再改 | ⬜ | 仍在 `main` 工作区 |
| 保住未提交的 PanVK 改动 | ✅ | 已随 0.0.37 落库 |
| 生成新 runtime 资产，不用旧 App 里的 | ✅ | 新 `dist` + runtime boundary PASS |
| 每次部署产出运行身份（6 项 SHA） | ✅ | evidence 350；`RUNTIME_IDENTITY 12/0` |
| 设备能自证跑的是这份 Husk | ✅ | 同上 |
| 清掉 `COGL_DEBUG=disable-software-clipn` | ✅ | 设备 `gpu-env` / `profile.d` 已无该变量 |
| 宿主只当黑盒，覆盖配置记外部阻塞 | ✅ | evidence 366 §9；H50 |

## 8 · P1 构建、打包、安装

| 项 | 状态 | 证据 |
|---|---|---|
| `make loader` 可复现 | ✅ | `make check` 内含复现断言；`f2fe07f8…` / 1,263,104 B |
| 加载器布局从输入 ELF 推导（PR #2） | ✅ | husk evidence 381：16 字节指纹定位 `_dl_init`、扫描唯一 `bl` 调用点、`f_base`/`v_base` 按文件长度与末段 vaddr 算；嵌入后清零 `PT_GNU_PROPERTY`；新增 `ld-resolute2604-ld.so` 输入与 `loader-for-distro.sh`；CI 独立 `loader` 作业，两份输入各编两次比字节 |
| 推导版 loader 交付资产零变化 | ✅ | 与 `ced45de` 构建、App 内 `assets/husk/arm64-v8a/libld.so`、手机 `files/linux/husk/libld.so` 字节一致：`0c55ff38…`，1,263,104 B |
| `make check`（NDK 28.2.13676358） | ✅ | EXIT=0；398 个 md / 0 断链；PanVK 审计 PASS |
| `cargo test -p gpu-env` | ✅ | 含在 `make check` |
| `audit-panvk-bundle.sh` | ✅ | PASS（`47d11cd2…` / `5e063247…`） |
| `make test` | ✅ | EXIT=0；四组 aarch64 交叉编译，**不是真机运行** |
| 安装器不吞 tar 失败 | ✅ | pass1 / pass2 分开判 rc |
| 绝对符号链接自动处理 | ✅ | 安装器 2c 相对化 |
| 装齐 usermgr / su / ldconfig / wallpaper-\* / 硬件工具 | ✅ | `20-tree-integrity 23/0` |
| `make dist` 只出 runtime | ✅ | runtime boundary PASS |
| 无 `._*`、无私路径、无旧脚本 | ✅ | `audit-runtime-package` PASS |
| 逐项断言发布包内容 | ✅ | `make dist` 内断言 |
| 设备文件 SHA 与包一致 | ✅ | `23-runtime-identity 11/0` |
| 干净目录装 | ✅ | evidence 358 §8（`RC=0`） |
| 卸载 / 重装无残留 | 🟡 | 删过树，未做逐项对照 |
| 升级装不覆盖新版 | ✅ | `26-upgrade-in-app.sh` PASS |
| 清旧 ICD / 驱动副本 + 负向测试 | ⬜ | H43 |

## 9 · P1 GPU

### 9.1 ICD 与驱动（8）

| 项 | 状态 | 证据 |
|---|---|---|
| canonical ICD `husk_panvk_guest.json` | ✅ | `ICD_CANONICAL 15/0` |
| 驱动 `libvulkan_panfrost_husk.so` | ✅ | 同上 |
| 旧 ICD 全部禁选 + 负向测试 | ✅ | 15/0 含负向 |
| `/proc/<gnome-shell>/maps` 实证 | ✅ | evidence 352 |
| `/proc/<gnome-shell>/fd` 有 `/dev/mali0` | ✅ | evidence 352 |
| `zink` + `VK_ICD_FILENAMES` + `PANVK_DXVK_COMPAT=0` | ✅ | evidence 351 / 352 |
| 无静默 llvmpipe；`HUSK_GPU=llvmpipe` 显式回退 | ✅ | evidence 351（坏 ICD 仍拿到 Mali） |
| `NR_GPU_DEFAULT_OFF=0` 不误判 | ✅ | 同上 |

### 9.2 GPU 全局继承 13 项

- ✅ 3 项：GNOME Shell、loader 默认 GL 客户端、nested GTK → `GPU_GLOBAL_AUDIT PASS=3 FAIL=0`（evidence 352 §94、367 §5）
- ✅ 1 项：4 路 × 300 s → `GPU_SOAK_AUDIT PASS=19 FAIL=0`（evidence 342）
- ✅ 1 项：3 进程同时读回 → 三路各 19/0（evidence 319）
- ⬜ 8 项：登录 shell、非登录进程、`env -i`、嵌套 `execve` 显式读回、fd 稳定、RSS 不涨、GL 错误计数、多进程互不覆盖
  —— **门禁脚本只有 3 个面（`15-gpu-global-audit.sh:61 / 85 / 98`），这 13 项从未被逐条断言。**

### 9.3 Overview / 缩略图三角（6）

| 项 | 状态 | 证据 |
|---|---|---|
| 不用旧壁纸预缩放冒充修复 | ✅ | 约束已守 |
| 6 步复现 + 4 张截图 | ⬜ | 未留 |
| 10 组单变量对照 | ⬜ | 未留 |
| 判定表 | 🟡 | H49 已收敛到"一次 draw 内缺角"，未成表 |
| 驱动缺陷最小复现 + 修复位置 | ✅ | H57 / evidence 365：`vk_meta_draw_volume` 改单三角形 + 精确 scissor，近黑 0.1490→0.0000 |
| 不隐藏缩略图冒充修复 | ✅ | 同上 |

### 9.4 零拷贝与读回（5）

| 项 | 状态 | 证据 |
|---|---|---|
| 2400×1080 每帧回读耗时 | ✅ | GPU 1.8 ms / `XPutImage` 15.1 ms / 整帧 31 ms = 32 fps |
| DRI3 不可用原因写清 | ✅ | 结构性四因已写（bionic X server、无 render node、`card0` 无权限、kbase 无 DRM） |
| 两段零拷贝分开写 | ✅ | 已分"窗口→X server"与"合成→屏幕" |
| 不许笼统写"零拷贝" | ✅ | 已按段表述 |
| 0.0.37 只量化不修 | ✅ | 记录完成；卡顿修复随 0.0.38 的 WD 呈现链交付 |

### 9.5 Adreno / KGSL（3）

| 项 | 状态 | 判定 |
|---|---|---|
| 没真机写 UNKNOWN | ✅ | `STATUS.md:113`、`README.md:220` 已写 UNKNOWN；真机到位后按 evidence 370 回填 |
| 有真机后验 KGSL 节点 / Turnip / zink / Vulkan / GLES / 桌面 / 长稳 | 🟡 **已真机实测**（PASS 6 / FAIL 5 / UNKNOWN 1） | evidence **370**：KGSL app uid O_RDWR 可开 + `gpu_model=Adreno825`（PASS）；`renderD128` 打开 EACCES（节点 0666、父目录 0755，拒绝来自 SELinux app 域，FAIL/Turnip DRM 后端不可用）；Turnip 经 KGSL 出 `zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))`、GL 4.6 / GLES 3.2（PASS）；原生 freedreno `vendor=freedreno`、GL 4.6 / GLES 3.2、glxgears 613–637 FPS（PASS）；桌面可起可交互（PASS）；**窗口内容不上屏**（glxgears 在跑但窗口不可见，FAIL）；**壁纸块状错色**（guest XGetImage 与 SurfaceFlinger 两路同错色，FAIL）；`tmp/husk-desktop.status` 不存在 → 就绪判定无证据（FAIL）；长稳进程级 PASS（8 样本 pid 稳定、fds 43 不变、RSS 无增长）/ 画面级 FAIL（错色随时间扩散）；`FD_KGSL_ENABLE_DMABUF` 在 Turnip 与上游源码均不存在 → 宿主 Adreno 链路依赖的下游 dma-buf 导出能力本机缺失（FAIL）。已排除 UBWC/DING/clipped-redraw/PBO/Cogl 纹理全套/notile 六项单变量；原生 a7xx-kgsl 块状错色与上游 freedreno 两条 open issue 同族 |
| 高通端改走**源码构建 Turnip**（KGSL + x11 WSI）+ H57 共享 vk_meta 补丁 | ✅ **PASS（11/11 自证）** | evidence **371**：`d211037c` / Mesa `27.0.0-devel` / SHA-256 `35577a1a…89ad75f5`；`glxinfo -B` → `zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))`、Version `27.0.0`、`direct rendering: Yes`、GL `4.6`、GLES `3.2`；glxgears 328×366（vblank off）**607 / 997 / 940 FPS**；`/proc/<gnome-shell>/maps` 7 段 `libvulkan_freedreno_husk.so`；**370 的壁纸块状错色不再复现**、GNOME 不再 139。踩到并修掉两个构建缺陷：漏 `-Dfreedreno-kmds=kgsl`（→0 设备→139，H64）、漏 `-Dplatforms=x11`（→`pc=0`，H65）。顺带更正 370 的一条推断：KGSL dma-buf 导出本快照**上游已有**（`kgsl_bo_export_dmabuf` / `KHR_external_memory_fd` / `EXT_external_memory_dma_buf`），无需移植；`FD_KGSL_ENABLE_DMABUF` / `TURNIP_KMD` / `FD_FORCE_KGSL` / `TP_UBWC_FLAG_HINT` 在源码中**零命中**，是无效变量。**仍未解决**：客户窗口内容不上屏（窗口 `Viewable` 但 X 根图无其像素；`DRI3Open` 取不到 DRM 设备——app 进程只持有 `/dev/kgsl-3d0`，guest 的 `/dev/dri/renderD128` 是 shim 假节点且 `adreno_ioctl()` 只实现 `DRM_IOCTL_VERSION`）。长稳 soak 因用户中止设备测试**未跑**（NOT VERIFIED）。已固化：`vendor/turnip/` + `install-husk.sh` + `tools/ci/audit-turnip-bundle.sh` + `tools/device-tests/29-turnip-kgsl.sh` |

## 10 · P1 桌面与会话 lifecycle（14）

| 项 | 状态 | 证据 / 缺口 |
|---|---|---|
| 启动前清旧 D-Bus / X socket / gvfs / at-spi / 安全模式标记 | ⬜ | H42：`gvfsd/` 积压 146 个 socket，启动不清理 |
| 说清「后台保留会话」与「强制退出」两种状态 | 🟡 | `docs/design/lifecycle.md` 有口径；真机未按两态对照测 |
| 强退后 `gnome-shell` / `dbus-daemon` / X server 无残留 | ⬜ | 未测 |
| 不允许"强退后旧会话还活着" | ⬜ | 未测 |
| 就绪判定（WM 认领 + X root + 首帧非黑 + 可输入） | ✅ | G8 / evidence 333：`husk-desktop.status` 原子写 starting/ready/failed |
| 首启不黑屏 | ✅ | evidence 147 |
| 重复启动 20 次不进安全模式 | ⬜ | `19-overview-10cycles` 只跑到 10 次；20 次 NOT RUN |
| 主题 / Dock / 壁纸 / 中文界面不丢 | ⬜ | 未测 |
| X11 resize 后不裁剪 | ⬜ | 未测 |
| 旋转后几何不错位 | ⬜ | 未测 |
| 切分辨率后窗口不留旧几何 | ⬜ | 未测 |
| 默认语言中文 | ⬜ | 无证据 |
| GTK4 保持 `GSK_RENDERER=cairo` | 🟡 | evidence 186 记录 GTK4 曾走 GL 出楔；当前值未复核，移交 0.0.39 |
| GNOME Shell 仍 zink / PanVK | ✅ | evidence 352 / 367 §5 |

## 11 · P1 启动与交互性能（10）

| 项 | 状态 | 缺口 |
|---|---|---|
| 三个指标分开（点程序→进程创建 / →窗口 / →首帧可交互） | ⬜ | 只有整段冷启动，未拆三段 |
| 同程序冷 5 次 / 热 5 次 | ⬜ | 未跑 |
| 同文件夹冷 5 次 / 热 5 次 | ⬜ | 未跑 |
| 强退立即重进 5 次 / 等 30 s 重进 5 次 | ⬜ | 未跑 |
| 中位数 / p95 / 最大值 / 4–5 s 异常次数 | 🟡 | 只有中位 11.35 s（10.57 / 11.35 / 11.48，evidence 353）；p95 与异常计数缺 |
| 冷启动中位 11.35 s vs PRoot 9.79 s（慢 1.16×） | ✅ | evidence 355；瓶颈已定位到"点按钮→stage=outer-root" 5.9 s |
| 波动来源逐项排除 | ⬜ | 七项排除表未做 |
| 交互单独测（空闲 / 连点 / 滑动 / 拖动 / 缩放 / Overview / 并发） | ⬜ | 只有"拖动卡"的现场描述，无帧时间 |
| 记输入事件→响应时间、帧时间、掉帧数 | ⬜ | 未测 |
| 不用 GPU soak 冒充交互流畅 | ✅ | 口径已守（H60/H61 照写 FAIL） |

## 12 · P1 输入（10）

| 项 | 状态 | 证据 / 阻塞 |
|---|---|---|
| 触摸板默认模式、点哪落哪 | ✅ | A5 / evidence 152 §3 |
| Android 触摸 → 宿主窗口 → X | ⛔ | H48：`adb shell input tap` 不进宿主窗口，宿主侧，不在本仓库 |
| guest → X 输入语义（xdotool） | ✅ | evidence 359：`xdotool key super` 能开关 Overview |
| 坐标对齐（缩放 / 旋转后） | ⬜ | 未测 |
| Overview / 旋转 / 分屏下的输入 | ⬜ | 未测 |
| 双客户端不串扰 | ⬜ | 未测 |
| fcitx5 中文输入 + 候选框位置 | ⬜ | 未测 |
| 多指触摸 / 滚轮 / 相对鼠标 | 🟡 | G7 已把事件接到 Xlorie，真机未逐项验 |
| 输入期间帧率与 CPU | ⬜ | 未测 |
| 不把"宿主不管"写成"Husk 已修" | ✅ | 已按外部阻塞记 |

## 13 · P1 硬件接口（36）

### 13.1 相机（11）

| 项 | 状态 | 证据 |
|---|---|---|
| V4L2 节点映射（`/dev/video0/1`） | ✅ | A-hw 15/0；H59 |
| Camera2 → V4L2 中转 | ✅ | 同上，Camera2 真出 3 帧 |
| 前后摄像头切换 | ⬜ | 未测 |
| `read` / `readv` / `mmap` 三种读取 | 🟡 | 只验过一路读取；三路未分别验 |
| 裁剪语义 | ⬜ | 未测 |
| 时间戳单调 | ⬜ | 未测 |
| GStreamer `v4l2src` | ✅ | evidence 343 相机 fixture |
| 相机 fixture | ✅ | 同上，`PASS=4/0` |
| 权限拒绝时错误明确 | ✅ | H33 / P20 |
| 权限恢复后能重开 | ✅ | H33 |
| 不能只在 ADB 手动授权下通过 | ✅ | H59 权限侧（debug manifest + `-g` 授权流程） |
| 桌面预览帧率可用 | 🟡 已改，待看手感 | 2026-11-30 修 H60：预览尺寸钉到 `1280x720` 上限、`AE_TARGET_FPS_RANGE=[30,30]` 写入请求 rc=0、ImageReader 缓冲 3→6、取帧改 `acquireLatestImage` 只发最新帧、NV12 交错 UV 走整块拷贝。真机实测 Camera2→NV12 28.94 fps / 720p，`camera.sock` 全链 30 帧 ts 跨度 1002.6 ms = 28.93 fps（husk evidence 382）。Snapshot 里的观感未验 |

### 13.2 音频（7）

| 项 | 状态 | 证据 |
|---|---|---|
| PulseAudio module / 中转 | ✅ | `AUDIO_AUDIT PASS=4 FAIL=0` |
| 输出 | ✅ | 同上 |
| 麦克风输入 | ✅ | 200704 B PCM，peak=1891 |
| 并发客户端 | ⬜ | 未测 |
| 断开重连 | ⬜ | 未测 |
| `/dev/snd` 不可用的限制写清 | 🟡 | 已写口径，未在 real 设备复核 |
| 宿主 `audio-out.sock` 缺失 | ✅ 2026-12-01 关闭 | H59 这条判错了对象：宿主本来就有 `AAudio`。真因在两侧都没接：producer 的 `meta_anland_audio_new()` 定义了从没被调用，宿主 `wd_bridge.c` 也从来没读 `get_audio_fd()`。现在 guest 图里有 `Anland remote speaker` / `Anland remote microphone`，宿主用 AAudio 流直接收发（HuskWD evidence 385）。旧 `module-pipe-sink` + `audio-relay` 旁路弃用 |

### 13.3 视频（7）

| 项 | 状态 | 证据 |
|---|---|---|
| VA-API 驱动（自有 `husk_drv_video.so`） | ✅ 0.0.39（H62 关闭） | 四份资产随包走：`vendor/va/` → `dist/guest/`（`make dist`）+ App `assets/husk/va/` + `HuskRuntime.installVa()`，附 PROVENANCE 与 SHA256SUMS。**只入库不切路线**：`vainfo` 在设备上仍 SIGSEGV（H61 OPEN），默认仍走软解 |
| MediaCodec 桥 | 🟡 | 自有 SurfaceControl 路径 1080p30 / 600 s 通过；标准 VA 路径停摆（H61） |
| 1080p30 | 🟡 | 自有路径 ✅；VA-API 1080p 12–25 帧后卡（H61） |
| 十分钟长稳 | 🟡 | 自有路径 600 s 通过；VA 路径未达 |
| 音视频同步 | 🟡 已测，移交 0.0.40 | 2026-12-01：音频端到端 ~192 ms → ~107 ms（guest quantum 2052→1024、AAudio 缓冲 ×2→×1），视频 ~17 ms，声音仍晚 ~90 ms。量法 `AAudioStream_getTimestamp` 的 `written - pos` 全程恒 85.3 ms → 无累积漂移；残留是 HAL 地板（`audio_flinger` 全是 MIXER 线程、无 FastMixer）。下一步让 producer 用 `SPA_PARAM_Latency` 上报真实延迟由播放器自己补偿（HuskWD evidence 386） |
| 解码帧交给桌面 | ✅ 2026-12-01 | 乱码与横向条纹定位到 CPU 回读路径：原实现先 `releaseOutputBuffer` 再读指针、且忽略 `info.offset`，等于读一块 codec 正在重写的内存；改为先拷后放并补 offset（evidence 383）。呈现侧另修：在飞帧 1500 ms 无 ack 就丢会话重连（HuskWD W31），天玑真机 1080p60 连播三遍不黑屏、关掉播放器后画面逐张一致（evidence 381） |
| 播放器兼容性 | 🟡 | totem + Firefox 两条；真实站点与长稳未验（Linuxhub evidence 388） |

### 13.4 传感器与定位（9）

| 项 | 状态 | 证据 |
|---|---|---|
| IIO sysfs | ✅ | evidence 344 §5 |
| `iio-sensor-proxy` D-Bus | ✅ | 同上（H33 口径已改） |
| 加速度 / 陀螺仪 / 磁力计 / 环境光 / 距离 | ✅ | 五类三视图可读 |
| GPS last-known | ✅ | `TPV mode=2/3` |
| gpsd | ✅ | `/run/husk/gps.sock` |
| 权限不足时明确不可用 | ✅ | 权限框 + 撤权后明确报错 |
| 持续定位 / 后台定位 / GNSS 原始测量 | ⬜ | `LIMITATIONS.md` §11 明列未测 |

### 13.5 其他（5）

| 项 | 状态 |
|---|---|
| USB 分类（直连 / 中转 / 权限限制） | ⬜ |
| 蓝牙分类 | ⬜ |
| NFC 分类 | ⬜ |
| 指纹分类 | ⬜ |
| 不把"不需要"写成"未实现" | 🟡 口径在，分类表未写 |

## 14 · P2 运行时核心（15）

| 项 | 状态 | 说明 |
|---|---|---|
| Path Shim 按模块拆分（14k 行单文件） | ⬜ | NOT RUN |
| 符号链接 40 层语义 + 竞态 | ⬜ | 现有 0 escapes 是浅层 |
| `dirfd` 越界 + fd 生命周期 | ⬜ | 未测 |
| `dup2/dup3` 后设备身份 | ⬜ | 未测 |
| errno 保持 | ✅ | S12 / evidence 325 |
| 只读挂载补 `chmod/chown/utimensat` | ⬜ | 未做 |
| 用户/组库四文件事务化 | 🟡 | `husk-usermgr` 在位，事务性未验证 |
| `sync_all` 与权限设置失败不吞 | ⬜ | 未做 |
| DRM 假 fd 识别不只匹配 `mali` | ⬜ | 仍是字符串匹配 |
| 静态 ELF 边界写清 | ⬜ | 未写 |
| raw syscall 边界写清 | ⬜ | 未写 |
| 安全文档不说成恶意代码沙箱 | 🟡 | `SECURITY.md` 口径在，未逐句核 |
| libc 升级自动重打补丁 + 版本校验 | ✅ | 安装器 pass2 + 哈希校验（evidence 358） |
| 补丁失败阻止会话启动 | ✅ | 同上 |
| **16 KiB / 64 KiB 页真机 + 4K 回归** | ❓ | 静态：2987 个 ELF 4K/16K/64K 全绿（`page-size.md:61`）；**真机没有 16K/64K 内核设备**，UNKNOWN（`page-size.md:108`） |

## 15 · P2 CI 与测试门禁（9）

| 项 | 状态 | 证据 |
|---|---|---|
| CI 检查整个 workspace | ✅ | `ci.yml` `check` job，`--workspace` |
| CI 跑全部可运行单测 | ✅ | `test` job |
| CI 编译 Android Rust | ✅ | `android` job |
| CI 不再构建 APK（已转反向断言） | ✅ | `app/` Gradle 壳与 `apk` job 均已删；`tools/ci/audit-runtime-package.sh:58` 对 `app/app/build.gradle.kts` 反向断言，再出现即 FAIL。装机包由主应用打包，本仓库不产 APK |
| CI 查资产边界 / shell 语法 / 断链 / 版本 / 包 SHA / PanVK | 🟡 | `scripts` job + `docs` job 已定义（`ci.yml:205 / 235`）；同上未实跑 |
| 每个修复配负向测试 | ✅ | 18 反向控制 / 25 负向 / H57 `blit-green` |
| `make check`、`make test`、CI 覆盖一致 | ✅ | EXIT=0 |
| coverage-sweep 缺工具标 SKIP 不算 PASS | ✅ | 脚本已标 SKIP |
| 单机不代替跨设备 | ✅ | 文档口径已写 |

## 16 · P2 文档（12）

| 项 | 状态 |
|---|---|
| 全中文优先 | ✅ |
| README 只介绍 Husk 这个 Linux 运行环境 | ✅ 0.0.38 已重写 |
| 不绑 Ubuntu / 不绑某台手机 / 不绑 GNOME | 🟡 README 仍以 Ubuntu 24.04 + GNOME 46 举例 |
| 硬件接口写成直连 / 中转 / 不需要 / 权限限制 | ✅ README 硬件表 |
| 环境要求写在主页前面 | ✅「跑起来的前提」在目录后 |
| 写清装完发行版必须改什么 | ⬜ 未写 |
| 版本徽章、Rust 比例、平台支持同步 | 🟡 徽章在；Rust 行数与平台说明未同步 |
| 修正 evidence 349 错误口径 | ✅ 已重写 |
| 修正"Husk 没有 X server"过期表述 | ✅ `STATUS.md` §1 改为"显示载体由宿主提供" |
| 区分已实现 / 已验证 / 仅静态 / 环境跳过 / 未验证 | ✅ RESULTS / STATUS 四档 |
| 不利数字照写 | ✅ evidence 366 §8 |
| 不能靠改 README 宣布修复 | ✅ 口径已守 |

## 17 · P2 Rust 化与清理（5）

| 项 | 状态 |
|---|---|
| 审计剩余 Python / C / Java，能 Rust 化的全 Rust 化 | ⬜ NOT RUN |
| 保留必要汇编 + 最小 bootstrap shell | ⬜ |
| 删除旧实验脚本 / 重复探针 / 旧备份 loader / 过期 ICD 驱动副本 | ⬜ NOT RUN（与 H43 同批） |
| 删除前确认不被安装器与门禁引用 | ⬜ |
| 清理后重跑全部门禁 | ⬜ |

## 18 · 发布门禁（0.0.37 已发，按条对账）（22）

| 项 | 状态 | 证据 |
|---|---|---|
| 最新 runtime 已部署 | ✅ | evidence 367 §5 |
| 设备能证明跑的是该版本 | ✅ | `RUNTIME_IDENTITY 12/0` |
| 新 ICD 实际生效 | ✅ | `ICD_CANONICAL 15/0` |
| 三角已修或明确阻塞 | ✅ | H57 驱动源码修复 |
| 启动波动已定量并修复或说明原因 | 🟡 | 中位 11.35 s；4–5 s 异常来源未全归因 |
| 交互卡顿已定量 | 🟡 | 整帧 31 ms = 32 fps；**交互帧时间未测** |
| 门禁 A 全过 | ✅ | 0.0.39 树 38/0：2026-12-01 直接跑 `14-gate-a-acceptance.sh` PASS=38 FAIL=0 SKIP=0（36/0 那条是旧树） |
| A-hw 全过 | ✅ | 15/0（权限侧 debug 变体） |
| GPU 全局继承全过 | 🟡 | 3/0；13 项未逐条断言 |
| GPU soak 全过 | ✅ | 19/0（4 路 × 300 s） |
| readback 全过 | ✅ | 19/0 |
| 音频全过 | ✅ | 4/0；「宿主 `audio-out.sock` 缺」那条已关闭——宿主 AAudio 双向直收直发（HuskWD evidence 385，见 §13.2 / §20） |
| 相机全过或明确外部阻塞 | 🟡 | 数据链 15/0；H60 已改到 28.94 fps（evidence 382），高通端未复测，所以仍 🟡 |
| 桌面 / 输入全过 | ✅ | 2026-11-29 WD 真机：桌面完整、鼠标全套、键盘、直接触摸、双指三指手势、剪贴板双向均验收；20 次循环未单独跑 |
| 干净树安装全过 | ✅ | evidence 358 |
| VERSION / CHANGELOG / README / STATUS / LIMITATIONS / COMPATIBILITY / RESULTS 一致 | ✅ | evidence 367 §5 |
| annotated tag | ✅ | `v0.0.37` → `66bbf1e` |
| Release 标题 | ✅ | 已发 |
| 资产名 | ✅ | `husk-arm64.tar.gz` |
| `SHA256SUMS` | ✅ | `58dfccc3…` |
| release audit | ✅ | 2026-11-29 重跑 PASS：`release naming audit: PASS (tags=38 releases=38 latest=Husk 0.0.38)`。门禁已接受「加载器包」这种只发一个包的形状；`husk-*-source.tar.gz` 不再判非规范 |
| 只发 runtime，不夹带测试宿主 | ✅ | boundary PASS |

## 19 · 明确不做（8，📌 永不勾）

📌 不改另一个仓库的源码 / 不把它的改动算进 Husk 验收 / 不用 PRoot 解法（`virgl_test_server`） /
0.0.37 不改 X11、不换 Wayland、不换渲染后端 / 不用单机冒充跨设备 / 不用编译冒充运行 /
不用隐藏缩略图冒充修复 / 不把 GOT 路径拦截说成安全沙箱。

## 20 · 0.0.39 待办（0.0.38 移交 + 新增）

0.0.38 已发布，标给它的项全部收口。下面这些是原本算在 0.0.38 但没做的，加上 0.0.39 新增的，
统一归 0.0.39，一次发完整包。

相机、VA-API、音频音视频这几项是**高通与天玑共同欠账**，不是高通专属。

| 项 | 状态 | 归属 |
|---|---|---|
| 相机桌面预览帧率（逐帧刷新） | 🟡 已改，待看手感 | H60 已在 2026-11-30 处理：720p 上限 + AE 30fps 钉死 + 6 缓冲 + 只取最新帧 + UV 整块拷贝，实测 28.93 fps。Snapshot 观感与高通端复测未做 |
| 标准 VA-API 1080p / High profile 停摆 | 🟡 呈现侧已收口，解码侧未走 | H61。2026-11-30：1080p60 High profile 播三遍不黑屏、无残留（HuskWD W31 + evidence 381），但那条链是 libav 软解，VA-API 解码路径本轮没跑 |
| VA 资产进 dist 与 App assets | ✅ 0.0.39（2026-12-01，H62 关闭） | 四份随包走：`vendor/va/` 里存 `husk_drv_video.so`、`libva_node_shim.so`、`libgstvaapi.so`、`vainfo`，附 PROVENANCE 与 SHA256SUMS；`make dist` 拷进 `dist/guest/`，`install-husk.sh` 按 SHA 校验落盘；App 侧 `assets/husk/va/` + `HuskRuntime.installVa()` 幂等安装（删掉两枚文件后重启实测 `ensureInstalled va installed=2`，哈希与 mode 都回填）。**只入库不切路线**：`vainfo` 在设备上仍 SIGSEGV（H61 OPEN），默认仍是软解 |
| 桌面音频双向通道 | ✅ 0.0.39（2026-12-01 真机） | 两芯片共同。根因不是缺 socket：①producer 侧 `meta_anland_audio_new()` 定义了从没被调用，PipeWire 图里没有 `anland-speaker`；②宿主 `wd_bridge.c` 从没读 `get_audio_fd()`。现在 guest 图里有 `Anland remote speaker`（默认 sink）与 `Anland remote microphone`，宿主用 AAudio 输出/输入流直接收发，`pw-top` R 2052 帧 quantum、ERR 0，吞吐 ≈190 KB/s 与 48k/2ch/S16 相符，麦克风回环 peak 413 / rms 48。静音 2 s 停流不占焦点。旧 PRoot 时期的 `module-pipe-sink` + `audio-relay` 旁路本轮弃用。证据：HuskWD evidence 385 |
| 音视频同步 | 🟡 移交 0.0.40（2026-12-01 已测，残留 90 ms） | 音频端到端 ~192 ms → **~107 ms**（guest quantum 2052→1024 帧、AAudio 缓冲 burst×2→burst×1、试 EXCLUSIVE），视频 ~17 ms，声音仍晚约 90 ms。量法：`AAudioStream_getTimestamp` 的 `written - pos`，全程恒为 85.3 ms → 无累积漂移。残留是 HAL 地板（`dumpsys media.audio_flinger` 全是 MIXER 线程、无 FastMixer），宿主压不动；quantum 512 试过能到 74.7 ms 但每 7 s 一次 ERR。下一步不是 delay 视频，而是让 producer 用 `SPA_PARAM_Latency` 上报真实延迟、由播放器自己补偿。证据：HuskWD evidence 386。0.0.39 不再追这条 |
| 门禁 A 在 0.0.39 树上重跑 | ✅ 0.0.39（2026-12-01 真机 38/38） | `DEV=UKHMMB8PYTGECMNV ROOTFS=files/linux/distributions/ubuntu-24.04/rootfs` 直接跑 `14-gate-a-acceptance.sh`：PASS=38 FAIL=0 SKIP=0。第一次跑出 1 个 FAIL，是 `/data/user` 存在——那是我用 q.sh 手跑 `soffice`/gtk 时 HOME 还是 Android 的 app 目录，把 profile 写进了树里；删掉即 38/38。真实入口（`husk-session.sh`/`husk-desktop.sh`）都显式 `HOME=/root|/home/husk` |
| 重复启动 20 次不进安全模式 | ✅ 0.0.39（2026-12-01 真机 20/20） | 每轮 `am force-stop` → 起 App → 等首页就绪 → 点「进入桌面」：gnome-shell 11–13 s 起来，force-stop 后残留进程 0，`tmp/runtime-husk` 里没有任何 safe 标记。量法：`pgrep -f gnome-shell`。原注解写「comm 全是 `libld.so`、`pgrep -x` 恒 0」是错判，2026-12-01 复核为 comm=`gnome-shell`、`pgrep -x` 可用（evidence 391 §1） |
| 长稳脚本化采样 600 s 以上并留量化数字 | 🟡 实跑已过，脚本化移交 0.0.40 | 观察口径连续过关：0.0.38 30+ 分钟无崩（HuskWD 380 §5，60.69 fps）；2026-12-01 重测桌面连跑 30 分钟（>600 s）无崩、无闪屏，1080p60 连播三遍不黑屏，用户现场验收判定通过。仍缺脚本化 p95 与掉帧计数，那部分归 0.0.40 |
| rootfs 主体走全新装机端到端 | ⬜ 0.0.39 | 0.0.38 的 rootfs 是现树导出，没走装机流程 |
| 只换加载器的 0.0.38 → 完整包 0.0.39 升级路径 | ⬜ 0.0.39 | 没实测 |
| 加载器不读 rootfs 的 `ld.so.cache`：自带私有 `.so` 的应用必须软链进默认目录 | ✅ 0.0.39（2026-12-01 真机，evidence 389） | 两处根因一起修：①`ld-stage1.so` 的 `_dl_load_cache_lookup` 直接 `bl` 读 `/etc/ld.so.cache`，不是 GOT 槽、又在 `_dl_init` 之前，路径 shim 拦不到——现在嵌入期定位那条字面量改指 `nr_read_rootfs_cache`，从 `NR_ROOTFS` 打开 guest 缓存、把 `/` 开头的值加前缀重写进匿名映射；②`husk-ldconfig` 条目按字节序升序写，加载器二分查找要 `_dl_cache_libcmp` 降序——补排序。实测 `/opt/cachetest/hello` 在 `/` 与 `/tmp` 都出 `hello ct=7`，`CDLL("libctest.so")` 出 `dlopen ct=7`，Firefox 161 正常，缓存 1153 条。未动：默认目录软链仍会被当候选；`/opt/firefox` 未进 `ld.so.conf.d`，三个私有库仍靠软链 |
| 办公软件 LibreOffice 打不开（`DeploymentException` / `X11 error`） | ✅ 0.0.39（2026-12-01 真机，evidence 390） | 两个运行时根因：①`realpath()` 对已带 rootfs 前缀的路径只剥前缀、不解析软链；②`dladdr()` 交出宿主路径和软链名，LO 拿它算 `$BRAND_BASE_DIR`，于是去找 `lib/aarch64-linux-gnu/unorc` 而真文件在 `program/`。shim 两处都修：realpath 走完整 chase；新增 `dladdr`/`dladdr1` 拦截，返回规范化后的 guest 路径。第三处是出装问题：rootfs 只装了 X11 的 `libvclplug_genlo.so`，`libreoffice-gtk3` 只被 `libreoffice-gnome` Recommends，离线清单已补。真机 Writer 起窗、GUI 正常；`soffice --version`、Firefox、apt、ldconfig 无回归 |
| 桌面里拿不到 root：`su` 被 husk-su 直接拒，`sudo` 结构性不可用 | ✅ 0.0.39（2026-12-01 真机，evidence 391 §3） | 两条路分开定性：`sudo` 永远用不了——它靠 setuid 提权，而本域里 root 就是 Android 应用 uid，`setuid` 位不生效，PAM 修好后报 `effective uid is not 0`；`su` 是我们自己的策略，放开「切到 root」即可，侧向切换（非 root→另一个非 root）仍然拒。真机 `su husk -c 'su -c id'` → `uid=0(root) gid=0(root)`。App 侧把 `sudo` 指向 husk-su（`HUSK_SUDO=1`），`sudo id` 也出 `uid=0`。运行时侧 commit `57dbd27` + `c9f6b58` |
| GTK4 `GSK_RENDERER` 当前值复核 | ⬜ 0.0.39 | evidence 186 是旧值 |
| 软键盘删除键一次删两个字：`WdIme.sendKeyEvent` 不看 action，一次按键发两对 down/up | 🟡 0.0.39 已改，等软键盘真机复测 | 主仓库 `WdIme.kt:113`，上游 `SystemIME.java:293` 是按 action 分的；后端 `pressed_keys` 去重只丢连续同态，中间夹 up 拦不住。只在 App 侧改，运行时无需动 |
| guest 进程的 comm 是 `libld.so`，`pgrep -x` / `pkill -x` 失效 | ✅ 早于 0.0.39（2026-11-23 落地，2026-12-01 复核，evidence 391 §1） | 修法早就在 shim 里：`path-shim/src/lib.rs:1544` `name_once()` 从 `/proc/self/cmdline` 取被跑程序 basename 后 `prctl(PR_SET_NAME)`，`boot.rs:948` 在 guest 代码之前调用（`74d3e4e`/`b1e9d48`，当时证据 146）。2026-12-01 复核：`/proc/28225/comm`=`gnome-shell`、`/proc/28233/comm`=`dbus-daemon`，guest 内 `pgrep -x gnome-shell` 直接命中 28225。原「45 个进程全叫 libld.so」是探针错判，已更正 |
| LibreOffice 画布 GPU 加速（Skia-Vulkan / VCL-OpenGL） | ⬜ 0.0.40 | 2026-12-01 实测（evidence 391 §2）：能起能画，画布走 Skia **raster**。原判「构建不带 Skia-Vulkan」不准——`libskialo.so` 里 Vulkan 代码在（`vkCreateInstance` 2 处、`skgpu::VulkanInterface`、`sk_app::VulkanWindowContext`、`Could not load vulkan library`）；真正挡住的是配置面：`main.xcd` 的 Skia schema 只有 `Skia`/`UseSkia`/`ForceSkia`/`ForceSkiaRaster`，**没有 Vulkan 项**。强行 `SAL_FORCESKIA=1 SV_APP_SKIA_VULKAN=1` 起 Writer，maps 里有 `libskialo.so` 但无 `libvulkan.so.1`；`SAL_FORCEGL=1`+`SAL_DISABLESKIA=1` 也无 `libGL`/`libEGL`，只剩 cairo（VCL OpenGL 这个构建里确实没了）。运行时侧无解（libvulkan 在树里、ICD 也在，问题不是可见性），要吃得换 LO 构建或在 LO 源码里开 Vulkan 平台分支——单独一轮 |
| 指针加速曲线 / 手感 | ⛔ 不在 Husk | 归 WD 侧，按当前决定下次再弄 |
| 视频播放黑屏 / 冻结 / 指针残影 | ✅ | 2026-11-30 收口：HuskWD W31，在飞帧 1500 ms 无 ack 主动丢会话重连；天玑真机 1080p60 连播三遍不黑屏、播放器关掉后画面逐张一致（evidence 381）。同源改动高通共用，高通机未复测 |
| 浏览器内视频 | ✅ 2026-12-01 | Firefox 161 上 H.264（`MEDIA_CODEC_USED=video/avc`）与 VP9（`video/vp9`）都出画，画面经 WD 上屏正常；根因在应用侧库路径与媒体进程，与本仓库无关。证据：HuskWD `evidence 384`、Linuxhub `docs/design/evidence/388-firefox-media-20261201/`。真实站点与长稳未验 |

以下四项已收口，不再进 0.0.39：

| 项 | 结果 |
|---|---|
| 天玑 WD 跑通（设备内编 mutter 46.2 + WD 补丁、换库、起桌面、对齐输入） | ✅ HuskWD `0.1.8`：evidence 378 首帧上屏 + DEVICE 合成；379 Xwayland 活、指针可达右缘、点击/双击/右键成立；380 剪贴板双向、30 min 无崩。GPU 链 zink→PanVK→kbase，60.69 fps |
| Wayland(WD) 呈现链：天玑端 | ✅ 两端都交付：高通 `0.1.7-qcom`、天玑 `0.1.8`，同一 tag 同一发布页，两个资产 `-qcom` / `-mtk`（H63 / §22） |
| Xwayland 接入 | ✅ `accept`→`accept4`，真机 xterm 正常 |
| 0.0.37 发布前提：PanVK/Zink + 19 项 readback 全绿 | ✅ 19/0 |

## 21 · 外部阻塞与 UNKNOWN（不能算 Husk 欠账）

| 项 | 类型 | 依据 |
|---|---|---|
| 宿主无自己的 X server → 桌面 GPU 全局继承、打开设置对比无 Husk 侧结果 | ⛔ H36 | evidence 349 §4：`XOpenDisplay failed (DISPLAY=':0')`；PRoot 中位 2810 ms 不可比 |
| 宿主无 CameraManager / AudioRecord / GNSS / socket 实现 | ⛔ H59 桥 | evidence 366 §9 |
| Android 触摸不进宿主窗口 | ⛔ H48 | evidence 359 §2/§5 |
| 宿主重写 `/etc/profile.d/doro-gpu.sh`、钉死 ICD | ⛔ H50 | evidence 361 §8 |
| 16K / 64K 页内核真机 | ❓ | 无设备 |
| Adreno / KGSL 真机 | ✅ 驱动侧 + 上屏全通（上屏走 WD，X11 的 DRI3 不再是终态） | evidence **370**：通路全部实测；仅「加速 + 画面正确」未达成——三种后端各坏一半，且 zink 上两症状叠加，说明坏在 guest GPU→X server 共用那一跳，不在后端光栅层 |
| GitHub Actions 实跑 | ❓ | 缺 `workflow` 权限 |
| 宿主 X server 拿不到 DRM 渲染节点 → DRI3 不可用 → 客户窗口无法合成 | ⛔ 宿主侧（非驱动欠账） | evidence **371** §4：app 进程 fd 只有 `/dev/kgsl-3d0`（无 `/dev/dri/*`）；guest `/dev/dri/renderD128` 是 shim 假节点且 `adreno_ioctl()` 只答 `DRM_IOCTL_VERSION`；`MESA-EGL: DRI3 error: Could not get DRI3 device`（`platform_x11_dri3.c:517`，语义为「扩展在、`x11_dri3_open` 失败」）。解决方向两条：A 走 WD/Wayland（合成器在 guest 内）；B 补 KGSL 版 DRM 翻译 **且** 宿主能提供 DRM 节点 |


## 22 · Wayland(WD) 呈现链（口径与归属）

> **口径（2026-11-28 用户更正）**：高通与天玑**最终都走 WD**，X11 只作过渡；两条线共用同一套呈现链，
> 只有 GPU 驱动链不同（高通 Turnip + KGSL / 天玑 PanVK + kbase）。

**实现与缺陷记账不在本仓库**：WD 的协议、daemon、mutter 后端补丁、输入语义、缺陷账本（W1–W24）
全部在 **HuskWD** 仓库（GPL-3.0，发布名 `HuskWD-<ver>-qcom` / `-mtk`）。

本仓库只留两件事：

| 归属 | 内容 |
|---|---|
| GPU 驱动侧 | 源码构建 Turnip（`vendor/turnip/`、evidence 371）、按芯片补丁入口 `CHIP_PATCHES`、**H67**（A825 GMEM 路径 → `TU_DEBUG=sysmem`，evidence 376） |
| 上屏状态（结论口径） | **两端都跑通**。高通 2362×1080 完整上屏、动效在 GPU 上，**用户 2026-11-29 验收：动效流畅、应用秒开**。天玑 2400×1080 首帧上屏、DEVICE 合成、指针可达右缘、Xwayland 接 X11 应用、剪贴板双向、30 min 无崩、60.69 fps（HuskWD evidence 378–380） |
| 天玑构建环境与库 | 2026-11-29 设备内原生 aarch64 编 mutter 46.2 + WD 补丁，634/634 通过，产物 3,701,976 B。2026-11-30 按高通同法交付五个 `.so`（APK `assets/husk/mutter-wd/`，逐个 sha256 校验）并起桌面。详见 HuskWD `docs/design/wd-mtk-track-20261129.md` |
| 天玑 GPU 路线候选 | 2026-11-30 用户提供第三方调研（USER_STATED，我方未 clone/未读源码/未实测）：候选为 PanVK+zink、原厂 Mali Vulkan+自制 WSI、libhybris+原厂 EGL（需 root）。**结论：路线不换，先跑通现网 PanVK 基线**。详见 HuskWD `docs/design/wd-mtk-track-20261129.md` §8 |
| 结论口径 | H63（X11 → WD 迁移）在本仓库只记状态，细节指向 HuskWD |


## 23 · 缺陷账本全量索引（118 条，原 `docs/design/defect-ledger.md`）

> 只留编号、一句话、状态与证据指针；完整描述在原文，结论已并入上文各节。

| ID | 一句话 | 状态 | 证据 |
|---|---|---|---|
| H1 | 干净 clone 只跑 ./gradlew 会成功打出 0 块 .so 的空壳 APK | FIXED | BUILD SUCCESSFUL，随后 unzip -l … |
| H2 | make check 只查 39 个 crate 里的 12 个 | FIXED | audio-relay 注入 E0308 后旧列表 rc=… |
| H3 | 单测只有 3 个 crate 进 CI；video-protocol 零测试 | FIXED | grep -rl "#\[cfg(test)\]" 只有 … |
| H4 | 发布命名契约只有联网半，离线规则从未进 CI | FIXED | audit-release-names.sh 需要 gh，… |
| H5 | 第 1 轮的四张审计清单没有落库，无法"保持可复现" | FIXED | 修前 docs/ 下无对应文件；修后见 evidence … |
| H6 | video-protocol / husk-va-driver 的单测在本机（macO… | FIXED | cargo test -p husk-va-driver … |
| H7 | video-protocol 的 commit() 不校验 write_seq：空环上… | FIXED | 新单测修前在 unwrap_err() 上 panic（拿… |
| H8 | libc 门禁与运行树版本不一致：包库记录 2.39-0ubuntu8.12，实际补丁… | FIXED | 修前两棵最终树均记录 8.12，但两份 libc.so.6… |
| H9 | CI 的 apk / android 两个作业一直红：用了 ANDROID_NDK_L… | FIXED | run 45824212545：no clang at /… |
| H10 | 第 2 轮开工前 main 上连续 6 个提交的 CI 全红（apk/android … | FIXED | 5bc335c…13231bd 六个 run 全 fail… |
| H11 | guest 工具交叉链接只给 --sysroot，没有给目标 GCC 支持目录；NDK… | FIXED | ld.lld: error: cannot open cr… |
| H12 | 16-umount-legacy.sh 用 awk 解析挂载表，但有效发行树可以只有 … | FIXED | 最终树实跑 awk: command not found，… |
| H13 | docs/ENGINEERING.md 的 loader 指纹表落后于当前 path-… | FIXED | 文档写 ld-embedded.so 3f4189e2..… |
| G9 | 内嵌桌面验收只检查文件/日志，不检查实际帧和输入落地：全黑或大块缺失仍可能被人眼漏掉 | FIXED | evidence 334：修前无 raw screensh… |
| H14 | husk-session.sh 启动系统 bus 时，后台 dbus-daemon 让… | FIXED | 修前 run-fd-identity-probe.sh 超… |
| H15 | 9263c0e 修改嵌入 loader 的 drm-shim 后，docs/ENGIN… | FIXED | 旧文档 96b96bbe... / 5319d128...… |
| S1 | 假 fd 身份有三份实现，规则各不相同：drm-preload 用子串 contain… | FIXED | 三处源码 runtime/crates/{drm-prel… |
| S2 | path-shim 对"无状态假 DRM fd"回 EBADF(9)：fd 本身是我们… | FIXED | 真机修前 registered_fd=6 rc=-1 er… |
| S3 | 设备上存在三份 libld.so（APK lib 目录 / files/linux/l… | FIXED | sha256：APK lib = 658f97e1…、fi… |
| S4 | fd-identity-probe 的 v4l2 名字语法用例用"errno≠ENOT… | FIXED | 对照表见 evidence 294 §3：plain / … |
| S5 | pathshim-drm-fake-fd-identity-lost 用 open("… | FIXED | 改前输出 registered_fd=6 … errno=… |
| S6 | 同一条件两层答案不一致：无 DRM preload 时 path-shim 回 EOP… | FIXED | 修前真机 pathshim-drm-fake-fd-ide… |
| S7 | husk-usermgr 的 save() 里四次 rename 不是事务：第三个失败… | FIXED | 单测 install_staged_rolls_back_… |
| S8 | 只读挂载的**元数据**写检查（chmod / fchmodat / chown / … | VERIFIED | 05-mount-audit.sh B-01 13 条全 … |
| S9 | 05-mount-audit.sh 声明 #!/bin/sh、注释也写"run ins… | FIXED | /tmp/05.sh: 75: Bad substitut… |
| S10 | 门禁 A 在测试树上跑出 24/12，其中 7 条用户管理项全红 —— 看似本轮 us… | FIXED | 门禁 A 修前 PASS=24 FAIL=12；按 ins… |
| S11 | pathconf(3) 是 glibc 内部路径查询包装，调用点没有可改写的 GOT/… | FIXED | 旧 loader PATHCONF v=-1 errno=… |
| S12 | statvfs、openat、access 在成功返回时把路径探测留下的 ENOENT… | FIXED | 同一探针：FREOPEN ok=1 errno=2、CRE… |
| S13 | 04-path-reliability.sh 把 Ubuntu 点版本写死为 24.0… | FIXED | 修前真机：PASS symlink-follow 的解析内… |
| S14 | run-path-race-probe.sh 没有像同组探针那样把 Makefile … | FIXED | 修前真机：/data/local/tmp/husk-ses… |
| P1 | 用解包 deb 拼出来的树没有 dpkg 文件清单：status 里 862 个包 i… | FIXED | grep -c "Status: install ok i… |
| P2 | nr-tools rootfs 的索引下载路径从不调用 finish()：包解包完就退… | FIXED | 修前 /tmp/nr-check2/var/lib/dpk… |
| P3 | 状态库是桩（只有 name/version + "staged by nr-tools… | FIXED | 真机 dpkg --admindir 修前：parsing… |
| P4 | usr-merge 链接用 Path::exists() 判断，而它跟随符号链接：sb… | FIXED | 修前暂存输出 staged: 1 entries in u… |
| P5 | 门禁 A 的断言依赖树里的包：shadow hash 用 awk、group entr… | FIXED | 干净树 PASS=27 FAIL=9，三行都是 got '… |
| P6 | 宿主的 EXPECT_PKGS_MIN 从来没传进 guest（guest 只读 ${… | FIXED | installed packages (want >= 9… |
| P7 | 按包拼出来的树没有 /usr/lib/locale/locale-archive（de… | FIXED | 修前：locale charmap 空、%A=Monday… |
| P8 | hard-link 校验把两条 test -s 用 && 串起来：没装 perl 的树… | FIXED | 66 包树安装日志：假警告 + -rwxr-xr-x. 1… |
| P9 | BASE 缺 libssl3t64：noble 的 coreutils 里 sort/… | FIXED | sort 的脚本静默返回空（门禁 A 的泄漏检查因此"PA… |
| P10 | BASE 缺 libc-bin/locales/acl/mawk：基础树里没有 get… | FIXED | 同 P5（三条空串）、getfacl 失败、no zh_C… |
| P11 | 出厂桌面树 files/linux/distributions/ubuntu-24.0… | FIXED | 真机：dpkg -C \ |
| P19 | 稳定 rootfs 是软链接时，husk-session.sh 按字面父目录取旧 bu… | FIXED | 主机负向测试修前：new rootfs libc was … |
| P12 | 同一棵树的 /etc/default/locale 是 LANG=C.UTF-8，且 … | FIXED | 修前 locale charmap 空、%A=Monday… |
| P13 | nr-tools 的 http_get 用 TcpStream::connect((H… | FIXED | 真机/主机侧观测：22:42 起 ls cache/deb… |
| C1 | 整块 glReadPixels 在本树 guest Mesa 里坏：目的行距被当成 1… | CORRECTED by C4 | 独立探针（ctypes，不共用 Rust 代码）：W×H … |
| C2 | 第 5 轮缺"截图类 / 宽度边界 / 金丝雀"三类测试：289 只测了一个 16×1… | FIXED | 新探针首版 13 条全红 —— 全是建帧阶段粘住的 0x5… |
| C3 | DRI3 / dma-buf 在"X server 跑在应用内、本机无 render … | VERIFIED | evidence 290：/dev/dri/renderD… |
| C4 | 2026-11-25/26 的“16 字节行距”不是 Mesa 缺陷，而是探针把 GL… | FIXED | 修前 readback.py 实测 PACK_ALIGNM… |
| G1 | GPU 默认值（ICD / GL 驱动 / GLES 上限 / PANVK 兼容位）只… | VERIFIED | 由加载器 path-shim/src/gpuenv.rs … |
| G2 | 多进程并发吃 GPU 会不会串（假装/共享失败）没有测过 | VERIFIED | 同树同时起三个读回进程，三次都是 zink/PanVK，各… |
| G3 | PanVK 的 PANVK_DXVK_COMPAT：默认值到底有没有真的注入、以及它是… | VERIFIED | 树里 etc/husk/gpu-env 有 PANVK_D… |
| G4 | Mali PanVK 只存在于手工补过的测试树，发行 bundle 没有驱动；干净安装… | FIXED | 手工树 GPU 9/0，但 release-tree-v2… |
| P14 | nr-tools 的 HTTP 下载只靠 read_to_end() 等 EOF；镜像… | FIXED | 旧构建在 718 deb 停 1 小时以上；采样栈为 ht… |
| P15 | nr-tools rootfs --packages 直接替换 BASE，自定义桌面列… | FIXED | 设备原文 usr/bin/env: error while… |
| P16 | install-husk.sh 对非空目标目录没有防护；残留的实体 bin/sbin/… | FIXED | 修前原文 tar: can't remove: ./bin… |
| P17 | 安装器只要存在 python3 就无条件要求 libblas.so.3 / libla… | FIXED | OSError: libblas.so.3: cannot… |
| P18 | make dist 没有打包或断言 guest-config/linuxhub-sys… | FIXED | 修前 TREE_INTEGRITY PASS=12 FAI… |
| D1 | 传感器原先只有 NDK 枚举，没有 guest 可消费的 Linux 接口 | FIXED | 旧矩阵 sensors=absent、no sensor … |
| D2 | V4L2 facade 没有 CROPCAP / CROP / SELECTION，G… | FIXED | 旧 loader 上 v4l2-test 的 CROPCA… |
| D3 | DQBUF 把 Camera2 纳秒时间戳按微秒拆进 timeval，tv_sec 放… | FIXED | 修后契约测试在单位修正前得到 timestamp=2781… |
| D4 | V4L2 buffer 宣称 TIMESTAMP_MONOTONIC，但 Camera… | FIXED | 旧 loader 上 GStreamer gstv4l2s… |
| D5 | IIO 的 class/bus 视图整棵指向 subsystem，导致 /sys/cl… | FIXED | 真机修前 cat /sys/class/iio/iio:d… |
| D6 | 定位被整体归到“需要 Java 回调”后没有 guest 接口，实际可先落地不依赖自定… | FIXED | 修前 guest 没有 gpsd socket；GPSD_… |
| P20 | 用户从系统设置页重新授权后，权限状态只在 pending=true 分支里清零；设置页… | FIXED | 旧 APK：设置页重新授权后日志只有 STATE |
| C5 | 活跃的 19 项读回套只留在手工命令和旧 evidence 里；正式门禁只有 gl-p… | FIXED | 基线 git show HEAD:Makefile 无 r… |
| G5 | ~~当前 Husk APK/发行树没有自己的 X server，无法完成“桌面 + G… | OUT-OF-SCOPE | evidence 329 的失败对象是独立调试壳，不是 H… |
| G6 | 新的四路 GPU 长稳门禁把 RSS 下降误判成增长，导致一次错误的 FAIL=1 | FIXED | 第一次 300 秒四路运行四个工作负载均 errors=0… |
| H16 | 应用内 Xlorie 的构建不可重复：build.sh 二次执行会在已应用的树上失败，… | FIXED | evidence 330：修前 A=fd35d09…、B=… |
| H17 | 应用内桌面入口硬编码 Ubuntu 固定 rootfs，而主运行时使用 rootfs-… | FIXED | 旧 desktop.rs 只尝试 files/linux/… |
| G7 | 内嵌 X11 已有 husk_xlorie_send_touch/mouse/key … | FIXED | evidence 332：修前 drain_input()… |
| G8 | desktop::ACTIVE 在 fork launcher 后立即置真，guest… | FIXED | evidence 333：修前无 husk-desktop… |
| G10 | 第 6 轮只有无桌面四路 soak 和单个 nested GTK 检查，没有三个 GU… | FIXED | evidence 335：修前 15-gpu-global… |
| H18 | 受跟踪的 .py 数为 0，但活跃门禁仍用 Python heredoc 做 stra… | FIXED | evidence 336：修前 coverage-swee… |
| H19 | 设备探针的 device_path() 只匹配裸 files/rootfs-full，… | FIXED | evidence 336 §4：run-path-race… |
| H20 | 13-egress.sh 仍用 Python socket，并把 awk/curl/p… | FIXED | evidence 337：修前真机 awk: 未找到命令、… |
| H21 | 05-mount-audit.sh 仍用 Python 验证只读 dirfd 写入、元… | FIXED | evidence 338：修前脚本包含 12 处 pyth… |
| H22 | rt-server-parity.sh 的 26 处 python3 和 2 处 aw… | FIXED | evidence 339：修前静态计数 python3=2… |
| H23 | 把“宿主 App 没提供 X server”错误归因成 Husk 运行时缺陷，导致方针… | FIXED | b48bd56 首次把独立调试壳缺少 X server 记… |
| H24 | 35ab14a 把 Xlorie 源码、libXlorie.so、同进程 deskto… | FIXED | 修前 git ls-tree 可见 third_party… |
| H25 | syslog_libc 用固定字符串 parity: … 检查，但 openlog(3… | FIXED | evidence 341：完整日志确有 parity[18… |
| H26 | 真机 files/linux/husk/libld.so 仍是旧构建 69d591…，… | FIXED | evidence 341：第一次 make gate-a … |
| H27 | A-hw 没有先唤醒设备；ColorOS LcdOff 会冻结 App，导致相机 so… | FIXED | evidence 342：修前息屏状态 PASS=11 F… |
| H28 | GPU soak 使用 POSIX shell 的保留变量 SECONDS 传时长；M… | FIXED | evidence 342 §6：make gpu-soak… |
| H29 | 相机门禁把仓库相对 ROOTFS / LD 原样传进 adb shell，guest … | FIXED | evidence 343 §1：LD=files/husk… |
| H30 | 相机 raw 用例在 guest 启动失败后仍无条件 wait fixture hos… | FIXED | evidence 343 §2：H29 失败后继续等待 6… |
| H31 | 相机 raw fixture 会 unlink App 正在监听的 camera.so… | FIXED | evidence 344 §2：先跑相机 fixture … |
| H32 | audio-setup、audio-relay、audio-capture、audio… | FIXED | evidence 344 §3：修前新树找不到四个工具，a… |
| H33 | 能力矩阵仍把 iio-sensor-proxy D-Bus 写成 UNVERIFIED… | FIXED | evidence 344 §5：源码固定文案为 iio-s… |
| H34 | 干净安装树使用 files/clean-audio-344/* 时，多个设备探针的 d… | FIXED | evidence 345 §1：门禁 A 已 PASS=3… |
| H35 | 活动 rootfs 选择器之外，音频、输入、编码器、AHB、视频桥、呈现和能力镜像仍硬… | FIXED | evidence 348 §1：10 个 app 侧路径仍… |
| H36 | Husk App 当前没有自己的 X server；Husk 用户态执行 gnome-… | OPEN | evidence 349 §4：PRoot 同探针 3 次… |
| H37 | 两次 loader 构建产出不同字节（869888 vs 738816），其中一份 p… | OPEN | evidence 350 §3：67f543b9 返回 /… |
| H38 | 宿主 X server 宣告 MIT-SHM 却拒绝 ShmAttach，gnome-… | OPEN | evidence 350 §4：Mtk-ERROR ...… |
| H39 | 升级替换工具后 usr/bin/passwd 等名字消失（只保留 usr/sbin 链… | FIXED | evidence 350 §2.5：initializat… |
| H40 | 宿主自带 doro-gpu-run 把 VK_ICD_FILENAMES 钉死在旧文件… | FIXED | evidence 351 §1：脚本第 92 行原文；两份… |
| H41 | 桌面冷启动 14.7 s：gnome-shell 创建到首帧 9.7 s，其中 **4… | FIXED | evidence 353：5 次冷启 tap_to_sur… |
| H42 | 会话退出不清理 $XDG_RUNTIME_DIR：gvfsd/ 里积压 146 个历史… | OPEN | evidence 353 §4b：设备上 ls tmp/r… |
| H43 | 设备与树里留着实验期的过期 ICD/驱动副本：husk_panvk_nosleep_t… | OPEN | evidence 357 §7：ls usr/share/… |
| H44 | --upgrade 安装器把**自己**当残留会话 kill 掉：它按 cmdline… | FIXED | evidence 358 §5：2026-11-27 实测… |
| H45 | 空目录 --fresh 安装必失败在 pass 2：库搜索路径在解包前按“目录是否存在… | FIXED | evidence 358 §8：usr/bin/env: … |
| H46 | make test-device 永远报 adb: device 'EV' not f… | FIXED | evidence 359/358：make test-de… |
| H47 | 01-functional-matrix.sh 用 rm -rf /tmp 清场，而桌… | FIXED | evidence 359 §2：跑完该脚本后 xdpyin… |
| H48 | Android 侧 adb shell input tap 完全不进宿主窗口：同一坐标… | OPEN | evidence 359 §2/§5：(60,1030)、… |
| H49 | 应用盘（左下角 Ubuntu 按钮）里每个工作区缩略图的右端缺一块**纯黑楔子**，连… | OPEN | evidence 361：连开两次截图字节相同、近黑 0.… |
| H50 | 宿主每次起桌面都重写 /etc/profile.d/doro-gpu.sh，并按 /e… | OUT-OF-SCOPE | evidence 361 §8：bash -lic 里读到… |
| H51 | /proc/self/exe 的 **execve** 没修（readlink 修过）… | FIXED | evidence 362：bash -c 'exec /p… |
| H52 | glGenerateMipmap 生成的 mip 各级内容本身就是坏的：每级右端都有一… | OPEN | evidence 363 §3：scale-wedge d… |
| H53 | 两处口径错误：COGL_DEBUG=no-auto-mipmap / COGL_DRI… | CLOSED | evidence 363 §6：会话 maps 是 mut… |
| H54 | 一次「GNOME 已退出，退出码 139」被复现，但**是我自己的实验补丁造成的**，… | FIXED | evidence 364 §1–2：22:36 连开 12… |
| H55 | 怀疑存在“只设了 32 个”的上限导致桌面崩 | FIXED | evidence 364 §3：runtime/crate… |
| H56 | 139 没有任何现场记录：崩溃处理器用栈上缓冲，栈一溢出就在处理器里二次崩溃，日志里一… | FIXED | evidence 364 §4：本次崩溃前后 nr-sig… |
| H57 | 应用盘缩略图黑楔子（桌面开 GPU 加速才出现）：PanVK 的 vkCmdBlitI… | FIXED | evidence 365 §1–2：clearonly 清… |
| H58 | 三条门禁脚本自己制造假失败：20-tree-integrity 的 DING 判据只认… | FIXED | evidence 366 §7：装着已修 DING 的树被… |
| H59 | 硬件门禁 A-hw 在测试宿主上是“权限 + 桥”两件缺失，而此前只记成“没授权”：宿… | 权限侧 FIXED | evidence 366 §9：仅加 debug 变体的 … |
| H60 | 相机预览能出画面，但**逐帧刷新、帧率极低**，桌面里不可用 | FIXED（观感待看） | 2026-11-30：根因是链上五个叠加项——1920×1080 每帧 3.1 MB、AE 没钉帧率导致弱光掉到十几帧、ImageReader 只有 3 个缓冲、取帧回放缓冲里的旧帧、NV12 的 UV 逐字节重建。改后实测 Camera2→NV12 28.94 fps、camera.sock 28.93 fps（husk evidence 382）；Snapshot 手感未验 |
| H61 | 标准 VA-API 视频路径（gst-vaapi → vaapih264dec → bridge → MediaCodec）在 High profile 与 1080p 上停摆 | 🟡 已改，运行未验 | 2026-11-30 修掉 CPU 回读路径三处缺陷：读后释放、忽略 `info.offset`、双遍全帧拷贝；并让队列满时丢弃无人认领的帧解 PTS 死等。装机后 `video|bridge|LISTEN` 正常、无崩溃。1080p High 的帧率与画面未验，旧 A/B 见 evidence 367-video-va-ab；本次改动见 evidence 383 |
| H62 | VA 资产只在设备 rootfs 里，没进 dist tar、也没进 App assets | CLOSED | 2026-12-01：`vendor/va/` + `make dist` + `install-husk.sh` + `assets/husk/va/` + `HuskRuntime.installVa()` 四处齐了，真机删文件重启回填验证过 |
| H63 | X11 → WD 迁移（换掉 X11 合成/呈现链路）：两端都交付 | CLOSED | 高通 husk evidence 373/374/376 + HuskWD `0.1.7-qcom`；天玑 HuskWD evidence 378/379/380 + `0.1.8` |
| H64 | LibreOffice 的 `oosplash` 把可读的 `/proc/version` 判成未挂载；coreutils 的 `statx()` 也看不见合成文件 | FIXED | 2026-12-02：`stat_like()`/`statx()` 对 `virt_open()` 的 memfd 做 fstat/statx；真机 `stat` 两个合成文件 rc=0，`oosplash --version` 出 24.2.7.2。evidence 392 |

## 附 · Adreno 桌面「块状错色 / 窗口不合成」与 Mali 修补差异（2026-11-28 实测）

> [!WARNING]
> **本节写于 2026-11-28 上午（预编译 freedreno 阶段），当天下午已被推翻，只作历史现场保留，不要当现状引用。**
> Turnip 已改成**源码构建**并上机：`vendor/turnip/d211037c-adreno-825/`，SHA-256 `35577a1a…89ad75f5`，
> evidence **371**，总账见 §9.5 第 3 行。因此下面表格里的「预编译 / 无源码 / 无对应修补」与结尾那句
> 「必须把 Turnip 也变成我们源码构建」**都已完成**：壁纸块状错色消失、GNOME 不再 139、
> `zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))`、glxgears 607–997 FPS。
> 仍然成立的只有一条：**客户窗口内容上屏没有通路**，原因已定位到宿主 X server 取不到 DRM 渲染节点
> （DRI3 报 `Could not get DRI3 device`），见 §21 最后一行。

**为什么天机修好了、高通像什么都没修：不是环境变量差，是驱动源码补丁的有无。**

| 项 | 天机（Mali G77 / PanVK） | 高通（Adreno 825 / Turnip+gallium） |
|---|---|---|
| 驱动来源 | `vendor/panvk/fristonerr-1.2.0-mali-g77/`，**我们自己源码构建**，有 `PROVENANCE.md` + `SHA256SUMS` | `libvulkan_freedreno.so`（Turnip）、`libgallium-27.0.0-devel.so` 均为**预编译**，无源码、无补丁 |
| 块状缺色/楔子 | H57 **FIXED（源码）**：`vk_meta_draw_volume()` 6 顶点/2 三角形在 Mali v9 jm 上第二三角形画歪 → 目标区域永不着色；改为单三角形 + 精确 scissor，近黑 0.1490→0.0000 | **无对应修补**（同一份 `vk_meta` 共用代码，但没做 Turnip 构建） |
| 冷启动 2s 空转 | H41 **FIXED（源码）**：kbase 建 context 后 `nanosleep(2s)` 改 `PANVK_KBASE_WARMUP_MS` | 不适用（KGSL） |
| 环境注入 | G1/G3：loader 注入 `gpu-env`，`PANVK_DXVK_COMPAT=0` | 同一注入机制可用；本轮实测 `@GPU_FAMILY` 写错一个字符 → **整份 gpu-env 被静默丢弃**（`gpuenv.rs`: `SLOT_N=0; return`） |

单变量实测（本机、只改 gpu-env、每次重启桌面 + 截图）：

| 后端 | 壁纸块状错色 | 面板/dock | 桌面图标(DING) | 说明 |
|---|---|---|---|---|
| llvmpipe | 无 | 正常 | 正常 | 对照组 |
| freedreno 原生 | **有**（x=848/896/1712，16/32px 块，隔行交替） | 正常 | **不画** | 上游 Mesa #16184 / #16189 同类：a7xx/kgsl 块状错色，**所有 FD_MESA_DEBUG 均无效**，同机 zink 干净 |
| freedreno + `notile` | **更糟**（错色列变多） | — | — | 证明缓冲本身是 tiled/压缩布局，强推线性更不对 |
| zink(Turnip) | **无** | **窗口内容不合成**（dock/面板黑） | 不画 | `TP_UBWC_FLAG_HINT=1` 后壁纸仍干净、窗口仍不合成 |
| zink + `GSK_RENDERER=cairo` | 无 | 同上 | 仍不画 | 已确认该变量进了 DING 的 environ；plank(2 进程)、ding 均存活 → **不是 GTK 渲染器，是窗口内容合成层** |

已排除（全部单变量）：UBWC(`noubwc`)、`COGL_DEBUG=disable-pbos`、Cogl 全套纹理/读回优化(`disable-atlas/shared-atlas/fast-read-pixel/npot-textures`)、`CLUTTER_PAINT=disable-clipped-redraws`、DING 关闭、宿主拷贝层（guest 内 XGetImage 与 SurfaceFlinger 两路一致，说明写入布局与读取假设不符）。

**结论（判断）**：高通要真正对齐天机的水平，必须把 Turnip 也变成「我们源码构建 + 同族补丁」，否则只是换后端在两种坏法之间跳。

## §22 2026-12-02 晚 · 客户「node-babel7 / dpkg -V 报文件缺失」排查现场（收尾记录）

结论按层记，不夸大：

| 事实 | 证据（真机 RMX3357，调试包 rootfs） |
|---|---|
| 镜像里根本没有 `node-babel7` | `dpkg/status` 里 `^Package: node-babel` 命中 0；`/var/lib/dpkg/info/node-babel*` 0 个；`/usr/share/nodejs/` 下没有 `@babel` |
| 镜像不带 APT 索引 | `/var/lib/apt/lists` 空（0 个文件）→ 任何 `apt-cache policy` / `apt install` 之前必须先 `apt-get update`（需要 guest 网络） |
| `dpkg -V` 报「文档 / man 缺失」是预期噪声 | 镜像裁剪了 `/usr/share/man`（只剩 28 个目录），`/usr/share/doc` 保留 1278 项 → 每个包都会被报缺 man |
| 软链接没被压平（排除镜像构建把符号链接写成普通文件的怀疑） | `/usr/bin/awk -> ../../etc/alternatives/awk` 仍是 symlink |
| 裸 shell 里跑 `dpkg`/`dpkg-query` 的结果不可信 | 手工用 `libld.so` 起 bash 时 path shim 的 open/stat 侧未生效：`dpkg-query -S /bin/ls` 都查不到，`ls /usr/bin/dpkg` ENOENT，但 `dpkg --version` 正常 → **这类探针只能当负证据，别当结论** |

所以用户那次「包内核心文件被校验修改」还没定论，需要在**真实会话**里补三条：
`apt-get update && apt-cache policy node-babel7`、`dpkg -V node-babel7`（看每行校验标记是 `??5` 还是 `d?`）、
`ls -l /usr/share/nodejs/@babel/cli/lib/babel/index.js /usr/bin/babeljs`。不做这三条不下结论。

## §23 2026-12-02 深夜 · 0.0.39 之后待修清单（Claude CLI 安装暴露的一串）

按依赖顺序记，**A 不修，B/C 白补**。证据全部来自真机 RMX3357、调试包、正规会话环境（`NR_ROOTFS`+`NR_LD`+`NR_LIBRARY_PATH`+`NR_SIGSYS`+`GLIBC_TUNABLES`）。

### A. 运行时（path-shim）

| # | 问题 | 证据 | 状态 |
|---|---|---|---|
| A1 | node 的 stat 路径没映射，模块解析全废 | `/tmp/y.js` 存在，`fs.existsSync`→true、`fs.readFileSync`→正常，但 `fs.statSync`→`ENOENT`；`node /tmp/x.js`→`MODULE_NOT_FOUND` | ⬜ |
| A2 | 裸 syscall 绕过 shim | ctypes：`libc.stat/fstatat/statx` 均 0（成功），`syscall(291,…)`/`syscall(79,…)` 均 -1 ENOENT（看到宿主路径） | ⬜ |

### B. 镜像内容

| # | 缺什么 | 证据 | 状态 |
|---|---|---|---|
| B1 | `curl` | `/usr/bin/curl` 不存在（有 wget/git） | ⬜ |
| B2 | `npm` / `corepack` | dpkg 无 `npm`；`/usr/share/nodejs/npm`、`/usr/bin/npm`、`corepack` 全无 | ⬜ |
| B3 | `ripgrep` | `/usr/bin/rg`、`/usr/bin/ripgrep` 都没有（Claude Code 依赖） | ⬜ |
| B4 | APT 索引 | `/var/lib/apt/lists` 0 文件，`apt-cache policy` 只有 `/var/lib/dpkg/status` 100 优先 → 一切 `apt install` 都是 `Candidate: (none)` | ⬜ |
| B5 | Node 22 | 镜像只有 `nodejs 18.19.1+dfsg-6ubuntu5`（noble 自带），apt 里没有 22 | ⬜ |

### C. 包管理 / alternatives（疑似 A1 连带，修完 A 再复测，不先改）

| # | 问题 | 状态 |
|---|---|---|
| C1 | `node-babel7` configure 失败：`/usr/bin/babeljs-7 不存在`，连带 npm 与一批 node-* 配置失败 | ✅ 2026-12-03 修（根因是 §27 的 errno，不是缺文件；`apt-get install -y node-babel7` → `Setting up node-babel7` 干净收尾） |
| C2 | `update-alternatives` babeljs 组不存在、手动注册报候选路径不存在 | ✅ 2026-12-03 修（同一根因；`--install` rc=0，`babeljs`→7.20.7） |
| C3 | `babeljs-7` 符号链接目标 `babel.js` 引用的 `lib/babel.js` 缺失，实际只有 `lib/babel/` | ✅ 误判（07:20 的 `@babel/cli` 本来就只有 `lib/babel/`，`babel.js` 是 `require("../lib/babel")` 目录入口；真实原因是 configure 没跑完，alternative 没建出来） |

### D. App 侧

| # | 问题 | 证据 | 状态 |
|---|---|---|---|
| D1 | 默认浏览器设成火狐会被顶掉 | `.config/mimeapps.list` 由我们每次启动重写（`DesktopDefaults.kt` profile 资产 + `LinuxContainerManager.kt:540/1179`），覆盖用户选择 | ⬜ |
| D2 | 触摸板（已在 72e52604 里修，真机未复测） | `touchMode` 默认 `1` | ◐ |
| D3 | 二级页面返回键（已在 72e52604 里修，真机未复测） | 顶层 BackHandler 补 FILE_TRANSFER/REPAIR/USB/LAN | ◐ |
| D4 | 开声音视频卡顿（已在 72e52604 里修，真机未复测） | 音频 23 ms 分片 + 线程优先级 + 缓冲 0.25 s | ◐ |

### 交付口径

A+B+C+D 改完 → 重编 `libld.so` → 重打 APK → **不动版本号**直接替换 `myth-zeus` 资产 → 真机四条验收：`node /tmp/y.js` 跑通、`npm -v` 有返回、`apt install npm` 不再挂 babel、重启后默认浏览器仍是火狐。

## §24 2026-12-02 深夜 · §23 的进展（真机已修，镜像尚未重打）

| 项 | 结论 | 真机证据 |
|---|---|---|
| A1+A2 | **已修**（`1a0590b`）：shim 接管 libc `syscall()`，291/79/56/48/439 走路径映射；BODY_PATCH 与 libc-interpose.txt 同步加 `syscall`，构建期打进 guest libc | `/tmp/y.js`→OK(4B)、`/usr/bin/ls`→OK、`/data/local/tmp/gr.sh`→ENOENT（宿主路径不可见）、`node /tmp/z.js`→`js ok v22.11.0`、`npm -v`→`10.9.0` |
| E1 | **已修**（`b389356`）：`sudo -v/-k/-K` 安静成功，不再掉进 usage 分支 | `sudo -v`→0、`sudo -n true`→0、`su husk -c 'sudo -v'`→0 |
| E1 现象 | LinuxHub 软件包安装器第一步 `sudo -v` 失败 → 打印 `usage: sudo [-EHnS]…` → 「管理员验证失败，安装已取消」 | 用户 wechat 4.1.13.29 arm64 安装现场 |

设备上当前状态（仅本机，未进镜像）：新 `libld.so`（1328640 B）+ 新 `libc-nop.so.6`（1777664 B）+ 新 `husk-su`（530008 B）+ `/opt/node22` + `/usr/local/bin/rg` + npm/npx 包装脚本。
老文件都留了 `.stock-bak` / `.bak-pre-*` 备份。

**还没做的**：B1~B5（镜像内容）、C1~C3（babel，需在修好 A 之后复测）、D1（默认浏览器被重写）。

---

## §25 2026-12-02 19:0x · §23 收尾：镜像重打 + 用户新报两条

### 用户新报（原话）

1. **LinuxHub 软件包安装器装 wechat 4.1.13.29 直接被挡**：
   ```
   正在验证管理员权限...
   usage: sudo [-EHnS] [-u user] command [arg ...]
         sudo -i | -s [command]
   管理员验证失败，安装已取消。
   ```
2. **火狐设成默认浏览器，重启/重开又被顶掉**。
3. node/babel/npm/Claude CLI 一路挂（§23 A/C）。

第 3 条根因已在 §24 修完（libc `syscall()` 被 shim 接管）。第 1 条根因同 §24 E1：
安装器第一步 `sudo -v`，husk-su 把 `-v` 当无参开关却没给命令 → 掉进 usage 分支 → exit 1。
`b389356` 已修。**安装器脚本本身不用改**：它是 `sudo -v` → `sudo apt-get install`
的正规写法，坏的一直是 husk-su 的参数表。

第 2 条：`DesktopCompatibility.ensureFirefoxDefaultBrowser()`，
每次会话启动把 `text/html`、`application/xhtml+xml`、`x-scheme-handler/http(s)`
钉回 `firefox.desktop;`，与 `ensureDebMimeAssociations` 走同一个
`applyMimeDefaults`（LinuxHub 仓库）。

### 镜像重打（这次真的进镜像了）

| 项 | 做法 | 状态 |
|---|---|---|
| libld.so / libc.so.6 / husk-su | 直接换 APK 资产 `assets/husk/arm64-v8a/`，`ensureInstalled` 按 sha 自愈 → **覆盖安装即可生效，不需要重新初始化** | ✅ 49a8d415 / 8ac037f4 / 2001d2b2 |
| curl / ripgrep / Node 22 / npm·npx 包装 | 进 rootfs 镜像（真机已装好的那棵树上直接打包） | ✅ |
| APT 索引（§23 B4） | 镜像里仍未 `apt-get update`，`apt-cache policy` 依旧 Candidate: (none) | ⬜ 联网才补 |
| babel（§23 C1~C3） | 根因已修，需要在**真会话**里复测 `apt install npm` | ⬜ 待复测 |

`ASSET_REVISION` 提到 `husk-runtime-hardware-unified-50-syscall-sudo-20261202`，
`LIBC_PATCHED_SHA256` 换成 `49a8d415…`，否则老树不会自愈到新 libc。

---

## §26 2026-12-02 21:0x · 拦截成本：一次 stat 从 9 条系统调用砍到 2 条

真机 RMX3357，`strace -c` + 20 万次循环基准（`/tmp/b.c`）。

### 改了什么

| 项 | 改动 | 效果 |
|---|---|---|
| 裸 syscall 覆盖 | 从 5 个号扩到 20 个（readlinkat 78 / unlinkat 35 / mkdirat 34 / mknodat 33 / symlinkat 36 / linkat 37 / renameat 38 / renameat2 276 / fchmodat 53 / fchownat 54 / utimensat 88 / truncate 45 / chdir 49 / statfs 43 / execveat 281） | 自己发号的调用方（Rust nix、静态链接、部分 C 库）不再绕开 shim |
| fd → 宿主路径缓存 | `fd_real_path` 结果缓存 8 条，close/dup2/dup3 丢项 | 每次相对路径少一条 readlinkat |
| cwd 缓存 | AT_FDCWD 的相对路径不再每次 readlink(/proc/self/cwd) | 每次少一条 readlinkat |
| stat 父目录 fd 缓存 | 命中时退化成一条 `fstatat(fd, name)` | **每次 stat 少 7 条系统调用** |
| 挂载表重读节流 | `NR_MNT_REFRESH` 原来默认「每次解析都重读 /run/husk/mounts」，改成每 128 次读一次（`NR_MNT_EVERY` 可调，1 恢复旧行为） | 每次路径操作少 openat+read+解析 |

### 数字（20 万次，同机同进程）

| 操作 | 改前 | 改后 | 倍数 |
|---|---|---|---|
| `stat` 相对路径 | 36.0 µs | **5.6 µs** | 6.4× |
| `stat` 绝对路径 | 31.6 µs | **5.5 µs** | 5.8× |
| `fstatat(dirfd,"f")` | 16.2 µs | 12.5 µs → 随父目录缓存继续下降 | — |
| 参考：裸 `getpid()` | 0.27 µs | 0.36 µs | — |

`NR_NOCACHE=1` 关掉全部缓存可复现「改前」一列，所以这不是两台机器的对比。

### 踩到的坑（重要）

`rootfd()` 的存活校验（`fstat(ROOTFD)`）**不能**加节流。试过「每 32 次校验一次」，
结果进程起来后 `/usr/bin/bash` 直接 ENOENT —— 根 fd 在 fork/exec 与批量 close 之后
会被换成新号，少校验一次就拿着旧号去解析整棵路径。已回退，保持每次都校验。

### 还没砍的

`open` 走的 `pathop` 没有父目录缓存（每次仍要逐段走，实测 8.9 µs）。加它要处理
「创建 + 权限 + 归属」三条语义，留到下一轮单独验证。

### 验证

`dpkg -s bash`、`dpkg-query -W` 1048 个包、`node /tmp/z.js`、`npm -v 10.9.0`、
`sudo -v`、相对路径整套（`echo>f → mv → ln -s → readlink → cat → chmod 640 → rm -rf`）
全部通过；裸号用 ctypes 直接发号逐条验过。


---

## §27 2026-12-03 · `stat()` 成功却留下 `errno=ENOENT`：dpkg / alternatives 全线误判「文件不存在」

### 现象

`node-babel7` 的 postinst 每次都 exit 2：

```
update-alternatives: error: alternative path /usr/bin/babeljs-7 doesn't exist
dpkg: error processing package node-babel7 (--configure): ... exit status 2
```

但 `/usr/bin/babeljs-7` **确实存在**（`ls -l` 看得到，`test -e` 为真）。而且
`update-alternatives --install` 对**任何**路径都报不存在，包括 `/bin/nano`、
`/usr/bin/python3.12`；`--display editor` 把所有既有 alternative 全标成「不存在，已移除」。

### 根因

dpkg 判断「文件不存在」看的是 **errno**，不是返回值
（`lib/dpkg` 的 `fsys_pathname_is_missing()`）：

```c
errno = 0;
if (stat(root_pathname, &st) < 0 && errno != ENOENT)
    syserr(_("cannot stat file '%s'"), root_pathname);
if (errno == ENOENT)
    return true;              /* ← 判定「不存在」靠这一句 */
```

我们的 shim 内部会先探一次宿主路径（失败 `ENOENT`），再落到图里的真路径并成功，
于是 `stat()` **返回 0，但 errno 留成 ENOENT**。dpkg 据此认定文件不存在 →
`update-alternatives` 全线拒绝 → `node-babel7` 的 postinst 失败 → `apt install npm`
以及一批 `node-*` 的 configure 全挂。

实测（RMX3357，本机同一进程）：

```
libc.stat("/usr/bin/python3.12")  → ret=0  errno=2   ← 修前
libc.stat("/usr/bin/python3.12")  → ret=0  errno=0   ← 修后
libc.lstat / libc.statx 同上
```

`openat()` 早就在成功返回前恢复 `entry_errno`，stat 这一组漏了 —— 不是新 bug，
是一直没被发现，因为绝大多数程序不看「成功时的 errno」。

### 改法

`path-shim`：`stat_like()` / `statx()` 拆成入口 + `_inner`，成功返回前把进入时的
errno 原样写回。语义与 glibc 一致：成功不动 errno。改动只有两条 `memcpy` 级操作。

### 数字（同机、同 harness、同 env，min of 3 × 2 万次）

| 项 | 旧 loader `8ac037f4`（0.0.39 出厂） | 新 loader `59773c63` | |
|---|---|---|---|
| `stat` 绝对路径 | 19.13 µs | **3.77 µs** | 5.1× |
| `stat` 相对路径 | 21.23 µs | **3.82 µs** | 5.6× |
| 参考：裸 `getpid()` | 0.26 µs | 0.26 µs | — |

差值不是来自 errno 那两条指令，而是因为出厂的 `8ac037f4` 是 §26/§22 之前的那版
（父目录 fd 缓存、cwd 缓存、挂载表节流都没进去）。`922e88d8` 回退 loader 时退掉的是
「快但会 SIGSEGV」的 `78b98b5e`，连带上表的优化一起退回了。这次的 `59773c63` 是
**从当前 HEAD 重新编**的：优化在、errno 修在，RMX3357 真机桌面连续渲染正常
（壁纸/停靠栏/桌面图标/顶栏时钟都在走），没有再出现 mutter 首帧 SIGSEGV。

### 真机验收（RMX3357，release 包）

| 项 | 结果 |
|---|---|
| `dpkg --configure -a` | 干净（无 `node-babel7` 报错） |
| `apt-get install -y node-babel7` | `Setting up node-babel7 (7.20.15+ds1+~cs214.269.168-6build1)` |
| `update-alternatives --install /usr/bin/zzalt zzalt /usr/bin/python3.12 70` | rc=0 |
| `babeljs-7 --version` | `7.20.7 (@babel/core 7.20.12)` |
| `babeljs --version`（走 alternatives 链） | `7.20.7` |
| 真实转译 | `babeljs-7 /tmp/in.js -o /tmp/out.js` → 输出可被 `node` 执行 |
| `node` / `npm` 回归 | `v22.11.0` / `10.9.0` |

### 还没修的（同一条路的边角）

`lstat()`/`stat()` 在**部分**符号链上仍会误报：`lstat /etc/alternatives/babeljs`
回 ENOENT、`stat /usr/bin/babeljs` 回 ENOENT（`execve` 走链是好的，`babeljs`
能正常启动；`update-alternatives --query` 会因此打一行 EINVAL 警告但不影响
`--install`）。归 0.0.40 单独查，别在发版前动它。

---

## §28 2026-12-03 07:1x · 139 复诊：`e48863c` 那批缓存让 gnome-shell 首帧 SIGSEGV，提速整批归 0.0.40

现象：新包在**全新初始化的容器**上进桌面直接 `退出码 139`。

结论：`139 = 128 + 11 = SIGSEGV`，gnome-shell/mutter 被信号打死，不是会话脚本的 `exit 1`
（那个是上一轮的独立问题，已修）。与 §22 / `922e88d8` 记的「打进 App 后 mutter 首帧必崩」
是同一批东西——12-03 06:2x 为拿 errno 修复重编 loader 时把 `e48863c`（§26）带回来了，
139 跟着回来。**热的旧容器里复现不出来**，所以第一轮判断错在「测的是热容器」。

处置（已在 0.0.39 / Myth-Zeus 202 内）：

- 出厂 loader 换成 `eb7c16f5…`（1328640 B）= `e48863c^` 的树 + **只加** §27 的
  `stat()` errno 修复。代价：`stat` 回到 ≈19 µs，与 `8ac037f4` 同量级（功能修复全在，
  性能持平，不是倒退）。
- 提速不拆着上，整批明确归 **0.0.40**：先定位首帧崩在哪条缓存，再一并出厂。

### 0.0.40 · 极端提速项（代码在 `e48863c` 里，只是没出厂）

| # | 项 | 状态 | 已知收益 |
|---|---|---|---|
| P1 | `stat` 父目录 fd 缓存 | 已写，未出厂 | 每次 stat 少 7 条系统调用；31.6 → 3.8 µs |
| P2 | cwd 缓存（`AT_FDCWD` 不再每次 `readlink(/proc/self/cwd)`） | 已写，未出厂 | 每次相对路径少 1 条 readlinkat |
| P3 | fd → 宿主路径缓存（8 条，close/dup2/dup3 丢项） | 已写，未出厂 | 每次相对路径少 1 条 readlinkat |
| P4 | 挂载表重读节流（`NR_MNT_EVERY`，默认 128 次一读） | 已写，未出厂 | 每次路径操作省 openat + read + 解析 |
| P5 | 裸 syscall 覆盖 5 → 20 个号 | 已写，未出厂 | 覆盖面（Rust nix / 静态链接 / 部分 libc 不再绕开 shim），不是速度项 |
| P6 | `open` 的父目录缓存 | 未写 | §26 留的下一轮；要处理「创建 + 权限 + 归属」三条语义 |

合计口径（RMX3357，同机同进程）：`stat` 绝对 19.13 → **3.77 µs（5.1×）**，
相对 21.23 → **3.82 µs（5.6×）**。**数字是实测的，不能用的是版本**——因为首帧 SIGSEGV。

下一步（0.0.40 起手）：全新初始化容器上抓 `/tmp/nr-sigsys.log` 的 `segv|` 行，
用 `NR_NOCACHE` 逐条开关 P1–P4，定位到具体哪条缓存让多线程首帧踩空，再整批上。

⚠️ `rootfd()` 存活校验**不能**节流（§26 已记：每 32 次校验一次就让 `/usr/bin/bash` ENOENT），
查这个问题时别顺手加上。

---

## §29 2026-12-03 09:2x · 139 复核：**GPU 是好的，前面那条归因错了**

§28 记的「139 来自 e48863c 那批缓存」在**相关性**上仍然成立（带缓存的 loader 在全新容器里
必崩、无缓存版不崩），但**机理**上当晚先后写过两版猜测，两版都是错的，这里一并撤掉：

| 当晚写过的猜测 | 复核结果 |
|---|---|
| `e48863c` 那批父目录/cwd 缓存 → 首帧 SIGSEGV | 相关性成立，**但没定位到具体哪条**，机制未知（UNKNOWN） |
| 全新容器缺 `<rootfs>/dev-dri-fake/` → Mesa 枚举不到 `renderD128` → surfaceless → 139 | ** disproved（FACT）** |

### 反证（2026-12-03 09:24，同一容器、同一 loader、全新初始化后）

`/dev-dri-fake/` 是存在的（`card0` + `renderD128` 都在），gnome-shell 日志里仍然有

```
MESA: warning: kbase: KBASE_IOCTL_MEM_EXEC_INIT failed: 不允许的操作 (executable BO allocation will not work)
libmutter-Message: ... Created surfaceless renderer without GPU
```

而**同一个容器里**跑 `eglinfo -p surfaceless -B`：

```
OpenGL core profile renderer: zink Vulkan 1.3(Mali-G77 MC9 (MESA_PANVK))
OpenGL core profile version string: 4.6 Mesa 26.3.0-devel (git-b84f02a451)
FristOneRR 1.2.0 (Mesa 26.3.0-devel)
```

也就是 **PanVK 正常枚举到 Mali-G77、Zink 正常建出 GL 上下文**。这两条「看起来很吓人」的日志
本来就是长期已知项：`MEM_EXEC_INIT → EPERM` 见 evidence **229 §3**（「已知限制，这一轮不动」）
与 **319**（「没有阻止本套 GLES 读回」）；`Created surfaceless renderer without GPU` 是 mutter
在没有 DRM device 时的正常降级，见 evidence **96 / 97**（当时桌面照样跑起来）。

**结论（FACT）**：139 不是 GPU 初始化失败，也不是 `/dev-dri-fake` 缺失。以后查 139
不要从这两条日志下结论，先把 `eglinfo` 的 renderer 打出来。

### 今天的实测（RMX3357，release 包，`app-release.apk` sha256 `fda51f3f…`）

出厂 loader = `eb7c16f5…`（1328640 B，「无缓存 + §27 stat errno 修复」）。

| 步骤 | 结果 |
|---|---|
| 卸载 App → `pm install --staged` → 重启 → **全新初始化**（5 阶段，1 分 40 秒） | PASS |
| 首次进桌面 | PASS（壁纸/顶栏/停靠栏/桌面图标都在） |
| 冷启动 #1（force-stop → 重开 → 进桌面） | PASS |
| 冷启动 #2 | PASS |
| 冷启动 #3 | PASS |
| **整机重启**后冷启动 | PASS |

### 5 倍提速项的归属不变，但下一次的查法改了

P1–P4（父目录 fd 缓存 / cwd 缓存 / fd→路径缓存 / 挂载表节流）仍然整批归 **0.0.40**，
现在工作区里的线程私有 arena 版本（`257e89a5…`）就是 P1–P3 的线程安全重写，**未出厂**。

下次动手的顺序（比上一轮省时间）：

1. 先在同一容器里用 `eglinfo` 确认 GPU 正常，把 GPU 这条排除掉（一条命令，30 秒）。
2. `NR_NOCACHE=1` 与不设两种情况各跑一次桌面，确认 139 只在缓存开着时出现。
3. 然后把 `cache_off()` 拆成按层（`NR_NOCACHE_PFD` / `_CWD` / `_FDPATH` / `_MNT`）逐条开，
   每条一次桌面启动（约 30 秒），**不要**每次重打包 + 重新初始化。

---

## §30 · 相机画面「三份 / 下半绿」：把预览上限写进了协商 (2026-12-03)

**现象（USER_STATED, RMX3357）**：相机能打开，但画面被切成三份一模一样的镜头挤在上半，
下半整片绿，颜色还有污染。

**根因（FACT，读码得出，两处口径不一致）**：

- App 侧 `app-rs/src/camera.rs` 把预览封顶 `CAMERA_PREVIEW_MAX_PIXELS = 1280 * 720`，
  `clamp_preview_size()` 会把 `OPEN w=… h=…` 夹到 ≤ 1280×720。
- 宿主侧 `v4l2-shim` 却按**相机真实尺寸表**枚举（最高 1920×1080），`fit()` 也只按像素距离
  取最近值，**不含这个上限**。于是 guest 可以 S_FMT 到 1920×1080、按 1920×1080 mmap 缓冲，
  随后 `STREAMON` 拿回 `OK w=1280 h=720`。
- 旧代码在 `open_session()` 里**直接把 `d.w/d.h` 改成 1280×720**，但 guest 的 `bytesperline`
  和 mmap 早就按 1920×1080 定了；`DQBUF` 又把短帧按「bytes ≤ cap」原样拷进 1920 宽的缓冲，
  `used` 报成 1382400。消费者按 1920 宽读 1280 宽的撑行 → 每行末尾接下一行的 640 像素
  = 横排三份几乎相同的画面；Y 平面 1.38 MB 只铺到 720 行，剩下的行和整块 UV 都是 0
  = 下半片绿（U=V=0）。

**修法（0.0.39 内，`runtime/crates/v4l2-shim/src/lib.rs`）**：

1. `PREVIEW_MAX_PIXELS = 1280*720` 写进 shim：`sizes=` 解析时直接丢掉超过上限的尺寸，
   guest 从此只会在 App 真能给的范围内协商；若整张表都超上限，退回最小的那一档（不让相机消失）。
2. `open_session()` 不再改写 `d.w/d.h`（那是 guest 已经 mmap 的契约），只在两者不一致时打
   `[v4l2] STREAMON: app serves AxB while guest negotiated CxD`。
3. `DQBUF` / `read()` 两条路径都加了 `nv12_letterbox()`：几何不一致时把源帧**居中 1:1**
   画进 guest 的几何里，边框填 Y=16 / UV=128（黑），再按需转 YUYV。绝不把短帧塞进宽行。

**验证（本机可做的部分）**：`cargo build -p v4l2-shim`（aarch64-gnu）通过；
`make preloads` + `tools/ci/audit-preload-exports.sh` 全绿；`nv12_letterbox` 的边界用等价
Python 实现跑过 4 组几何（含 1280×720→1920×1080、1920×1080→1280×720），最大写入下标
均 < 目标长度。**真机未验**：adb 断开（`adb devices` 空），等设备接上后第一件事是
开一次相机看 `[v4l2] STREAMON: app serves …` 有没有打出来。

---

## §31 · Claude Code 内置资产的权限坑（2026-12-03 晚）

**布局先说清，别把话说过头**（FACT）：

- npm 全局装的话，按本机前缀 `/opt/node22` 会是 `/opt/node22/lib/node_modules/@anthropic-ai/claude-code` + `/opt/node22/bin/claude`。
- 我们用的是 Bun 打包的独立 aarch64 ELF，**不经过 npm**，所以放在 `/opt/claude-code/claude`、入口链到
  `/usr/local/bin/claude` 是合法布局，**没有证据说明这个位置是错的**。

**真正的缺陷（FACT，App 侧引起）**：

| 项 | 现象 |
|---|---|
| 目录 | `/opt/claude-code` = `root:root 0700` |
| 原因 | `mkdirs()` 在 Android 上受 umask 077 影响，建出来就是 0700；容器里 root 就是 App uid，于是普通用户全部无权进入 |
| 后果 | 桌面用户跑 `claude` 报的是「找不到文件 / 目录不存在」，很容易误判成没装 |
| 另一个现象 | `/tmp/claude-<uid>` 先 EEXIST 再 ENOENT（换 TMPDIR 之后），**未定位**，怀疑是 shim 的 mkdir/stat 语义 |

**修法**：`clampClaudePermissions()` —— 目录 0755、二进制 0755、随附文档 0644，**每次**
`ensureClaudeCodeCli()` 都顺手归位，旧容器不用重新初始化。

**对外反馈口径（重要）**：不要写「离线资产部署到了错误的目录」。要写
「离线资产部署后的**目录权限**配置错误（0700 普通用户不可进入），且启动时存在临时目录异常
（`/tmp/claude-*` EEXIST → ENOENT）」。建议标题：
`[Bug] Claude Code 离线资产部署权限错误，普通用户无法正常启动`。

---

## §32 · 实验室 backlog：原生 APK 应用已上，支持服务未接线（2026-12-03 晚）

**已上线（LinuxHub 202 / Myth-Zeus，真机未验）**

- 设置 → 实验室，只有两项：
  1. **原生 APK 应用**：自检（原样输出 `pm list features` / `settings get global` /
     `am start-activity --windowingMode 3` 的**原始回显**，不再 `>/dev/null`）、
     Shizuku 授权、自由窗口开关、读取应用列表、写入「打开应用」抽屉（默认关，不写任何文件）。
  2. **支持服务（实验）**：只读扫描 guest 的 `.desktop`（`~/.local/share/applications`
     与 `/usr/share/applications`），页面明写两项「未接线」，不放假开关。

**明确不做（本版）**

- **deb 应用 → 安卓桌面快捷方式**：未接线。
- **最小链路启动**（点快捷方式只起该应用，不启整套 GNOME）：未接线。

**待定决策（挡着下一步）**

- 最小链路取哪一种：
  (a) 只起 WD 合成器 + 目标应用（能跑大多数 GTK 应用，工作量小）；
  (b) 连 GNOME Shell 都省掉（要自己处理焦点、剪贴板、输入法，工作量差一个数量级）。

**已知前置与风险**

- 自由窗口需要：Shizuku 授权 + `enable_freeform_support=1` + `force_resizable_activities=1` + **重启**。
- 国产 ROM 可能自己接管多窗口，AOSP 这两个开关不生效。参照 MagicDesk README：
  「Windowed launch without Desktop requires Shell access and supporting firmware」，
  且需要 Android 14+（Managed Desktop 15+）。
- 备选路线（若 freeform 全灭）：分屏 `windowingMode 4`（兼容性更好，但不可自由缩放）；
  或自建虚拟显示器 + 抓帧塞进 GNOME 窗口（完全不依赖系统窗口管理，1～2 周）。
- 全部**真机未验**：`adb devices` 为空。

---

## §33 · 相机「识别不到」复发（2026-12-03 晚 · UNKNOWN，未定位）

**现象（USER_STATED）**：之前相机已经能开（§30 修的是"三份/下半绿"），这次又变成**识别不到**。

**与本次改动的交集（FACT）**：无。

- `git status` 里 assets 只有 `app/src/main/assets/remote/index.html` 变动；
- `assets/husk/**`（loader、`v4l2-shim`）、`app-rs/src/camera.rs` **一个字节没动**；
- 本次改的是：实验室 UI、Shizuku 接入、安卓应用枚举、远程桌面的 Nagle/队列/光标。

**两个待查假设（都未验证）**

- **H1 媒体会话**：`$(XDG_RUNTIME_DIR)/husk-media` 缺失会让 `husk-media-session` 退 2，
  PipeWire/WirePlumber 起不来；而快照抓帧走的是 GStreamer → PipeWire（不是 `camera.sock`），
  所以"相机打不开"可能是媒体栈塌了，不是 v4l2。
- **H2 guest 侧 v4l2**：`[v4l2]` 日志缺失或 `STREAMON` 协商失败 → 设备枚举不到。

**需要的证据（真机，一次就能分清）**

```sh
cat /tmp/doro-startup-stage.log
ls -ld /tmp/runtime-*/husk-media
ls -l /dev/video*
cat /tmp/doro-pulseaudio.log | tail -20
```

**口径**：UNKNOWN。在拿到上面输出之前，不把这次复发归因到本次改动，也不写"已修复"。

**复现记录**

| 时间 | 状态 | 说明 |
|---|---|---|
| 2026-12-03 晚 | 识别不到（约 20 分钟） | 用户报"权限都给了"，期间无代码改动 |
| 2026-12-03 22:0x | **自己好了** | 用户确认；未做任何操作 |

**这条记录改变了判断**：不是"坏了"，是**间歇性**。能自愈说明更像**启动时序竞态**
（媒体会话 / v4l2 打开顺序），不是硬故障。下次复发的第一件事不是修，是**抓现场**：
上面四条日志 + `date`，连抓两次（坏的时候一次、好了之后一次）做对照，
才能判断是"没起来"还是"起来晚了"。

**不做的理由**：没有现场证据时改它，只会把稳定路径改坏（139 那次的教训）。

## §34 · Claude Code 起不来：不是路径映射写错，是**内联 svc 绕过 shim**（2026-12-03 晚）

**现场（FACT，用户给的 strace）**

```
[pid 25300] mkdirat(11, "claude-1001", 0700)              = -1 EEXIST
[pid 25300] newfstatat(AT_FDCWD, "/tmp/claude-1001", ...) = -1 ENOENT
EEXIST: file already exists, mkdir '/tmp/claude-1001'
```
同一批还有 `mkdirat(11,"qwer") = EEXIST` + `newfstatat(AT_FDCWD,"/home/qwer") = ENOENT`。

**读法**：`mkdirat` 带 dirfd，走的是**已经映射好的 fd**（客人侧），说"已经有了"；
紧随其后的 `newfstatat` 用**绝对路径**，落在**宿主**（安卓根），说"没有"。
同一个对象两个视图 → 调用方"建了却说没有" → 报 EEXIST 退出。

**为什么绝对路径那条没被映射（FACT + INFERENCE）**

- FACT：`/opt/claude-code/claude` 是 Bun/Zig 的 aarch64 ELF（385 475 840 B，动态链 glibc，
  `__fxstatat64`/`openat`/`syscall` 都从 libc 导入）。
- FACT：**可执行段里有 973 处 `svc #0`**（`0xD4000001` 逐段数出来的）。
  Zig 的 `std.os.linux` 就是内联 `svc`，**不经过 libc**，LD_PRELOAD 拦不到，
  也不经过 libc 的 `syscall()`（§26 补的那 20 个号是在 `syscall()` 上生效的）。
- INFERENCE：所以这个进程里**一部分文件操作直接落宿主**（绝对路径的 stat/open），
  另一部分经 libc 被 shim 映射进 rootfs（带 dirfd 的 mkdir/open，因为 fd 来自已映射的 open）。
- 已知的两种"裸号"我们都补过：libuv 的 `syscall(SYS_statx)`（有桩）、Rust nix（20 个号）。
  **内联 svc 是第三种，这两种机制都盖不到。**

**这不是本次改动引入的，也不是 `stat_lib` 的 bug（FACT）**

`ls / stat / dpkg -V / babeljs-7 / sudo / dpkg --audit` 全部正常，说明 libc 那条链是好的；
同一台机器上 1001 用户的体检：`/opt/claude-code 755 root:root`、`ldd` 缺库 0、
`sudo -v`=0、`sudo -n true`=0、`dpkg --audit` 干净、DNS+`http=200`。

**两条修法**

- **A 根治（0.0.40）**：拦截层下移一级 —— ①加载器改写 `svc` 站点（每程序 opt-in），
  或 ②`seccomp(SECCOMP_RET_TRAP)` + SIGSYS 处理改写寄存器后重放（只要路径号白名单）。
  代价：每条被拦的 stat 多一次信号，跟 §26 的提速方向相反，必须**按程序开关**。
- **B 不改拦截层（当天可用）**：**宿主路径对齐**。shim 对 `under_root()` 的路径是
  **原样透传**，所以只要把 `HOME` / `TMPDIR` / cwd 给成 **rootfs 前缀的真路径**
  （`$NR_ROOTFS/home/qwer` 等），裸 svc 与 shim 两条链看到的是同一个目录，分歧消失。
  相对路径本来就一致（内核 cwd 就是真目录），所以只有"绝对路径"需要对齐。
  这就是之前说的"Agent 环境自动对齐"，可以做成 `/usr/local/bin/claude` 的包装脚本，
  对所有"自己发号"的 CLI 通用。

**待验（真机一条命令）**

```sh
env | grep -E '^(NR_|HOME|TMPDIR|LD_PRELOAD)'
cd "$NR_ROOTFS$HOME" && TMPDIR="$NR_ROOTFS/tmp" HOME="$NR_ROOTFS$HOME" claude
```
起来 = B 成立，接着把包装脚本做进部署；不起来 = 只剩 A。

## §35 · 「音画同步了，但每隔几秒顿一下」——不在音频桥，在 guest 的**软件视频合成**（2026-12-04 18:2x · 高通 PLE110 实测）

**方法**：用户持续播放，我在主机侧连抓 3 分钟（logcat + `dumpsys media.audio_flinger` + `top -H`）。

**证据 1 · 我们这条桥没饿（FACT）**
`Track 1299`（pid 28213，`libld`→Java 桥）：44100 Hz、buffer 11025 帧（0.25 s）、延迟 296–377 ms。
10 秒采样：`Underruns 94040 → 94040` **不涨**；`FrmRdy` 在 5733–9261 之间波动（一直有货）。
→ AudioTrack 没有欠载，音频链是"一直在喂"的状态。

**证据 2 · 主机呈现侧一帧没丢（FACT）**
`HuskWD present hb`：171 个心跳，间隔中位数 1.00 s（最大 1.06 s），**fps 中位数 60.4（最低 56.8，最高 62.2）**，`stall=0 drop=0`。
→ 主机侧不是瓶颈，也没有周期性停顿。

**证据 3 · 热点在软件合成（FACT）**
`top -H -p 21134`（Firefox 主进程，整进程 103% CPU）：
`Renderer` 30.0% / **`SwComposite` 26.6%** / `WRRenderBackend#0` 10.0% / `WRSceneBuilderLP#0` 6.6% / `Compositor` 3.3%；
内容进程 21553（54.5%）里 `dav1d-worker` 在跑（AV1 软解）。
整机：`load 11.82 / %sys 212%`，swap 已用 9.1 G / 10 G，`kswapd0` 有占用。

**结论（INFERENCE）**：视频帧在 guest 里走的是**纯 CPU 合成**（Software WebRender 的 `SwComposite`：YUV→RGB + 缩放 + 混合全在 CPU）。
1080p 每帧这么合成，偶尔赶不上一次 → 画面顿一下；音频由 PA 单独喂管道，不受影响 → 所以"音画是同步的，只是隔几秒顿一下"。

**这条排除了什么**：不是 `ContainerAudioBridge` 的读循环、不是 AudioTrack 缓冲、不是主机 WD 的呈现/队列。
**没有排除**：guest 内 PA 侧 xrun（要看 `/tmp/doro-audio-bridge.log` 的 `max_gap_ms`）、以及 GPU 通道是不是根本没起来（软件 WR 通常意味着 Firefox 拿不到可用的 GL/Vulkan）。

**下一步（按顺序）**
1. Firefox `about:support` → Graphics：`WebRender` 是 Software 还是 GPU？`Compositing` 是什么？—— 一条就定方向。
2. 若软件 → 先查 GPU 通道（`/dev/dri`、zink/adreno ICD、`doro-gpu-run` 包装），修通后 `SwComposite` 应该消失。
3. 若 GPU 通而 Firefox 仍选软件合成 → 试 `gfx.webrender.software=false` / `layers.acceleration.force-enabled`；兜底给 mpv（`vo=gpu`）代替浏览器播。

## §36 · §35 的根因坐实：`DISPLAY` 指空 → Firefox glxtest 失败 → 全软件合成（2026-12-04 18:3x）

**about:support 现场（FACT，用户在机器上翻的）**

| 项 | 值 |
|---|---|
| 合成 | `WebRender (Software)` |
| WEBGL | `blocklisted`，`FEATURE_FAILURE_GLXTEST_FAILED` |
| VIDEO_HDR | `blocklisted`，同一个代码 |
| 音频后端 / 采样率 | `pulse-rust` / 44100 |
| 输出设备 | `Unix FIFO sink /run/doro-audio/pulse-output.pcm`，延迟 `0-0` |
| 环境变量段 | 只有 `MOZ_*`/`XRE_*`（Firefox 白名单，看不到 MESA/LIBGL）—— 但里面有 **`DISPLAY=:4`** |

**关键一步（FACT）**：`adb shell ps -A | grep -iE "xwayland|Xorg"` → **一个 X 服务器都没有**（44 个 guest 进程）。
即会话是 Wayland，而 `DISPLAY=:4` 是一个**悬空值**。

**因果链（INFERENCE，逐环都有数据）**
`DISPLAY=:4` 悬空 → Firefox 的 `glxtest` 按 X11 试一次失败（`FEATURE_FAILURE_GLXTEST_FAILED`）→
WebGL / VIDEO_HDR 被 gfxInfo 拉黑 → 合成降级 `WebRender (Software)` →
视频帧逐帧走 `SwComposite`（实测 26.6% CPU）＋ AV1 软解（`dav1d-worker`）→
整机 `load 11.8 / %sys 212%` → 每几秒赶不上一次 → 画面顿一下；音频由 PA 单独喂管道、
不受影响（AudioTrack 10 s 内 underruns 不涨、`FrmRdy` 持续有货、主机 `present hb` 60.4 fps `drop=0`）
→ 就是用户说的「音画同步，但隔几秒顿一下」。

**已改（未出厂、未真机验）**

1. `app/src/main/assets/firefox/doro-firefox`：`DISPLAY` 存在且 `/tmp/.X11-unix/X<n>` 不是 socket 时 `unset DISPLAY`。
   只影响浏览器启动器，不动全局（有真 X 服务器时行为不变，X11-only 老程序不受影响）。
2. §23 D1（默认浏览器被顶掉）：`DesktopCompatibility.applyMimeDefaults` 增加 `overwrite`/`desktopExists`，
   `ensureFirefoxDefaultBrowser` 只在「键缺失」或「当前处理程序指向的 .desktop 不存在」时才写；
   `LinuxContainerManager` 两处调用点传 `desktopEntryExists(home, it)`。
   `:app:compileDebugKotlin` + `DesktopCompatibilityTest` 通过（本地）。

**待验**：装新包后 `about:support` 的「合成」应变成 `WebRender`（不再是 Software），
`WEBGL` 不再 blocklist；同一条视频 `SwComposite` 线程应消失或大幅降低。

**还没解决的上游**：即便 glxtest 通过，高通目前整场会话是 **swrast/llvmpipe**
（`GpuRuntimeEnvironment.gnomeSessionShell()` 里只有 PANVK 走硬件，`ZINK` 落进 `else`），
所以「高通也能 zink→Turnip」仍是下一步要单独验的（有 mutter 崩的风险，一次只换一步）。

### §36 补记（18:35）· 「悬空 DISPLAY」假设**被推翻**

用户用 `env -u DISPLAY /usr/local/bin/doro-firefox about:support` 重开了一次（环境变量段里 `DISPLAY` 确实不见了，
`窗口协议=wayland` 正常），但：

| 决策日志项 | 结果 |
|---|---|
| `WEBRENDER` | env = **blocked**，`Blocklisted by gfxInfo`，**仍是 `FEATURE_FAILURE_GLXTEST_FAILED`** |
| `WEBRENDER_COMPOSITOR` / `_PARTIAL` | 同上 GLXTEST_FAILED |
| `HW_COMPOSITING` | default=available，env = **blocked，`Acceleration blocked by platform`** |
| `OPENGL_COMPOSITING` | unavailable，`FEATURE_FAILURE_OPENGL_NEED_HWCOMP` |
| `GPU #1` | 活动=是，描述=**`See failure log`**，内存=0 |

即：**有没有 DISPLAY，Firefox 都拿不到 GL**。所以「DISPLAY 悬空」不是根因（那条改动本身仍然正确，保留，但不解决问题）。
真正的卡点在更下一层：guest 里给 Firefox 的 GPU 进程**一个 EGL 上下文都建不起来**
（`Exhausted GL driver options`），而整场会话按代码本来就是 `swrast/llvmpipe`
（`GpuRuntimeEnvironment.gnomeSessionShell()` 只有 PANVK 走硬件）。

**下一步只有一个方向**：在 guest 里查 EGL/Mesa 实际能用什么平台（wayland? gbm? surfaceless?），
再决定是「补 wayland EGL 平台」还是「把高通会话切到 zink→Turnip」。
两条都要真机验证，都不该在没跑通前塞进正式包。

## §37 · 剪贴板（2026-12-04 18:3x · 用户报「粘贴复制版有一点问题」，未定位）

**现状（代码）**：`WdClipboard` 双向桥只处理 **`text/plain`**：
- 桌面→安卓：原生事件线程回调 `nativeSetClipboardText` → `setPrimaryClip`
- 安卓→桌面：`OnPrimaryClipChangedListener` + 回前台两处 `syncToGuest`
- 回声用 `lastText` 去重

**已知的天然短板（FACT，读代码得出）**
1. 只同步文本：图片、文件、`text/html`、富文本全部不同步。
2. 长度没有上限/分片，超长文本一次塞进单帧事件（协议载荷上限未核）。
3. `lastText` 是单一字符串：连续复制同一段文字（比如在两个窗口间来回复制相同内容）会被当成回声吞掉。

**缺一条**：具体现象（哪边复制 → 哪边粘贴、是否只在重启后失效、是否只有中文/多行出问题）。
拿到就按上面三条逐个排。

---

## §38 · 浏览器加速问题定界：**平台是通的，是 Firefox 自己探测失败**（2026-12-04 18:5x · PLE110 高通实测）

用户在 guest 终端跑了两份只读探测脚本（`/sdcard/diag.sh`、`/sdcard/diag2.sh`，输出 `/sdcard/r.txt`、`/sdcard/r2.txt`），结论如下。

### 一、平台侧全部正常（FACT，guest 内 python3 + ctypes 直调 libEGL / libvulkan）

```
client_ext  = ... EGL_EXT_platform_wayland EGL_KHR_platform_wayland ... EGL_MESA_platform_surfaceless
[default] OK egl=1.5 vendor=Mesa Project
createContext: ok
makeCurrent: 1
GL_RENDERER  = zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))
GL_VERSION   = OpenGL ES 3.2 Mesa 27.0.0-devel (git-b84f02a451)
vkEnumeratePhysicalDevices → dev0 name=Adreno (TM) 825 vendor=0x5143 api=1.4.363
```

即：**zink → Turnip → Adreno 825 这条硬件链路在 guest 里是通的**，任何普通进程都能拿到硬件 GL。

### 二、会话环境确实是 zink（推翻两条旧判断）

```
doro_gpu_mode=zink  doro_gpu_capability=kgsl  DORO_GPU_RUNTIME=1
MESA_LOADER_DRIVER_OVERRIDE=zink  GALLIUM_DRIVER=zink
VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/freedreno_icd.aarch64.json
FD_FORCE_KGSL=1  TU_DEBUG=sysmem  GSK_RENDERER=cairo
```

要纠正的两条旧结论：

1. **「高通路线整场会话是 swrast/llvmpipe」是错的。** 依据 `GpuRuntimeEnvironment.gnomeSessionShell()` 只有 PANVK 走硬件就下的判断，与运行时不符——实际下发的是 `gpu-env` 那份（zink）。写的和跑的不是同一条路，需要另查是谁下发的。
2. **§36「悬空 DISPLAY」不只是被推翻，连取证手段都是错的。** `Xwayland` 在跑（PID 31157），`DISPLAY=:2`，`/tmp/.X11-unix/X2` 是 socket。之前用 `adb shell ps -A | grep -i xwayland` 得到空结果，是因为 **adb 的 ps 根本看不见 guest 进程**（整个 guest 只有 `husk-bridges` 一个进程对 adb 可见），那个判据无效，以后不能再用。

### 三、`/opt/firefox/glxtest` 不存在（阻断原有取证路径）

这版 Firefox 没有独立 `glxtest` 二进制，`FEATURE_FAILURE_GLXTEST_FAILED` 是**进程内**探测产生的，外部复现不了。
剩下的取证路只有两条：`MOZ_LOG=GfxInfo:5,Widget:5` 抓 stderr；或直接上 force prefs 做 A/B。

### 四、「终端出中文」是误判，不是产品 bug（**不要改 fcitx 默认**）

现象：我用 adb 往 guest 终端注入打字，`/` 变成 `、`、`.` 变成 `。`（`sh /sdcard/a` → `sh 、sdcard、a`），`input text` 和 `input keyevent` 都一样。

但**用户本人用键盘打同一条命令是完全正确的**：

```
qwer@localhost:~$ { ls /usr/lib/aarch64-linux-gnu/dri/; echo ---; ls /usr/share/...
```

所以转换发生在 **adb 注入路径**（`input text`/`input keyevent` → app → guest），不在 guest 输入法。
`tools/guest-config/fcitx5-profile` 里 `DefaultIM=pinyin` 看着像元凶，但把它改成 `keyboard-us` **会把默认中文输入删掉，是倒退**，且解决不了注入问题。

- 结论：不改 `DefaultIM`。
- 要修的是注入方式：走 guest 侧的 `xdotool`/`wtype`（若有）或把命令写进 `/sdcard/*.sh` 让用户/自启动执行，不要用 `input text` 打长命令。
- 附带待查：`tools/guest-config/fcitx5-profile` 在整个仓库里**没有任何构建脚本引用**，而 guest 里 `~/.config/fcitx5/` 只有 `conf/`、没有 `profile`——这份配置到底有没有生效，存疑（UNKNOWN）。

### 五、内存（与「隔几秒顿一下」相关，FACT）

```
MemTotal 11,438,804 kB   MemAvailable 1,804,780 kB
SwapTotal 10,485,756 kB  SwapFree 1,810,408 kB   (ZRAM 3.1 GB 物理承载 9.0 GB)
loadavg 7.94 7.64 8.88
```

swap 用掉 8.7/10.2 GB、可用只剩 1.8 GB。软件视频合成之外还叠了一层换页，这两者会互相放大停顿。

### 待办（并入 0.0.40 / 周末批）

- [ ] 查清 `/etc/husk/gpu-env`（zink）与 `GpuRuntimeEnvironment.gnomeSessionShell()`（swrast）谁才是真正生效的那份，把矛盾消掉
- [ ] Firefox：`MOZ_LOG` 抓一次 GPU 进程失败原因，再决定补 EGL 平台还是加 force prefs
- [ ] `TU_DEBUG=sysmem` 是否可去（关掉了 Turnip tiled/UBWC 快路径）——潜在提速点，需真机 A/B

---

## §39 · Firefox 加速失败的真实位置：**它自己的 EGL 探测起不来，但系统 EGL 是好的**（2026-12-04 19:1x · PLE110 高通实测）

### 0. 先纠正 §38 的一个错误

Firefox 161 的探测二进制不叫 `glxtest`，叫 **`/opt/firefox/gfxtest`**（45776 B，存在且可执行）。§38 里「glxtest 不存在」是因为找错了名字，不是缺失。

### 1. Firefox 自己的探测：EGL 起不来（FACT）

```
$ ./gfxtest glx          → WARNING libEGL initialize failed / ERROR No visuals found
$ ./gfxtest glx -w       → WARNING libEGL initialize failed / ERROR EGL test failed (TEST_TYPE EGL)
$ EGL_LOG_LEVEL=debug MESA_DEBUG=1 ./gfxtest glx -w   → 没有任何 Mesa 调试输出
$ VK_LOADER_DEBUG=error,warn ./gfxtest glx -w         → 没有任何 Vulkan loader 输出
```

Mesa 调试和 Vulkan loader 调试**都一声不响**，说明失败发生在「拿到一个可用的 EGLDisplay」之前，没进到 Mesa 的驱动选择阶段。

### 2. 同一环境下，系统 EGL 完全正常（FACT，python3 + ctypes 直调）

```
client_ext: ... EGL_EXT_platform_wayland EGL_KHR_platform_wayland ... EGL_MESA_platform_surfaceless
wl_display_connect: OK
eglGetPlatformDisplayEXT: 有（经 eglGetProcAddress）
wayland      disp=ok init=1 err=0x0000 vendor: Mesa Project
surfaceless  disp=ok init=1 err=0x0000 vendor: Mesa Project
x11          disp=ok init=1 err=0x0000 vendor: Mesa Project
createContext ok / makeCurrent 1
GL_RENDERER = zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))
```

即：**系统能给 FireFox 需要的一切，但 Firefox 的探测程序拿不到。**

### 3. 一条硬约束（FACT，用 Firefox 自己的 gfxtest 测的）

```
./gfxtest vulkan -d /dev/dri/renderD128 → VULKAN_SUPPORTED FALSE
./gfxtest vaapi  -d /dev/dri/renderD128 → （空输出）
```

→ **本机没有硬件视频解码可用**：Turnip 无 VK 视频解码扩展、没有 VAAPI 驱动。
视频永远是软解（实测内容进程里跑的是 `dav1d-worker`，AV1 软解）。这条决定了很多「优化」方向是死路。

### 4. about:support 实测（截图读数）

表格里**所有** feature 都是 `env blocked / Blocklisted by gfxInfo / FEATURE_FAILURE_GLXTEST_FAILED`：
`WEBRENDER_* / DMABUF / DMABUF_WEBGL / GL_NORM16_TEXTURES / MESA_THREADING / WEBGL / VIDEO_HDR / ACCELERATED_CANVAS2D / HARDWARE_VIDEO_*`。
另外三条独立原因：
- `HARDWARE_VIDEO_DECODING` → runtime `unavailable`，`Requires DMABUF`（FEATURE_FAILURE_REQUIRES_DMABUF）
- `HARDWARE_VIDEO_DECODING_VULKAN` → user `disabled`，被 pref `media.hardware-video-decoding.vulkan.enabled` 关着（底层也不支持，见 §3）
- `WEBRENDER_DCOMP_PRESENT` → `Requires GPU process`（FEATURE_FAILURE_NO_GPU_PROCESS）
- `CANVAS_RENDERER_THREAD` → `Thread unsafe GL`

**所有问题只有一个上游：glxtest（gfxtest）失败 → gfxInfo 把整张表拉黑。**

### 5. 强行开硬件 WebRender 会崩（FACT，已回滚）

往 `user.js` 追加：
```
user_pref("gfx.webrender.all", true);
user_pref("gfx.webrender.software", false);
user_pref("webgl.force-enabled", true);
user_pref("gfx.x11-egl.force-enabled", true);
```
→ Firefox 启动即 `ExceptionHandler::GenerateDump`（minidump generation failed），主进程死。
已用备份 `/tmp/user.js.bak` 还原，`grep -c webrender.all user.js` = 0。
**结论：不能硬掰，必须让 gfxtest 自己能过。**

### 6. EGL 库层面的一个可疑点（部分 FACT）

```
nm -D libEGL.so.1        → eglGetDisplay / eglGetPlatformDisplay / eglInitialize
                           （没有 eglGetPlatformDisplayEXT）
nm -D libEGL_mesa.so.0   → 也没有 eglGetPlatformDisplay（Mesa 侧走 EXT 名）
```
用 `LD_LIBRARY_PATH` 指向 Mesa 的 libEGL 直接绕过 glvnd 派发，gfxtest **仍然失败**（说明不是"选错库"这么简单；也可能是 husk 加载器没采纳 LD_LIBRARY_PATH）。这条留待下轮。

### 7. 音频侧：已排除（FACT）

在 guest 里放 25 秒 440 Hz 纯音，用 `parec --device=doro_android.monitor` 抓 PA 实际送进管道的数据，逐 10 ms 窗算 RMS：

```
frames=1098970 secs=24.92
median_rms=15622.9 min=12448.8 max=18620.5
dropouts(<30% median) = 0
```
同时桥接 `underruns=2` 全程不涨。→ **音频链没有断点**；「每几秒卡一下」只能出在视频侧（软解 + 软件合成）。

### 8. 本次新增的自助通道（重要）

- `/sdcard/watch.sh`：每 1 秒轮询 `/sdcard/cmd.sh`，执行后把输出写到 `/sdcard/out.txt`
- `~/.config/autostart/doro-agent.desktop`：会话启动时自动起上面这个 watcher
- 用法：`adb push x.sh /sdcard/cmd.sh` → `sleep` → `adb shell cat /sdcard/out.txt`
- 意义：**不再需要用户手动敲命令**；且跨会话重启存活（前提是 autostart 生效，未单独验证过重启后的表现）

### 下一步（唯一有意义的）

让 `gfxtest` 能创出 EGLDisplay。它和 python 的差别只在「谁来 dlopen、用什么方式拿 eglGetPlatformDisplay*」，
下一步用 `strace -f -e trace=openat,dlopen` 抓 gfxtest 的 dlopen 序列，和 python 的逐行对比，找出分叉点。
在这之前不要再动 user.js 的 gfx.* 强制项（会崩）。

---

## §40 · 浏览器两个故障：一个修好并入包，一个确认是上游问题（2026-12-04 20:2x · 收尾）

### A. 默认浏览器被顶掉 —— 代码已修，跨会话验证未做

- 修法（已在装机的这一版里）：`applyMimeDefaults` 增加 `overwrite` / `desktopExists`，
  只在「键缺失」或「关联指向的 .desktop 已不存在」时才写 → 用户自己设的默认不会被覆盖。
- 真机现值正确：`xdg-mime query default text/html` = `firefox.desktop`，
  `x-scheme-handler/https` = `firefox.desktop`。
- **未验证**：跨会话重启后是否仍不被覆盖。重启会话会把进容器的命令通道一起杀掉
  （见 §39.8），所以留到打包那一次一并验。**这一条不算通过。**

### B. 视频「每几秒顿一下」 —— 已修（换解码器），待长视频确认

前提（FACT，用 Firefox 自己的 gfxtest 测）：本机**没有**硬件视频解码。

```
gfxtest vulkan -d /dev/dri/renderD128 → VULKAN_SUPPORTED FALSE
gfxtest vaapi  -d /dev/dri/renderD128 → 空输出
```

所以全部软解。软解里最贵的是 AV1（现场内容进程跑的就是 `dav1d-worker`）。
改法：`user_pref("media.av1.enabled", false);`，站点回落到 H.264/VP9。

- 已写进 `LinuxHub-2.0/app/src/main/assets/firefox/user.js`（随包发，重新初始化也在）
- 已在真机 /opt/firefox/doro-profile/user.js 上生效并重启，**不崩**
- 真机验证：命令行拉起 Firefox 打开 H.264 视频 → 正常播放到 `0:10/0:10`，画面正常
- **未验证**：原来会卡的网站/长视频上，卡顿是否消失（需要人眼听看）

### C. GPU 加速：确认卡在**上游**，本轮不再追

一句话：**Firefox 的所有图形特性被同一个上游失败堵死，且无法用 pref 绕过。**

```
about:support 决策日志（每一项都是同一个原因）：
  WEBRENDER / WEBRENDER_COMPOSITOR / WEBRENDER_PARTIAL / DMABUF / DMABUF_WEBGL
  GL_NORM16_TEXTURES / MESA_THREADING / WEBGL / VIDEO_HDR / ACCELERATED_CANVAS2D
  HARDWARE_VIDEO_DECODING*      → env blocked / Blocklisted by gfxInfo
                                  FEATURE_FAILURE_GLXTEST_FAILED
  HW_COMPOSITING                → Acceleration blocked by platform
  OPENGL_COMPOSITING            → FEATURE_FAILURE_OPENGL_NEED_HWCOMP
```

关键对照实验（这是判定「上游问题」的依据）：

| 谁去 init EGL | 结果 |
|---|---|
| Firefox 自带 `/opt/firefox/gfxtest glx -w` | `libEGL initialize failed` / `EGL test failed`（且 Mesa/Vulkan 调试日志一声不响，说明没走到驱动层） |
| 我自己写的 C 程序（同样的 dlopen + dlsym + eglGetDisplay + eglInitialize） | `display=0x… init=1 egl=1.5 vendor=Mesa Project`；wayland 平台 `init_wl=1` |
| python3 + ctypes 直调 libEGL | wayland / surfaceless / x11 三个平台 `init=1`，`GL_RENDERER = zink Vulkan 1.4(Adreno (TM) 825 (MESA_TURNIP))` |

**同样的调用，我们写的能通，Firefox 的 gfxtest 不通 → 差别在 gfxtest 内部，不在系统/驱动/环境。**

绕过的尝试（都失败，已全部回滚，备份在 `/tmp/user.js.bak`）：

- `gfx.webrender.software=false` + `gfx.webrender.all` + `webgl.force-enabled` + `gfx.x11-egl.force-enabled`
  → Firefox 启动即 `ExceptionHandler::GenerateDump`（minidump），主进程死
- 只留 `gfx.webrender.software=false` → 不崩，但决策日志仍全是 `GLXTEST_FAILED`，
  且 runtime 变成 `WebRender disabled`（把软件 WebRender 也关了，更差）
- `LD_LIBRARY_PATH` 指向 Mesa 的 libEGL 绕过 glvnd 派发 → 行为不变（husk 加载器不接受该路径覆盖）

顺带确认的库层事实：
`libEGL.so.1`(glvnd 1.7.0) 导出 44 个 egl* 符号，**不含 `eglGetPlatformDisplayEXT` 也不含 Mesa 私有的
`eglGetDisplayDriverName`**（只能经 `eglGetProcAddress` 取到）；而 `libEGL_mesa.so.0` 作为 glvnd
vendor 库不导出任何 `egl*` 公共符号。

### D. 后续要开 GPU 的话，只有这三条路（建议，未做）

1. **修 gfxtest 与 libEGL 的握手**：需要知道 gfxtest 具体在哪一步放弃。
   下一步能把 Mesa 日志打到出来（或给 glvnd 补一个导出 `eglGetDisplayDriverName` /
   `eglGetPlatformDisplayEXT` 的垫片）就能定位。属于 husk 侧 / 发行版打包侧工作。
2. **换一个自带 GL 栈的浏览器**：Chromium 走 ANGLE，可以直连 Vulkan(Turnip)，
   绕开 gfxInfo 这套 Linux blocklist。这跟「用户抱怨很多应用需要 Google 内核浏览器」是同一件事。
3. **播放器侧**：mpv `--vo=gpu --gpu-api=vulkan` 直接用 Turnip，做「看视频」的兜底方案。

### 当前设备状态

- `/opt/firefox/doro-profile/user.js`：原始备份 `/tmp/user.js.bak`；当前 = 备份 + `media.av1.enabled=false`
- Firefox 正在运行（H.264 视频可正常播放）
- 命令通道 `/sdcard/watch.sh` 运行中（20:10:25 起）；**注意：会话重启后不会自动恢复（XDG autostart 不生效），需要用户手动 `nohup sh /sdcard/watch.sh >/dev/null 2>&1 &`**
- 未打包、未提交、未发 release

---

## §41 硬解在 Qualcomm 上为什么是死的：桥把组件名写死成 MTK（2026-12-04）

### A. 结论（FACT）

**不是「本机不能硬解」，是我们的视频桥硬编码了联发科的 Codec2 组件名。**
高通机上 `AMediaCodec_createCodecByName("c2.mtk.avc.decoder")` 返回 null，
于是 OPEN 失败、一帧都解不出来 —— 而 socket 照建、`capabilities.txt` 照写 `ready`，静默失败。

### B. 判定过程（每一步都可复现）

1. **假证据纠正**：先前记的「`gfxtest vaapi` 空 → 本机不可能硬解」是错的。
   `vainfo` 不带参数时直接 **SIGSEGV（rc=139）**，一个字节都不打印；带上设备就正常：

   ```
   $ LIBVA_DRIVER_NAME=husk vainfo --display drm --device /dev/dri/renderD128
   libva info: va_openDriver() returns 0
   vainfo: Driver version: husk
   vainfo: Supported profile and entrypoints
         VAProfileH264Main               : VAEntrypointVLD
         VAProfileH264High               : VAEntrypointVLD
         VAProfileH264ConstrainedBaseline: VAEntrypointVLD
   rc=0
   ```

2. **硬件在**（`/vendor/etc/media_codecs.xml`，0644 可直接读）：
   `c2.qti.avc.decoder` / `c2.qti.hevc.decoder` / `c2.qti.vp9.decoder` / `c2.qti.av1.decoder`
   —— 全硬件，**整表 `mtk` 命中 0 次**。

3. **桥在跑**：`husk-bridges` 进程活着，`/run/husk/video.sock` 存在，
   guest 里任何用户都连得上（真机验证 `CONNECT_OK`）。

4. **决定性 A/B（直接说协议，不经过任何客户端）**：在 guest 里
   `python3` 连 `/run/husk/video.sock`，发同一行 OPEN，只换 `codec=`：

   ```
   PING  -> PONG bridge=video-v1
   MTK   -> OPEN_ERROR AMediaCodec_createCodecByName(c2.mtk.avc.decoder) failed
   QTI   -> OPEN_ERROR v1 bridge requires c2.mtk.avc.decoder, got c2.qti.avc.decoder
   ```

   两道闸门：**白名单只收 MTK 名字**；就算给了高通名，`create_by_name` 也拿不到。

5. **代码位置**（改前）：
   - `runtime/crates/va-driver/src/video_client.rs:95`、`lib.rs:1099`：OPEN 行写死 `codec=c2.mtk.avc.decoder`
   - `app-rs/src/video/bridge.rs:212-218`：`mime != video/avc` 和 `wanted != "c2.mtk.avc.decoder"` 两条硬白名单
   - `app-rs/src/video/bridge.rs:252-259`：`actual != wanted` 直接报错（即使兜底成功也会被这条打死）
   - `app-rs/src/video.rs:498-504`：mime → `c2.mtk.*` 的映射（**这条路径本来就有 createDecoderByType 兜底**，所以只有桥是死的）

### C. 为什么只有高通出问题、天玑不出

所有 VA / 视频桥的证据都是 RMX3357（MT6893，联发科）上做的（见 383 号证据）。
MTK 上 `c2.mtk.avc.decoder` 真实存在，写死也能跑；换到 SM8735（高通）名字对不上，整链静默失效。

### D. 改法（本轮已落地，最小面）

只改 `app-rs/src/video/bridge.rs`，**不动客人侧 va-driver**（保留旧驱动兼容）：

1. `codec=` 变成可选；空或 `auto` 就不按名字找。
2. 先 `createCodecByName`，拿不到就 `createDecoderByType(mime)` 兜底 ——
   和 `video.rs` 里已经验证过的写法一致，也是唯一跨 MTK / 高通 / AOSP 都成立的取法。
3. 删掉两条白名单；`actual != wanted` 从「报错」改成「记 `codec-substituted` 日志」。
4. `OPEN_READY` 和日志里报**实际**选中的组件名（`codec_name: actual`），
   以后一眼就能看出跑的是哪个解码器。

`husk-bridges` 新产物：sha256 `870bdb8a76cc8341667194a2fcf959bac53c646a5c2375b6a97058b2cb8c5e9a`（679040 B），
已换进 `LinuxHub-2.0/app/src/main/assets/husk/arm64-v8a/husk-bridges`。

### E. 未验证 / 待办

- **NOT VERIFIED**：真机重装后用 A/B 脚本重跑，确认 `OPEN_READY ... codec=c2.qti.avc.decoder`（本轮装机后被命令通道打断，见 §39.8）。
- 待办：`va-driver` 侧 OPEN 行还写着 mtk 名字（靠兜底能过），下一轮顺手改成 `codec=auto`。
- 待办：VA 驱动只广告 H.264 Main/High/CB；HEVC / VP9 / AV1 的 profile 表没补，
  所以网页里的 HEVC/VP9/AV1 仍然只能软解。
- 待办：Firefox 要用上它还需要 `media.ffmpeg.vaapi.enabled` + `video-cpu` 通道（像素走控制 socket、不依赖 EGL/dmabuf）。
- 合成仍是软件（§39 的 `GLXTEST_FAILED` 是另一个问题），所以「硬解通了」≠「播放不卡」，
  只能说解码这块不再是 CPU 大头。

---

## 42 · 默认浏览器「设了不是默认」——最终归因（2026-12-04，与 §26 的 5 倍提速合并到下一轮）

> 用户原话：「很多机制是不是都能跟 PRoot 一样，但你要自己弄很多操作机制」。
> 结论：**这条链的病根不在 mimeapps，而在「同一件事有两套身份/两套真值」**。
> 定性与 §26（loader 缓存导致 139）不同源，但**同一轮修**，因为它们都要动 runtime。

### 42.1 现象

Firefox 设置页常显「Firefox 不是您的默认浏览器」，点「设为默认」无效；每次重启容器回到原样。
GNOME/`gio` 侧同时显示默认是正确的 —— 两边给出的答案长期不一致。

### 42.2 证据（真机 RMX3357→PLE110，`/sdcard/Android/data/com.linuxhub.myth/files/doro-mimeapps.log`）

```
21:43:53 AUDIT fixed-owner uid=1001            ← 宿主写入的家目录文件，guest 里是 root 的
21:43:53 AUDIT stat 1001:1001 777 /home/qwer/.config
21:43:53 AUDIT stat 1001:1001 666 /home/qwer/.config/mimeapps.list
21:55:39 AUDIT KEY text/html=firefox.desktop;            (四条 key 全对)
21:55:57 guard   changed=yes removedUserApps=1            ← 用户点「设为默认」→ GLib 造副本 → 我们删掉
22:01:55 userApps=1/normalized=0 stale=userapp-Firefox-QB4VZ3.desktop Exec=/usr/local/bin/doro-firefox %u
22:01:55 AUDIT KEY text/html=userapp-Firefox-QB4VZ3.desktop;
22:01:56 AUDIT gio Default application for “text/html”: firefox.desktop   ← 指着 userapp，却解析回 firefox.desktop
```

### 42.3 三层原因（按发现顺序，全部真机复现过）

1. **归属分裂**：App（宿主进程）写进 `/home/<user>` 的文件，在 guest 里是 `root:root`、`0700/0644`。
   GIO 改默认程序 = 写临时文件 + `rename` 覆盖，卡的是**目录写权限**，失败时**静默返回 FALSE**。
   → 用户点一次「设为默认」什么都不会发生。
   同族问题已经出现过四次：`/tmp/runtime-husk`（pulseaudio 报「属于 uid 0」）、`/tmp/claude-1001`
   （EEXIST 后 ENOENT）、`mimeapps.list`、`~/.local/share/applications`。**这不是四处 bug，是一个机制缺口。**
2. **两个 desktop id 打架**：用户的点击让 GLib 为 Firefox 生成了
   `~/.local/share/applications/userapp-Firefox-<hash>.desktop` —— 那是**浏览器自己的 id**；
   我们过去把它当「隐藏副本」删掉并把 mime 改回 `firefox.desktop`。
   于是系统说「默认是 firefox.desktop」、浏览器说「我的 id 是 userapp-xxx，不是我」→ 永远不是默认。
   **删得越勤，越对不上。**
3. **最后一块拼图（未修，下一轮 3 行）**：`~/.local/share/applications/mimeinfo.cache` 没有重建。
   mimeapps 指向 `userapp-Firefox-QB4VZ3.desktop`，GIO 判它「不在候选表里」→ 回退到 `/etc/xdg/mimeapps.list`
   的值（`firefox.desktop`）→ 于是同一份配置，`mimeapps.list` 和 `gio` 给出两个答案。

### 42.4 本轮已落地（真机已装，sha `e7c...` 见 APK 记录）

- 每次会话启动的 guest 自检：`stat` 归属 + `gio mime` + 四条 key 逐条落日志；发现归属不对**就地 chown**
  （`AUDIT fixed-owner`）。日志双写 `/tmp/doro-mimeapps.log` 与外部私有目录，**adb 直接读，不必进 guest**。
- `update-desktop-database` 缺失时按 `.desktop` 自建 `mimeinfo.cache`（目前只做了系统目录）。
- `userapp-Firefox-*` **不再删除**，改为就地归一化内容（Exec 走 `doro-firefox`、有 `MimeType`、无 `NoDisplay`）。
- `doro-firefox` 补 `GIO_LAUNCHED_DESKTOP_FILE(_PID)`。

### 42.5 下一轮（与 §26 的 5 倍提速同一批，动 runtime，一次做完）

1. **把归属统一进 shim，而不是 App 逐处 chown**（PRoot `fake_id0` 的等价物）：
   `own_lookup` 的默认值从「一律 0:0」改为按路径前缀 —— `/home/<user>/**`、`/tmp/**`、`/run/user/**`
   → 会话用户；`/usr` `/etc` `/opt` 仍 `0:0`。做完之后 App 侧全部 chown/权限补丁可以删。
2. `~/.local/share/applications/mimeinfo.cache` 一并重建（3 行，先做这个就能验证 §42.3-3）。
3. 验收（必须真机，不许只看代码）：
   - Firefox 设置页亲眼从「不是默认」变「是默认」；重启容器后仍是默认；
   - 冷启动 3 次不出现 139；
   - `npm -v` / `claude --version` / `sudo -v` / 装一次 deb / 微信启动，五项全过才算过。
4. 顺带：`gnome-control-center` 的「默认应用」面板若显示两个 Firefox（`firefox.desktop` 与归一化后的 userapp），
   属于外观去重问题，记在这里，不阻塞。

### 42.6 与 §26 的关系（为什么合并）

两条都要改 loader/shim，都要真机冷启动回归，都要防 139。
分开做要跑两遍同一套回归，合并做一次到位。

## §43 远程桌面「一直等待首帧」定因：guest 不接受第二套缓冲区（2026-12-04 23:0x · PLE110 高通实测）

用户口径「会话还在本地、远程窗口一帧没变」，与 `/status` = `frameReady:false, videoFrameBytes:0, clients:1` 一致。

**第一次坏的时间点**：`LinuxHub-2.0@f1cde210`（2026-12-01 21:23）把远程呈现由
「guest 出图 → 拷贝 → 编码」改为**零拷贝**（编码器 Surface 直接当 guest 渲染目标）。
之前远程是通的：§22 表格「上屏状态」记高通 2362×1080 完整上屏、用户 2026-11-29 验收流畅秒开。
改零拷贝就必须换 buffer 环，而换环 guest 不支持——这是「这两三天才坏」的出处。

**机制**：`husk-wd/src/protocol/libdisplay_producer/display_producer.c:receive_dmabufs()` 首行
`if (ctx->buf_count > 0) return 1;`。mutter 在会话启动时已用本地 SurfaceView 那套完成 pickup，
远程 attach 时再推 BUFS_READY 被直接忽略 → daemon 永远拿不到帧。

**附带硬限制**：`logcat: dequeueBuffer: attempting to exceed the max dequeued buffer count (1)`
——编码器同一时刻只允许 1 块 in-flight。`d5bfef2f` 的「多余槽扣留不还」与此冲突，B 路线落地时要改成每次 cancel 回队列。

**结论**：A 路线（切远程重启 guest 会话）会杀掉桌面应用，不采用；走 B 路线让 `receive_dmabufs()`
支持二次 BUFS_READY + mutter 侧 `meta-backend-anland.c` 重建 CoglFramebuffer。

**排期**：与 §26（5 倍提速 / 139 缓存分组）、P0（归属统一进 shim）**同批**，一次全新初始化 + 冷启动 3 次回归、一起出厂。
App 侧同一笔账见 `LinuxHub-2.0/PENDING-2026-12-04.md` P3。

## §44 P0 路径身份统一：dirfd、chdir、fd 复用三处根因（2026-12-05 · PLE110 真机证据）

### 44.1 本轮定因

1. **相对 dirfd 曾静默落宿主**：`resolve_dirfd_rel()` 旧接口用 `None` 同时表示“宿主透传”和“不知道”，调用点缺省就把相对路径原样交给内核。现已收敛为 `Guest` / `HostPass` / `Err(EACCES)`，除明确白名单树外一律拒绝，不再裸跑。
2. **chdir 后 cwd 缓存落后一层**：`chdir("/home/qwer")` 成功后，同一进程的下一条相对 `mkdirat("child")` 仍消费旧 cwd `/home`。现于 `chdir()` / `fchdir()` 成功前后都失效路径缓存，裸 `syscall(50)` 也转进同一实现。
3. **fd 号复用命中旧 fd→路径缓存**：内部 helper 用裸 `close` 归还 fd 后，新 `open` 复用同号目录 fd，缓存仍返回上一对象的真实路径。真机表现是把 `/tmp/husk-access-probe/dangling` 解析成 `/etc/os-release/dangling`，相对 `faccessat(..., AT_SYMLINK_NOFOLLOW)` 假失败。现每次成功 `open/openat` 发布新 fd 前按 fd 号清缓存。

### 44.2 当前 loader 与门禁

当前源码 loader：

```text
a73703ab8cce1b36f78db98a94665faa3eb4b57b3eae74353ef1bcefe05c3fb3
1328640 B
```

这个 loader 保留 P0 路径身份统一，但**默认关闭 `e48863c` 那批性能缓存**
（父目录 fd、cwd、fd→路径、挂载表节流）。显式设置 `NR_PERF_CACHE=1` 才开启，
`NR_NOCACHE=1` 始终强制关闭。原因是这批缓存虽能带来约 5× stat，但与全新容器
首帧 SIGSEGV(139) 强相关，具体层尚未定位；稳定性优先，提速留到 0.0.40。

2026-12-05 重跑：

```text
make check                       PASS
loader repro ubuntu-24.04        PASS (a73703ab…)
loader repro ubuntu-26.04        PASS (384c0684…)
version                          0.0.39
App asset libld.so               a73703ab…  (已从 Husk 同步)
```

App 启动时会校验 loader 的完整 SHA-256（`HuskRuntime.LOADER_SHA256`），
`HuskHardwareAssetsTest` 也会在构建期校验 APK 源资产；防止再次出现
“版本号已更新但 APK 里还是旧 loader”。

早先 `eea5facf…` 在 App 上下文真机跑过以下证据，保留作历史基线：

```text
01-functional-matrix.sh      #checks=31 fail=0
03-containment.sh            #escapes=0
04-path-reliability.sh       #checks=15 fail=0
dirfd-probe                  #checks=41 fail=0
owner-probe (uid=1001)       #checks=21 fail=0
```

当前 `79e` 在 ADB 裸上下文重跑 `dirfd-probe` 得到 `#checks=41 fail=3`，三项均依赖 App 的 scoped-storage `/sdcard` 身份；ADB shell 没有该身份，不能把这三项算产品失败，也不能代替 App 上下文验收。必须在真实 App 会话重跑到 `fail=0`。

### 44.3 派生环境回归

```text
Babel       7.20.7 (@babel/core 7.20.12)
Node        v22.11.0
npm         10.9.0
Claude      2.1.332 (Claude Code)
```

Babel 修复采用离线 `node-babel7` 闭包，并设置：

```text
NODE_PATH=/usr/share/nodejs:/opt/node22/lib/node_modules:/usr/lib/nodejs
```

手工编译产物由 Node 执行成功，输出 `5`。Claude 在 uid=1001、`HOME=/home/qwer`、`TMPDIR=/tmp` 下：

```text
command -v claude  → /usr/local/bin/claude
claude --version    → 2.1.332 (Claude Code)
claude -p hi        → Not logged in · Please run /login
```

没有再出现 `/tmp/claude-1001` 的 `EEXIST` 或紧随其后的 `ENOENT`。Claude 二进制含内联 `svc #0`，因此使用通用 `husk-agent` 兼容启动器，不引入全局 seccomp，也不做单应用特判。

### 44.4 默认浏览器与桌面关联

已删除 Firefox 安装脚本、桌面 profile 和产品启动路径中所有强制写入 `mimeapps.list` / `firefox.desktop` 的入口。现在只安装 Firefox 程序和它自己的 `.desktop`；默认浏览器由用户和桌面环境决定。`DesktopDefaultsTest` 覆盖了“Deb 安装器只写自己的 MIME 关联、不出现 `text/html=`”这一约束。

### 44.5 当前构建状态（不发布）

App 单测与 Release 构建：

```text
./gradlew :app:testDebugUnitTest :app:assembleRelease --offline
BUILD SUCCESSFUL

package      com.linuxhub.myth
versionCode  202
versionName  Myth-Zeus
APK          1946693938 B
APK sha256   0afbd7f9de76782a4ea4aaa2c0de6d808a768c6a5533dbec385cadbfee43feb
signer       CN=Lotus AI
cert sha256  c3e84fdc41925dfedaeea114bb9e3acea7205dae45b02428d06696d1fa90fbe4
loader asset a73703ab8cce1b36f78db98a94665faa3eb4b57b3eae74353ef1bcefe05c3fb3
```

这个 APK 只是离线候选，不是发布资产。真机仍处于安全锁屏：

```text
isKeyguardShowing=true
mCurrentFocus=NotificationShade
```

因此以下最终门禁仍未执行，状态为 **NOT VERIFIED / 不发布**：

- 清数据后的全新初始化；
- 冷启动 3 次、不出现退出码 1/139；
- 真实 App 上下文 `dirfd-probe` 与 `owner-probe`；
- Babel/node/npm 自动初始化后回归；
- Claude `claude -p hi` 完全越过 `claude-1001`；
- `sudo -v`；
- 默认浏览器跨重启保持；
- 远程 H.264 首帧在全新容器再验；
- 正式 APK 覆盖安装与桌面替换。

临时 `/sdcard/husk-dev-*`、旧 APK 和 debug 初始化钩子必须在发布前清除；主源码中的临时 dev-init 已移除。尚未 commit/push，也没有替换 Release 资产。

---

## §45 2026-12-05 晚 · 结案汇总：P0 / 5× / 远程呈现链 / 默认浏览器 / 键条 / Chromium 定因

> 记录人：本机 Agent（对着 git 与真机逐条核过一遍）。这一节是**总账层面的结案**，
> 逐条细节在 LinuxHub 仓库 `PENDING-2026-12-04.md` 与本文 §42~§44。

### 已结案（各有代码位置或真机验收，FACT）

| 项 | 结论 | 依据 |
|---|---|---|
| P0 路径身份统一 | **FIXED** | `path-shim` `own_lookup()` 按路径前缀归属 + dirfd 相对路径不再落宿主树；App 侧 `chown` 0 处调用（LinuxHub `31d80e16`）；冷启动 ×3 `SIGSEGV 0`，`/tmp` 1777、`/tmp/runtime-*` 700、`mimeapps.list` 644、`/usr /etc /opt` 仍 0:0 755 |
| 全新初始化 | **PASS**（2026-12-05，用户亲自跑） | 多次从零初始化进桌面；139 未复现（首次关缓存、预热后再开三层） |
| P2 5× 提速 | **DONE** | 预热式开关：首启 `cacheFlags()=0`，`~/.cache` 与 `~/.local/share/applications` 落地后落 marker，此后每会话三层全开；`stat` 35.85→8.56 µs（4.19×），主体是挂载表节流 `NR_MNT_EVERY 128→32` |
| 默认浏览器不被顶 | **FIXED** | 根因是 P0 归属（GIO 写 mimeapps 静默失败），随 P0 一起好；`mimeinfo.cache` 归一化后不再回退 `/etc/xdg` |
| 安装器钩子 | **FIXED** | `doro-refresh-launchers.sh` 已删除；`linuxhub-deb-installer.sh` 里 `refresh-launchers` / `doro-gpu-run` / `wechat` 前缀 0 命中（LinuxHub `1e3a9d77`） |
| 远程呈现链五处 | **FIXED · 用户已验收** | `d38055eb`：stride 压紧修花屏、删等比缩放修黑边、改发轴事件修双指横滑/滚轮、码率与阈值调优修模糊、换单环修首帧 |
| 远程双鼠标 | **FIXED** | web 客户端 `canvas{cursor:none}` + 宿主下发 `localCursor`（`assets/remote/index.html` 12/217 行），页面上只留 guest 一个指针 |
| 远程鼠标卡死 | **FIXED** | 同一文件：`blur→releaseButtons()`、`lostpointercapture`/`pointercancel`/`visibilitychange` 只松按键、`pointerenter→resyncPointer()`；pointermove 挂 `document` 而非 canvas |
| 远程小窗/比例 | **FIXED** | 同 `d38055eb` + canvas `width/height:100%`，任意窗口尺寸不锁比例、不出竖条纹 |
| 远程宿主键盘输入法 | **FIXED** | 同一文件：发 `ev.code` 物理键位；中文走 `composition*` 文本通道；`paste` 送文本；隐藏输入框跟鼠标定位候选框；`blur` 自动抢回焦点 |
| 相机三份/下半绿 | **FIXED · 用户验收** | §30 |
| 桌面功能键条 | **DONE · 用户验收** | LinuxHub `05f6b997`：双指捏合呼出，自绘半透明直角板（两行常驻、`imePadding` 跟随键盘、矢量箭头、⌨ 常驻淡紫底、✕ 纯紫字符） |

### 未结案（真没做，别当已完成）

| 项 | 状态 |
|---|---|
| 视频每几秒卡一下（音视频同时） | 部分：音画已同步，周期性顿一下仍在（见 §35/§36 的软件合成链） |
| 安卓应用进抽屉 → 原生可缩放窗口 | 未做：现在仍是直接跳它自己的 Activity |
| Chromium 系（微信 4.1 / Chrome）原生适配 | **挂起 H68**：本机内核无 userns（`unshare --user` EINVAL、`--net/--pid` EPERM、`/proc/sys/user/max_user_namespaces` 不存在）→ Chromium 自研 sandbox SIGTRAP `rc=133`；`--no-sandbox` 已被证实进 argv 但无效 |
| 远程桌面切回本地桌面 | 已知限制：会话会接管显示后端，切回本地黑屏，需重开 App（发行说明必须带） |

### 一条给后来者的口径

**backdrop 玻璃在桌面（SurfaceView）上永远采不到画面**：库的玻璃画的是录制纹理，
SurfaceView 是独立 surface，不进 Compose 的 RenderNode 树。page 槽采到浅底⇒白板，
overlay 槽采到 page 的黑底⇒黑板，两条都真机试过。要真折射只能换 TextureView（掉延迟）
或系统级 blur-behind（全屏窗口被系统拒）。不要再在这上面花时间。

## §46 2026-12-06 · Electron 共用兼容层：fork/forkpty、VSCode 终端、Claude Desktop

> 细节与原始输出：`docs/design/evidence/395-electron-fork-forkpty-20261206.md`。
> Husk `b34ef45`、`9f4e33b`、`9fe2025`；LinuxHub `bcb003a6`、`d7171f54`、`d4e268fe`。均为本地提交，未 push。

### 已结案（真机 FACT）

| 项 | 结论 | 依据 |
|---|---|---|
| Electron 子进程 SIGSEGV | **FIXED** | V8 的 513 个 `MADV_DONTFORK` VMA 在一次 fork 窗口内临时 DOFORK；普通 fork 与 `forkpty` 共用同一事务。普通 fork 对照：修复 `EXIT 0`，`NR_FORK_DOFORK=0` 回 `SIGSEGV` |
| VSCode 集成终端 | **PASS** | `pty.node` 的 `forkpty@GLIBC_2.17` 走新包装；默认自动注入参数下 `processId=5683`，命令真实写出 `INTEGRATED_TERMINAL_OK`，SIGSEGV/code 11 = 0 |
| VSCode 编辑保存 | **PASS** | 默认自动注入参数下 `applied=true saved=true`，磁盘读回 `DEFAULT_EDIT_OK` |
| Claude Desktop 启动 | **PASS** | `18.35363.2`；主/子进程存活，`main.log` boot done、加载 `https://claude.ai`，真实窗口显示 `Get started` 登录入口 |
| Crashpad 误注入 | **FIXED** | `chrome_crashpad_handler` 不再被当浏览器；`unrecognized option '--no-sandbox'` 计数 0 |
| Electron Node 豁免范围 | **FIXED** | 只豁免真正 Chromium ELF；`cat/git/bwrap` 假 skip 计数 0 |
| 默认 Electron 启动 | **FIXED** | 未显式传参时自动补 `--ozone-platform=wayland`、`--disable-gpu`；显式 `--use-gl=` / `--ozone-platform=` 优先 |
| 设备身份 MAC | **FIXED** | Android 全零占位 MAC 使 VSCode 报 `Unable to retrieve mac address`；非 loopback 网卡现在返回稳定 `02:4c:48:xx:xx:xx`，修复后报错计数 0 |
| Workspace Trust 假阴性 | **RESOLVED** | 默认链路 `processId timeout` 的真因是 VSCode 首次目录信任模态框，不是 ptyHost/forkpty；确认前无 `/dev/ptmx`，官方开关跳过自动化交互后完整 PASS |
| 当前 APK | **装到真机** | sha256 `c33f2c83fe10dcbfd586fe32811e6fd87271a731e9fd6dd6a3fd83dc59a4a1ea`；loader `864e84857d…` |

### 仍未结案

- **全新初始化回归未重跑**：loader 已进 APK 资产，当前已初始化会话通过；发布前仍需从零初始化一次。
- **真实 Chrome/Chromium 专用包未验**：本轮完成的是 Electron/Chromium 共用启动、fork/pty、exec-policy 层，不能写成“Chrome 全链路完成”。
- **GPU 不是稳定路径**：默认策略自动注入 `--disable-gpu` 保底；显式 `--use-gl=` 保留实验入口，Chromium GPU 进程仍 OPEN。
- `/proc/sys/fs/inotify/max_user_watches` 在 guest 为 EACCES；VSCode/Claude 有非致命警告。
- Claude `[startup-perf] window marks: EPERM` 仍在，未阻塞窗口、登录页与使用路径。


## §47 2026-12-06 · Chromium locale 首次 access：fd 复用竞态已修，启动崩溃点已越过

> 细节与原始输出：`docs/design/evidence/396-chromium-locale-fd-race-20261206.md`。

### 已结案（真机 FACT）

| 项 | 结论 | 依据 |
|---|---|---|
| Chromium `EnsureLocaleEquals` SIGTRAP | **FIXED（启动崩溃点）** | Husk `0813937`；`NR_FAKE_ROOT=1` 下 Chromium 150 headless 连续 5/5 `RC=0`，输出 `<html><head></head><body></body></html>` |
| 根因 | **FACT** | `resolve_final()` 刚返回 fd=23 时 `fstat` 指向 `en-US.pak`；同一进程并发复用了 fd 号，父目录权限检查再用 `/proc/self/fd/23` 反查时拿到 `memfd:husk-virt`，误判 EACCES，Chromium 缓存空 locale 后 CHECK 崩溃 |
| 修复方式 | **根因修复，无 Chromium 特判** | 父目录 X 权限检查改为按规范化 guest 路径逐级 `resolve_final`，不再二次反查最终 fd 号；保留 chroot symlink 边界 |
| 权限回归 | **PASS** | `runtime-probe coverage` 的 `ACCESS_ROOT` / `ACCESS_USER` 与 rootfd 并发 close_range 回归均通过 |
| 默认 exec-policy | **PASS** | 命令未手写 `--no-sandbox`，真机 cmdline 自动出现 `--no-sandbox --ozone-platform=wayland --disable-gpu` |
| 真实 Wayland 窗口 | **PASS** | Chromium 150 进程存活，DevTools page target 存在，`adb screencap` 实际看到窗口 |
| 本地页面 JS / 中文 | **PASS** | `file:///tmp/chromium-smoke.html` 的 JS 把 title 改为 `Chromium JS OK 中文` |
| LinuxHub APK 固化与覆盖安装 | **PASS** | LinuxHub `c80b3894` 写入 loader `553be72a…`；APK `35013fcd…` 覆盖安装后运行时冻结清单为 `assets=husk-runtime-chromium-access-race-20261206` |
| 安装态 Electron 回归 | **PASS** | 新 APK/loader 上 VSCode 1.149.0 编辑保存与集成终端通过；Claude Desktop 18.35363.2 真实窗口进入 `Claude for Linux` / `Get started`，日志加载 `https://claude.ai` |

### 仍未结案

- 真实网络网页、登录态、多标签、renderer/network 长稳、输入法/剪贴板/文件选择器仍待验。
- Debian Chromium 包目前只在测试容器；尚未 vendor 进 LinuxHub 初始化资产。
- GPU 仍走 `--disable-gpu` 保底，不代表 ANGLE/硬件 GPU 已完成。
- loader 已重新打进 APK 并完成覆盖安装回归；全新初始化尚未重跑。

## §48 2026-12-06 · 0.0.40 发行：缓存转正、exec 策略统一、Chromium 系落地

### 发行

| 项 | 值 |
|---|---|
| tag | `v0.0.40`（annotated，注释主题 `Husk 0.0.40`） |
| 资产 | `husk-arm64.tar.gz` 15,849,001 B · `husk-loader-0.0.40-aarch64.tar.gz` 240,370 B · `husk-0.0.40-source.tar.gz` 142,607,640 B · `SHA256SUMS` |
| 出厂 loader | `553be72a…`（1,398,272 B），与 APK `assets/husk/arm64-v8a/libld.so` 同值 |
| 审计 | `runtime boundary` / `runtime private paths` / `pipewire plugin` / `release naming` 全 PASS（tags=40 releases=40） |
| 未重发 | rootfs —— 本版未改动它，仍用 `v0.0.39` 的 `husk-rootfs-ubuntu-24.04.tar.gz` |

### 覆盖 §44.2 的 loader 口径

§44.2 记的「当前 loader `a73703ab…`、默认关闭缓存、提速留到 0.0.40」是 2026-12-05 的快照，
已被本版取代：

- 出厂 loader `553be72a…`，三层缓存**可用且默认按分阶段启用**（宿主第一轮发 `0`，预热后发 `7`）。
- `husk-su` 重编以去掉宿主路径字符串（`--remap-path-prefix=$HOME=/build/home`）：入口、段对齐
  （`p_align=0x10000`）、字节数与旧二进制逐段一致，只有 panic location 从 `/Users/…` 变成
  `/build/home/…`；包体因此通过 `audit-runtime-private-paths.sh`。

### 仍未结案

- 门禁 A 整套没有在 0.0.40 树上重跑（跑的是 §0.3 那几条线）。
- Chromium 系的真实网络、登录态、多标签、长稳、输入法/剪贴板仍待验；GPU 仍走 `--disable-gpu`。

## §49 2026-12-06 · 天玑 RMX3357 回归复测：缓存 1.76×，5.1× 未复现

### 环境（FACT）

| 项 | 值 |
|---|---|
| 设备 | `UKHMMB8PYTGECMNV` RMX3357 / MT6893 / Mali-G77 MC9 / Android 13 / 4K 页 |
| 包 | `com.linuxhub.myth` 202 / Myth-Zeus（debug 同包名覆盖安装，容器数据未丢） |
| guest | Ubuntu 24.04 rootfs，全新初始化（`username=qwer`、`gpuProfile=mediatek`，08:36–08:40） |
| loader | `553be72a…`（1,398,272 B，与 0.0.40 出厂同值） |
| guest 执行通道 | `content call … --method execute`（封装 `/tmp/gexec.sh`）；该通道不含 `DISPLAY`/`WAYLAND_DISPLAY` |

### 冷启动 3 次（FACT）

| # | `gnome-shell` | 用时 | 139 |
|---|---|---|---|
| 1 | 2 | 14 s | 0 |
| 2 | 3 | 13 s | 0 |
| 3 | 2 | 14 s | 0 |

截屏正常：GNOME 46、中文、Dock、桌面图标、Husk 壁纸。会话内 `NR_PERF_CACHE=7`、无
`husk-cache-flags.txt`，走的是宿主预热路径而不是调试覆盖。

### 缓存复测（`stat` × 20,000，3 轮取最小，FACT）

- 桌面 force-stop 后：`NR_PERF_CACHE=0` → **23.63 µs**（25.57 / 23.90 / 23.63）
- `NR_PERF_CACHE=7` → **13.39 µs**（16.38 / 13.39 / 13.47）= **1.76×**
- 逐层（桌面开着，绝对值偏高、层次有效）：`0`→28.84、`1`→15.76、`2`→15.63、`4`→16.46、`7`→15.99 µs
- 桌面开着时的独立确认跑（本文档写作时复跑）：`0`→26.22、`7`→**15.92 µs（1.65×）**，`getpid` 0.26 µs
- `strace -c`（×2,000）：每条 `stat` 从 **≈27 条 syscall 降到 ≈16 条**；每个路径组件
  `readlinkat(fd,"run")=-1 EINVAL` + `openat(O_PATH|O_NOFOLLOW|O_DIRECTORY)`，另有每条
  `stat` 的 `gettid×2 + dup + fcntl + close×3`

**UNKNOWN（未结案）**：2026-12-03 记在同机的 19.13 → 3.77 µs（5.1×）本轮未复现；两轮无缓存
基数也不同（19.13 对 23.63 µs），说明测量环境本身有漂移，不能只归因于 loader 版本
（`59773c63` → `553be72a…`）。已观察到的可疑点：每个进程仍在写 rootfs 的
`tmp/.nr-ident/<pid>`；`NR_SIGSYS_LOG` 指向 rootfs `tmp/nr-sigsys.log`；
`/run/husk/mounts` 不存在（挂载表节流可能每次重试）。

### 其余回归（FACT，本容器）

| 项 | 结果 |
|---|---|
| `/sdcard` 词法折叠 | `mkdir -p …/fold2/sub` rc=0 且目录真的存在；`cd ..` 两级正常；`stat …/sub/..` 成功；`readlink -f …/./fold2/../fold2` 正常；`mkdir -p /sdcard/../../system/hack2` 仍 **EACCES**（安全性质未破） |
| `env -i` | `env -i NR_ROOTFS=… NR_LD=… NR_LIBRARY_PATH=… /bin/sh -c 'echo ok'` → 存活，rc=0 |
| Claude Code CLI | `claude --version` → `2.1.332 (Claude Code)` |
| Firefox | `/opt/firefox/firefox` 5872 B 启动器 → `Mozilla Firefox 161.0` |
| 默认浏览器 | `xdg-settings get default-web-browser` → `firefox.desktop`；来源是镜像级 `/etc/xdg/mimeapps.list`（`root:root 644`）里的 `text/html=firefox.desktop`，不是每次启动被 App 重写的用户文件 |
| P0 权限收尾 | `~/.config/mimeapps.list` 为 `qwer:qwer 644`（不再是 App 侧补丁留下的 `666`） |

### 未验证（NOT VERIFIED，写清楚不留白）

- **Chromium / VSCode / Claude Desktop 起窗未在本容器重跑**：本容器 `/opt` 只有
  `claude-code` / `firefox` / `node22`，Electron 系来自独立应用仓库（「更多应用」），这次没装。
  §47 的结论仍以当时 PLE110 测试容器为准，不并入本次回归。
- 门禁 A 整套未在 0.0.40 树上重跑。

## §50 2026-12-06 · 「5× 去哪了」第一条实锤：`stat` 快路 2026-12-05 起只对 `lstat` 开

### FACT

1. **代码**：`runtime/crates/path-shim/src/lib.rs` 的 `stat_like_inner()` 里，父目录缓存快路
   （一条 `fstatat`、不再逐段走）的进入条件是
   `if nofollow && n > 1 && cut > 0 && cut < n && cache_on(CACHE_BIT_PFD)`，
   `nofollow = flags & AT_SYMLINK_NOFOLLOW != 0`。注释写明这是 2026-12-05 为修 LibreOffice
   `soffice` 自定位（`[ -h /usr/bin/soffice ]` 全线返假）而加的收窄。
2. **后果**：Python `os.stat()` 走 follow（`flags=0`），**永远不进这条快路**；`os.lstat()` 才进。
3. **实测（同一次跑，cache=7，桌面开着）**：`stat` 17.58 µs、`lstat` 8.37 µs —— follow 路径贵
   2.1×；cache=0 时 35.41 / 26.37 µs。
4. **实测 syscall 账**：`strace -c` 200 次 `lstat` → `gettid` 540、`openat` 434、`readlinkat` 448
   （415 条 `EINVAL`）、`close` 502、`fstat` 403、`fcntl` 352、`newfstatat` 248
   ⇒ **≈14.6 条/次**，其中 `readlinkat` 2.2 条/次，说明**即使 lstat 也在逐段走**，父目录快路
   并没有稳定命中（单槽 pdc 的键/命中条件是下一个要查的点）。
5. **时间线**：3.77 µs 那组测于 2026-12-03（loader `59773c63`，1,328,640 B）；出厂 `553be72a…`
   是 1,398,272 B（**+69,632 B**），且包含 12-05 的快路收窄。

### INFERENCE（未验证，不当结论用）

5× 的主要来源是「挂载表节流 + 父目录 fd 快路」；0.0.40 把快路在 follow 路径上关掉后，`os.stat()`
（也就是绝大多数程序读文件的方式）退化成逐段 `readlinkat + openat`，只剩 1.76×。3.77 → 8.37
剩下的一大截，方向是「pdc 单槽为什么没命中」与「每条 stat 的 `gettid×2 + dup + fcntl + close×3`」。

### 下一步（待做）

1. 用 `git stash`/旧 tag 编一份 **12-03 那版 loader**，同机同 harness A/B，确认差异是代码而不是环境。
2. 给 `pdc_get/pdc_put` 加计数（命中/未命中/键不匹配），看 2.2 条 `readlinkat` 从哪来。
3. 若快路能对 follow 安全地开（键改成「父目录解析后句柄 + 最后一段」并校验 symlink），
   再评估 LibreOffice 回归；不行就只在 `lstat` 上留 5×，`stat` 认 1.76×。

## §51 2026-12-06 · 静态 ELF 盲区：ChatGPT 桌面端起不来（通用规则已落地，待新包验收）

### 现象（USER_STATED + FACT）

PLE110（SM8735 / Android 16 / `com.linuxhub.myth` 202）上 ChatGPT 桌面端
（`chatgpt` 26.1201.41126，Electron）点开就半屏 + 错误框，终端里是
`early-bootstrap-*.js` 的 `bootstrap-import-main` 栈。用户已带 `--no-sandbox`：
不带是 SIGTRAP，带了仍然失败——所以不是沙箱问题。

### 根因（FACT，strace + readelf）

```
$ readelf -d /usr/lib/chatgpt/resources/codex
There is no dynamic section in this file.          ← 静态链接，287,913,376 B
$ strace -f /usr/lib/chatgpt/resources/codex --version
mkdirat(AT_FDCWD, "/home/husk/.codex", 0777) = -1 ENOENT
mkdirat(AT_FDCWD, "/home/husk",        0777) = -1 ENOENT
mkdirat(AT_FDCWD, "/home",             0777) = -1 EROFS     ← Android 的 / 只读
```

codex 的 app-server 是 ChatGPT 启动必备的 stdio 子进程，它的 sqlite 状态初始化落在
`$HOME/.codex` 上；路径没有翻译（静态程序里没有我们的代码），于是 EROFS →
`Codex app-server process closed (code=1)` → `Desktop bootstrap failed to start the main app`。

### 修法（通用规则，无应用特判）

1. `execpolicy::static_elf()`：ELF64 LE + 程序头无 `PT_INTERP` ⇒ 静态；读失败或格式不认识一律
   fail-open 返回 false。
2. `ExecEnv::prepare(envp, static_target)`：命中静态时把 `HOME` / `CODEX_HOME` /
   `XDG_CONFIG_HOME` / `XDG_DATA_HOME` / `XDG_CACHE_HOME` / `XDG_STATE_HOME` / `TMPDIR` / `PWD`
   里**绝对 guest 路径**的值加上 `$NR_ROOTFS` 前缀；已经是真实路径的跳过。动态程序 envp 不动。
3. 记账：`static-elf|real-paths|<path>` → `tmp/nr-execpolicy.log`；`NR_EXEC_POLICY_OFF=1` 可整层关。
4. 调用点从 `ExecEnv::prepare` 之前挪到 `abs_guest()` 之后，这样才拿得到 exec 目标路径。

### 验证

- **手工口径已通（FACT）**：`HOME=<rootfs 真实路径>` 启动后 `codex-cli 0.174.0-alpha.17` rc=0，
  警告消失；整端到端 `setsid` 启动后 9 个进程、`window main frame finished`、
  `AppServerConnection` 真实路由 `account/read` / `config/read` / `getAuthStatus`，无
  `bootstrap failed`、无 EROFS。
- **新 loader（`a1219915…`）编译通过**，APK 已重打（`app-release.apk`），
  **规则本身在新包上的真机验证 = NOT VERIFIED**（等覆盖安装后复跑上面两条）。

### 边界（写清楚）

- 静态程序硬编码 `/usr/lib/…` 这类绝对路径时，这条规则救不了；只能靠它自己的配置项
  （ChatGPT 正好有 `CODEX_HOME`）或换动态版本。
- Android 侧直接 exec、完全不经过加载器的进程，不在覆盖范围内（没有拦截点）。
- 不做 seccomp/SIGSYS 或 ptrace 拦截：项目硬约束禁止把 syscall 拦截当常规执行路径。

### §51 补记：第二个独立原因——Chromium 系识别漏了结构特征

修好静态 ELF 之后 ChatGPT 仍然起不来，是**另一个**原因（FACT）：

```
$ /usr/lib/chatgpt/ChatGPT          # 不带 --no-sandbox
FATAL:content/browser/zygote_host/zygote_host_impl_linux.cc:144] No usable sandbox! …
Trace/breakpoint trap                rc=133
$ grep chatgpt tmp/nr-execpolicy.log
（只有 static-elf 行，没有任何 inject|chromium 行）
```

`chromium_like()` 原来只有两条判定：名字表（`chrome`/`chromium`/`electron`/`brave`/`edge`…）和
同目录 `chrome-sandbox`。`/usr/lib/chatgpt/ChatGPT` **两条都不满足**（名字不在表里、目录里没有
`chrome-sandbox`），于是点图标启动时没人补 `--no-sandbox` → SIGTRAP。

补第三条（结构特征，不是加白名单名字）：同目录存在 `chrome_100_percent.pak` 或
`resources/app.asar`，且目标本身是 ELF ⇒ Chromium 系。这两个文件是 Chromium / Electron 打包
必然带的产物，能覆盖"没有 chrome-sandbox 的打包方式"，脚本仍被 `is_elf` 挡住（fail-open，
`skip|chromium|pak-but-not-elf`）。

真机验证（PLE110，正常启动方式：不加 `--no-sandbox`、不加 `HOME`）：

| 项 | 结果 |
|---|---|
| 注入 | `inject|chromium|--no-sandbox,--in-process-gpu,--password-store=basic,--ozone-platform=wayland,--disable-gpu|/usr/lib/chatgpt/ChatGPT` |
| 静态规则 | `static-elf|real-paths|/usr/lib/chatgpt/resources/codex` |
| 运行 | 7 个进程常驻，无 `No usable sandbox`、无 `Trace/breakpoint`、无 `bootstrap failed` |

出厂口径：loader `6ab9206b…`；LinuxHub 的 `LOADER_SHA256` 已同步更新（**这一条是关键：
loader 哈希写死在 APK 里，只换 assets 不改常量，应用会认为"已装好"而继续跑旧 loader**）。

## §52 2026-12-06 · v0.0.40 资产刷新（版本号不变，commit `b140b49`）

用户要求「把这两条通用规则推上 0.0.40，不改版本号」。做法：重打二进制资产并覆盖同名 release 资产。

| 资产 | 大小 | sha256 | 说明 |
|---|---:|---|---|
| `husk-arm64.tar.gz` | 15,851,920 | `4f02fedb de5a14f1…` | 由 `make dist` 重打，内含 loader `6ab9206b…` |
| `husk-loader-0.0.40-aarch64.tar.gz` | 241,990 | `749a0337 ce199739…` | 结构不变（RUNTIME-IDENTITY / INSTALL.txt / libld.so / SHA256SUMS），INSTALL.txt 追加两节 |
| `husk-0.0.40-source.tar.gz` | 142,607,640 | `57ea72bc…`（未变） | 仍对应 tag 提交 `3c5161f`；两条改动的源码在 `main@b140b49` |

`RUNTIME-IDENTITY` 由 `make dist` 重新生成：`commit=b140b493e835 / version=0.0.40 /
loader_sha256=6ab9206b…`。release 正文追加了「2026-12-06 资产刷新」说明。

**LinuxHub 侧同步（关键，别再踩）**：`HuskRuntime.kt` 的 `LOADER_SHA256` 必须跟 loader 一起改。
它写死在 APK 里，`ensureInstalled()` 只比较「设备上的文件 hash == 这个常量」，只换 assets 不改常量
= 应用认为已装好、继续跑旧 loader（这次就是这么绕了一圈）。本次已改
`553be72a… → a1219915… → 6ab9206b…`，`ASSET_REVISION` 同步改为
`husk-runtime-static-elf-and-pak-marker-20261206`。

**初始化会话**：`ensureInstalled()` 在每次会话/初始化开始时跑，按 `LOADER_SHA256` 决定是否从
assets 重新解包，因此全新初始化拿到的就是 `6ab9206b…`（INFERENCE，来自代码路径；下一次
全新初始化时按 §49 的方式复验一条 `static-elf|real-paths|<path>` 即可闭环）。

## §53 2026-12-06 · v0.0.40 资产修订 r2：源码/二进制/loader/LinuxHub 四者同源 + CI 转绿

### 起因
外部审计（H-02）指出：release 的 `husk-0.0.40-source.tar.gz` 对应 tag `3c5161f`，而运行时资产是
`b140b49` 重打的 —— 同一个版本号出现两种源码。这一条成立，是我 §52 明确记过"未重打"的欠账，
不是审计误判。

### 做了什么（全部在 `c14fe23`）

| 资产 | SHA-256 | 说明 |
|---|---|---|
| `husk-arm64.tar.gz` | `2dbde37b…` | `make dist` 重打，`RUNTIME-IDENTITY` 记 `commit=c14fe23` |
| `husk-loader-0.0.40-aarch64.tar.gz` | `2173825d…` | loader `b95577d8…`，INSTALL.txt 追加 r2 段 |
| `husk-0.0.40-source-c14fe23.tar.gz` | `5b9664c7…` | `git archive` 于 `c14fe23`，前缀带提交号 |
| `SHA256SUMS` | — | 三条齐 |

旧的 `husk-0.0.40-source.tar.gz`（`3c5161f`）**已删除**，不留"同名不同源"的资产。

### 本轮代码改动（`c14fe23`）
1. **静态 ELF 注入 CA 变量**（`ExecEnv::prepare`）：`SSL_CERT_FILE` / `SSL_CERT_DIR` /
   `CODEX_CA_CERTIFICATE` / `REQUESTS_CA_BUNDLE` / `CURL_CA_BUNDLE` → `$NR_ROOTFS/etc/ssl/certs`。
   根因：静态链接的 rustls 在 Android 上找不到信任锚，**每个** HTTPS 请求都以
   `error sending request` 失败，上层表现是「重连中 / waiting for network」。
   实测（PLE110 / SM8735 / Android 16）：补前必挂，补后同一份 codex 二进制回 `OK`（tokens 922）。
2. **早退修正**：`sr_n > 0` 或 `ca_n > 0` 时不再走「无 GPU 槽位 + 无 PROPAGATE → no_augment」的短路。
   旧代码下，没有 GPU 槽位的机器上静态 ELF 的真实路径视图会被静默丢掉。
3. **rustfmt 归零**：`execpolicy.rs` / `lib.rs` 两处换行，CI 格式门禁从红转绿。

### CI
`c14fe23` 的 CI：**success**（Run 47596467816）。上一提交 `0006087` 是 failure（rustfmt）。

### 外部审计里我核过的结论（供以后引用，别再重复判）
- **成立**：H-02 资产错位（本条）、门禁 A 的 38/0 属于 0.0.39 树（`README:346` 自带标注）、
  Chromium 用 `--disable-gpu`、16K 页未验证、`lib.rs` 约 2 万行。
- **过期**：「静态 ELF 真机验收未完成」——2026-12-06 已在 PLE110 通过（真实路径视图 + CA）。
  审计看不到这一层是因为它只读公开仓库，没在真机上跑。
- **无证据**：「`execl/execle/execvp` 未完整覆盖」。`execvp`/`execvpe` 有实现
  （`lib.rs:12260/12311`）；`execl`/`execle` 确实没有独立实现，但 glibc 内部走的是 libc 补丁那条路。
  要判它就得分清"符号没 hook"和"调用走不到"，现在这条是猜，不是证据。

### 未做（明确记录）
- 0.0.40 的完整设备门禁（`14-gate-a-acceptance.sh` 全量）**尚未重跑**，README 里的 38/0 仍是 0.0.39 证据。
- `path-shim` 并发/符号链接竞争的定向压力测试未做。
- 16K / 64K 页真机未验证（手里没有对应设备）。

## §54 2026-12-06 · 静态 ELF 边界补测（RMX3357 / 天玑 / Android 13，loader `b95577d8`）

审计把「静态 ELF」列为 P1 未结项。本轮不再靠推断，做了一个**可判定**的探针：
guest 内 `gcc -static` 的 glibc 静态程序会 `Bad system call`，改用 NDK bionic 静态程序
（`aarch64-linux-android24-clang -static`，`readelf -l` 无 `INTERP`）当探针，逐项验：

| # | 场景 | 期望 | 实测 |
|---|---|---|---|
| 1 | 直接跑静态 ELF | 5 个 CA 变量齐全、文件可读 | **PASS**：`SSL_CERT_FILE`/`SSL_CERT_DIR`/`CODEX_CA_CERTIFICATE`/`REQUESTS_CA_BUNDLE`/`CURL_CA_BUNDLE` 全部指向 `$NR_ROOTFS/etc/ssl/certs/…`，`fopen` 读到 64 B，`opendir` OK |
| 2 | `env -i`（空环境） | 仍然注入 | **PASS**：5 个变量照样在 —— 说明注入读的是加载器自己的状态，不依赖子进程 envp |
| 3 | 用户显式指定 `SSL_CERT_FILE=/nonexistent` | 用户的值优先 | **PASS**：打印 `/nonexistent`，其余仍注入（与 `STATIC_REAL` 同一套"用户优先"语义） |
| 4 | 反向：动态程序不该看到 | 0 条泄漏 | **PASS**：`env \| grep -c '^SSL_CERT\|^CODEX_CA'` = `0` |
| 5 | `HOME` / `PWD` / `TMPDIR` 真实路径视图 | 前缀为 `$NR_ROOTFS` | **PASS**：`PWD=$NR_ROOTFS/home/qwer`、`TMPDIR=$NR_ROOTFS/tmp` |

### 顺带挖出的第 6 条边界（此前只知道"静态 ELF 不翻译路径"）

**glibc 静态程序在 Android 上直接被 seccomp 打死，`-static` 和 `-static-pie` 都一样：**

```
$ ~/statca ; echo $?     → Bad system call / rc=159   (128+31 = SIGSYS)
$ ~/statca_pie ; echo $? → Bad system call
$ ~/statca2 (bionic) ; echo $? → 0，正常打印
```

- **FACT**：`rc=159` 是 `SECCOMP_RET_KILL_PROCESS`，不是段错误，也不是路径问题。
- **INFERENCE**：ChatGPT 自带的那个 287 MB `codex` 能跑，是因为它不是 glibc 静态
  （Rust/musl 路线，启动 syscall 在 Android 白名单里）。
- **结论**：execpolicy 能修静态 ELF 的**路径和证书**，修不了**seccomp**。
  所以"静态 ELF 支持"这句话必须限定成「musl/Rust 类静态 ELF 可用；glibc 静态在 Android 上不可用」，
  否则会有人拿 `gcc -static` 的二进制来试，然后以为是 Husk 的锅。

### 仍未结
- 具体是哪个 syscall 被 seccomp 杀（要找就得对静态二进制做 syscall 侧信道，
  不能上 ptrace —— 项目硬约束）。当前只知道它发生在 glibc 启动早期。
- 没验证：rootfs 缺 `ca-certificates` 时（`SSL_CERT_FILE` 指向不存在的文件）报什么错。
  预期是 TLS 报"找不到信任锚"，而不是回落到系统库——**UNKNOWN，未测**。

## §55 2026-12-06 · §54 两条未结的收口：seccomp 黑名单查清 + CA 注入改成"探到才补"

### 一、到底是哪些 syscall 被 Android seccomp 拦（不用 ptrace 也查得出）

做法：写一个 bionic 静态探针（`aarch64-linux-android24-clang -static`，自身能跑），
每个 syscall 单开一个 `fork()` 子进程去 `syscall(n, -1, 0,0,0,0,0)`，父进程 `waitpid`
看子进程是 `SIGSYS(31)` 还是正常返回。谁死谁被拦，一次跑完，全程零 ptrace。

RMX3357 / Android 13 / 天玑 实测（loader `b95577d8`）：

| syscall | 号 | 结果 |
|---|---|---|
| `rseq` | 293 | **SIGSYS** |
| `set_robust_list` | 99 | **SIGSYS** |
| `get_robust_list` | 100 | **SIGSYS** |
| `open_by_handle_at` | 265 | **SIGSYS** |
| `kcmp` | 272 | **SIGSYS** |
| `clone3` | 435 | **SIGSYS** |
| `futex_waitv` | 449 | **SIGSYS** |
| `io_uring_setup` | 425 | **SIGSYS** |
| `getrandom` / `statx` / `membarrier` / `perf_event_open` / `bpf` / `userfaultfd` / `pidfd_open` / `set_tid_address` / `prlimit64` / `brk` / `mmap` / `clock_gettime` | — | 放行 |

**结论**：glibc 启动早期必调 `rseq` + `set_robust_list` → 静态 glibc 必死（`rc=159`）。
`GLIBC_TUNABLES=glibc.pthread.rseq=0` 试过，仍死（实测）。
动态程序没事，是因为 `libc.so.6` 补丁在 libc 内部就把这两个调用绕过了 —— 静态程序没有那层补丁，
而 seccomp 是内核态，execpolicy 够不着。

→ **"静态 ELF 支持"的准确表述**：musl/Rust 类静态 ELF 可用；`gcc -static` 的 glibc 静态在
Android app seccomp 下不可用，且**无解**（除非改二进制本身）。

### 二、rootfs 没装 `ca-certificates` 时怎么办 —— 从"未知"改成"结构性不存在"

不再去猜"报什么错"，直接把注入改成**先探再补**：

```rust
// ca_bundle_present(): openat($NR_ROOTFS/etc/ssl/certs/ca-certificates.crt, O_RDONLY)
// 打不开 → 一个 CA 变量都不注入，让程序自己走默认信任库
```

真机验证（临时把 rootfs 的 `ca-certificates.crt` 移走再跑，随后立刻恢复）：

| 场景 | 实测 |
|---|---|
| A 证书存在 | 5 个变量全部注入，`fopen`/`opendir` 都 OK |
| B 证书被移走 | 5 个变量**全部 unset**（一个都不注入） |
| C 恢复后 | 注入回来 |
| D 文件完好 | `182140 B`，未被破坏 |

意义：以前"缺证书 → 指向一个坏路径 → 报一个谁也看不懂的 TLS 错"这条路，现在**不存在了**。
代价：每次静态 exec 多一次 `openat`（约 2–3 µs，只在静态目标上）。

### 三、产物
- loader `32152529…`（含 `ca_bundle_present` 探针）
- LinuxHub `LOADER_SHA256` / `ASSET_REVISION` 同步（`husk-runtime-static-elf-ca-guard-20261206`）
- APK 已装到 RMX3357 并复验上面 A/B/C/D 四项

## §56 2026-12-06 · 外部对照（Meapri/android-on-linux，ALR）：路径层几乎不该花钱（**已记录，未开工**）

> 用户要求「先记一下，后续再做」。本节只记录**可执行的结论**，不代表任何代码已改。
> 来源：`github.com/Meapri/android-on-linux`（MIT）的 `README.md`、`runtime/alr/README.md`、
> `docs/architecture.md`、`docs/alr-execution-backend-spec.md`、`docs/PERFORMANCE.md`（2026-12-06 拉取）。

### 56.1 它的引擎（FACT，读文档）

- `execve(<rootfs>/lib/ld-linux-aarch64.so.1 --preload libalr_preload.so <prog>)`：内核执行 guest，**不做 in-process 映射**。
- 路径虚拟化 = glibc `LD_PRELOAD` 的**字符串前缀重写**，不逐段解析、不 readlinkat 探测。
- ptrace 只救 `SIGSYS`（`set_robust_list` 这类 zygote 必杀号），**路径 syscall 永不进 ptrace**；
  验收每次打印 `path_traps=0 syscall_stops=0` 当不变量。

### 56.2 为什么快：99.7% 的路径调用不用干活（FACT，他们的 M8）

`git status` 1 万文件，路径调用 **9,912 次**：直接放行 **9,886（99.7%，相对路径，首字节检查即返回）**、
真正重写 **26（0.26%）**；路径层总成本 **≈40 µs**，占该次 49 ms 的 **0.08%**。

他们的端到端数字（同机同版本对照，warmup 丢弃、取中位数并给 `[min-max]`）：

| 工作负载 | native | ALR | proot-distro |
|---|---|---|---|
| `git status` 10k 文件 | 33 ms | **36 ms** | 930 ms（25.8×） |
| `/bin/true` 启动 ×9 | 24 ms | **28 ms** | 304 ms（10.9×） |
| `npm ci` 105 包 | — | **2.0 s** | 6.3 s（3.12×） |

注意他们的自曝：exec 吞吐在同机同二进制上会在 **330 ↔ 707 /s** 之间飘（刚装完 96 个包时最慢）。
**设备状态对 exec 类测量影响极大，我们以后测必须记录设备状态。**

### 56.3 我们的账（FACT，§50 实测）与差距定位

每次 `stat` ≈ **14.6 条 syscall**：`gettid` 2.7 / `openat` 2.2 / `readlinkat` **2.2**（448 次里 415 条 EINVAL）/
`close` 2.5 / `fstat` 2.0 / `fcntl` 1.8。**每个路径组件都是「先 readlinkat 探软链 → 再 openat 拿 fd」。**

→ 结论（INFERENCE）：5× 丢掉的原因**不是缓存命中率，是解析模型**。缓存是在逐段解析外面加了一层记忆，
解析本身一条没少。ALR 的模型是「绝大多数路径根本不解析」。

### 56.4 可落地的四条（按性价比，尚未动工）

1. **相对路径快路**：`path[0] != '/'` 且不含 `..` 且 dirfd 在 guest 树内 → 直接 `fstatat(dirfd, path)` 一次。
   目标：每条 stat 从 14.6 条 syscall 降到 2–3 条。
2. **砍掉 readlinkat 探测**：用 `fstatat(AT_SYMLINK_NOFOLLOW)` 的 `st_mode` 判 `S_IFLNK`，别先 readlinkat。
3. **绝对路径：前缀重写 + 单次内核解析**，配「该子树无绝对软链」的负缓存（键=目录 inode/generation），
   命中才走，未命中回落逐段。
4. **KPI 换成端到端**：`git status` 10k、`/bin/true` 启动、`npm ci`。我们目前只有 µs/stat，
   既不能对外比较，也反映不了用户体感。

### 56.5 不能照抄的一条（安全边界）

ALR 的 spec 明写 `Host symlinks are not resolved during lexical translation`，并把
`unsupported host symlink escapes` 列为**已知限制不修**。我们 2026-12-05 在 `b836369` 里
**顺手把这条堵了**（绝对目标软链不再被内核按宿主根解析）。直接抄 = 重新打开
`/home/<u>/x -> /etc/passwd` 这条路。折中即 56.4-3 的负缓存。

### 56.6 两个顺带确认的地雷（跟我们下一步强相关）

1. **Ubuntu 26.04 默认 coreutils 换成 uutils（Rust），发裸 `svc`，`LD_PRELOAD` 看不到**——ALR 判「原理上不支持」。
   对我们更难受：`ls`/`cp`/`mv`/`mkdir` 全绕路径层。**若升 26.04，必须保留 GNU coreutils。**
2. **静态 musl（如 `codex`）在 ALR 上「能跑但无路径虚拟化」**——与 §51 我们独立撞到的是同一堵墙。
   两家各自确认：静态 ELF 只保路径与证书，不保语义。

### 56.7 不抄的部分

它的 GPU 是「app 内 bionic 合成器 + GLES 命令环 + AHB 零拷贝」= B 类方案，跑不了 GNOME/KWin；
我们固定走 A 类（合成器在 guest）。其 PERFORMANCE 也自标「GPU 数字来自旧引擎，新引擎未重测」——
这条纪律值得抄：**引擎换了，旧数字作废。**

### 56.8 开工前的唯一前置测量

**guest 内路径调用的绝对/相对比例**。相对占大头 → 收益在 1、2 条；绝对占大头（桌面/Electron 大量
`/usr/lib/…`、`/proc/…`，很可能远高于 0.26%）→ 大头在 3 条。加个计数器开关，跑一次
`git status` + 一次冷启动桌面即可出数。

**状态：NOT STARTED（用户要求后续再做）。**

---

## §57 2026-12-06 · 第二个桌面（KDE / verse）的决策记录（**已定方向，未开工**）

> 用户已拍板：**要 A —— 真 Plasma 会话，吃它的面板和动效**，不接受「KDE 应用挂 GNOME」或
> 「Plasma 挂 mutter」这类近似物。

### 57.1 上游现状（FACT，2026-12-06 拉 `SuperTurtleDev/anland`）

```
producers/kde/anland_backend/src/backends/anland/     ← KWin 后端源码（~20 文件）
   anland_backend.cpp 60KB / anland_egl_backend.cpp 25KB / anland_output.cpp
   anland_input.cpp / anland_text_input.cpp / anland_color.cpp / anland_hdr_gain.h …
producers/kde/{ubuntu2604_v5,Debian13_v5,Fedora43/44/45_v5,Arch_v5}/
   kwin.patch(6–8KB, 只改 itemrenderer_opengl.cpp + pointer_input.h) / xwayland.patch
   build.sh（apt-get source kwin → 打补丁 → 出同名 .deb）/ startup.sh
```

- `kwin_wayland` **直接就是顶层合成器**（`--anland`），没有 weston、没有嵌套 kwin。
- 合成**始终走 EGL**（上游注释：`Anland always composites client dmabufs through EGL`）→ 动效就在这条链上。
- 启动契约：`ANLAND_SOCKET`、`ANLAND=1`、`ANLAND_DRM_DEVICE=/dev/dri/renderD128`、
  `ANLAND_SKIP_IMPLICIT_SYNC_WAIT=1`、`QT_QPA_PLATFORM=wayland`、`XDG_CURRENT_DESKTOP=KDE`（**漏了 portal 会回落 gtk → 崩 + 挂 120 s + 黑屏**）、`GALLIUM_DRIVER`/`FD_FORCE_KGSL`（高通）。

### 57.2 真卡点：Ubuntu 变体只有 26.04

补丁写死在 KWin **6.x** API（Debian13/Fedora44-45/Arch 全是 Plasma 6），我们 `HuskRuntime.kt:227`
是 `check(release == "2.39")` → 只能 24.04（Plasma 5.27 / KWin 5.27）。所以：

| 路线 | 代价 | 判断 |
|---|---|---|
| **升 26.04 + 重做 libc 补丁（推荐）** | 一次性补丁点移植；两个桌面都回到上游（上游同时有 `gnome/Ubuntu2604_v5`） | 正上游，KWin 升级不用管 |
| 24.04 backport KWin 6 后端到 5.27 | 持续维护私有补丁 | 不推荐，等于再造一次 mutter 私有补丁 |

叠加 §56.6-1：**26.04 的 uutils coreutils 必须先换回 GNU coreutils**，否则基础命令绕过路径层。

### 57.3 验收顺序（不许跳）

1. kwin 的 **EGL 后端**能起来（1.2 天玑版就是死在这：`Backend=OpenGL` 时
   `ZINK: vkGetCalibratedTimestampsEXT failed` → 全黑，最后只能关合成器退 QPainter）。当前 mesa 27.0-devel
   比当时新，必须重测，不能拿旧结论当定论。
2. plasmashell + 任务栏 + 开始菜单出来。
3. 动效真生效（窗口晃动/魔灯拖一次）。
4. 再谈 App 侧 flavor。

GPU 两条线分开配：高通 `GALLIUM_DRIVER=kgsl` / `FD_FORCE_KGSL=1`（上游默认）；
**天玑 PanVK+kbase 上游没给 KDE 配方，要自己填。**

### 57.4 工程放置（与 §57 系列的第 1 问对应）

- **一个仓库，不做两个长期分支**（理由：`LOADER_SHA256`/`LIBC_PATCHED_SHA256`/`ASSET_REVISION` 三常量必须同源，
  分叉必腐；镜像不进 git，`.git` 仅 318 MB，多一张镜像不撑爆仓库）。
- App 侧：Gradle flavor `myth` / `verse`（两个 applicationId）+ 抽 `DesktopProfile`
  （现在 GNOME 硬编码 28 文件 201 处：`SYSTEM_IMAGE_ASSET` 单常量、`GnomeDesktopCompatibility.kt`、session 脚本里的 `gnome-shell`）。
- 呈现侧：`husk-wd/src/protocol/producers/kde/`，与 `producers/gnome/` 平行。
- 运行时侧：Husk 不动（KDE 与 GNOME 对 loader 无差别）。

**状态：NOT STARTED。**
