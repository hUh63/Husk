# 基准

> **口径（2026-11-28 核对）**：2026-11-24 五轮轮转数据和三份原始日志都采于 LinuxHub 2.0 的
> Husk 运行时 `com.linuxhub.myth.husk`：同一台手机、同一份 rootfs、同一个 App 沙箱，
> 唯一变量是路径层。
> Husk 在装载时改写 GOT，PRoot 在每次路径 syscall 上 `ptrace`。复现时使用
> `PKG=com.linuxhub.myth.husk`，rootfs 为 `files/linux/distributions/<发行版>/rootfs`。

一台设备、一份 rootfs、三个运行器，只换运行器。下面每个数字都是同一台手机上 5 轮的
中位数。

## 测了什么

| 项 | 值 |
|---|---|
| 设备（参考） | 一台 arm64 手机：Android 13（SDK 33）、kernel 4.19.191、4 KiB 页；型号与 SoC 见 `docs/STATUS.md` |
| 沙箱 | `untrusted_app`，无 root、无 Shizuku、未解 Bootloader、无虚拟化 |
| 用户态（参考发行版） | Ubuntu 24.04，glibc 2.39，882 个 dpkg 包，一个 rootfs 目录 |
| Husk | loader `rev 23`，sha256 `d5dd7e63…`，path-shim 内嵌，零 ptrace |
| proot | LinuxHub 2.0 原样发货的 `proot` 二进制与参数（`-0 -r --link2symlink -b /dev -b /proc -b /sys`） |
| proot-distro | 同一个二进制，换成 proot-distro 的调用方式 |
| 时间 | 2026-11-24 16:40–17:10（CST） |
| 样本 | 每项每运行器 5 轮（`apt-get update` 冷启动 2 轮，因为它要删索引） |
| 电量 | 全程 100%，电池温度 27.7–28.5 °C |
| 供电 | USB 供电（adb 本身就要求 USB），因此全程不在电池上 |

两个决定这张表算不算数的细节：

**三个运行器读的是同一个目录，不是三份拷贝。** rootfs 是应用私有目录下的一棵树，
Husk、proot、proot-distro 都把根指到它。没有可比的校验和，因为没有复制——两次取样之间
加进去的文件，三个运行器同时看得见。

**运行器是轮转的，不是跑完一个再跑下一个。** 分块跑一轮要 ~25 分钟，而这台手机会降频：
同一份 Husk 在 16:32 比 16:05 慢 1.5–1.8×（`stat`、`find`、`tar`、`make`）。所以 5 轮
在一轮内轮转三个运行器（`tools/bench/run-interleaved.sh`），块间冷却 60 秒。热漂移因此
均摊到三个运行器，而不是记在最后跑的那个头上。

复现：

```
tools/bench/install.sh                       # 推设备侧那一半
tools/bench/run-interleaved.sh 5             # 5 轮、3 运行器、轮转
tools/bench/compare.py docs/design/evidence/bench-*-il.log
```

原始日志：`docs/design/evidence/bench-{husk,proot,proot-distro}-20261124-1640-il.log`。

## 总表

| 维度 / 项 | Husk | proot | proot-distro | Husk 相对 proot |
|---|---:|---:|---:|---:|
| **1 · 启动** | | | | |
| 冷启动到 `/bin/true`（含 adb） | 155 ms | 151 ms | 162 ms | 1.0× |
| `apt-get update` 冷（删索引） | 7,337 ms | 7,901 ms | 7,906 ms | 1.1× |
| `apt-get update` 热 | 7,347 ms | 7,874 ms | 7,941 ms | 1.1× |
| 桌面会话冷启动到可用 | 8 / 8 / 9 s | 不可比 | 不可比 | — |
| 桌面首帧（X 根窗口非黑像素） | 100.0%（2400×1080） | 不可比 | 不可比 | — |
| **2 · 进程与 syscall 密度** | | | | |
| fork+exec × 100 | 363 ms | 550 ms | 564 ms | 1.5× |
| `/bin/true` × 50 | 207 ms | 309 ms | 315 ms | 1.5× |
| shell 循环 1000 次 | 16 ms | 30 ms | 28 ms | 1.9× |
| `getpid` × 20 000 | 62 ms | 104 ms | 99 ms | 1.7× |
| `stat` × 20 000 | 650 ms | 3,734 ms | 3,796 ms | 5.7× |
| `open`+`close` × 20 000 | 1,252 ms | 8,481 ms | 8,697 ms | 6.8× |
| `make -j4`（200 目标链接） | 5,194 ms | 24,182 ms | 24,864 ms | 4.7× |
| **3 · 文件 I/O** | | | | |
| `find /usr` | 1,484 ms | 5,464 ms | 5,623 ms | 3.7× |
| 源码树 tar 解包 | 533 ms | 2,051 ms | 2,124 ms | 3.8× |
| `grep -r` 头文件树 | 214 ms | 713 ms | 885 ms | 3.3× |
| 顺序写 256 MB | 1,294 ms | 1,321 ms | 1,295 ms | 1.0× |
| 顺序读 256 MB（页缓存） | 133 ms | 159 ms | 156 ms | 1.2× |
| 1 万小文件建删 | 239 ms | 687 ms | 666 ms | 2.9× |
| 本地 `git clone` + `status` | 889 ms | 3,357 ms | 3,380 ms | 3.8× |
| **4 · 包管理与开发工作流** | | | | |
| `dpkg -l` | 45 ms | 89 ms | 93 ms | 2.0× |
| `apt-get -s install` 解析 | 89 ms | 258 ms | 249 ms | 2.9× |
| `gcc` 编译 hello | 165 ms | 358 ms | 385 ms | 2.2× |
| `python3` import json | 88 ms | 169 ms | 156 ms | 1.9× |
| `python3` import numpy | 410 ms | 726 ms | 722 ms | 1.8× |
| **5 · 桌面与图形** | | | | |
| 打开「设置」到首个大窗口 | 4,462 ms | 5,353 ms | 未测 | 1.2× |
| 打开终端（xterm）到窗口 | 110 ms | 153 ms | 未测 | 1.4× |
| 帧率 640×480 clear+swap（GPU） | 131 fps | — | — | — |
| 帧率 640×480 clear+swap（CPU/llvmpipe） | 300 fps | — | — | — |
| 文件管理器（Nautilus）首帧 | 未测 | 未测 | 未测 | — |
| **6 · 交互延迟** | | | | |
| 回车 → guest 进程读到 | 41 ms（扣工具开销约 22 ms） | 未测 | 未测 | — |
| 按键 → 屏幕像素 | 未测 | 未测 | 未测 | — |
| **8 · 兼容性** | | | | |
| `bash` | 可用 | 可用 | 可用 | — |
| `gcc` | 可用 | 可用 | 可用 | — |
| `git` | 可用 | 可用 | 可用 | — |
| `make` | 可用 | 可用 | 可用 | — |
| `nano` | 可用 | 可用 | 可用 | — |
| `node` | 可用 | 可用 | 可用 | — |
| `python3` | 可用 | 可用 | 可用 | — |
| `vim` | 可用 | 可用 | 可用 | — |

`Husk 相对 proot` 是 proot ÷ Husk：5.7× 表示 Husk 快 5.7 倍。

同一个工程在另一次单独运行里测到 3 509 ms（`docs/design/evidence/155-*`）。两次差 1.5×，
差异来自那次没做 60 秒冷却、也没有与另外两个运行器轮转；**表里的数字只在本表条件下可比**，
不要把不同批次的数拿来互相换算。

第 5、6 维来自宿主 App 提供的 X server，不属于当前 Husk 运行资产；看这些数字时必须先读下面的边界：

- **能有数字，是因为运行器外面有了一个 X server**：本章的图形数字都是 **X11 时代**用
  LinuxHub 2.0 提供的 X server 测的，呈现走回读 + SHM 拷贝。正式形态已改为 WD（合成器在 guest、
  输出直送 Surface 的 dmabuf，零回读，HuskWD `0.1.7-qcom`），X11 数字不能代表 WD 的呈现开销。
  proot 列里凡是“不可比/未测”的格子，是真的没有同条件对象，不是没去测。
- **帧率那一行对 Husk 不利，照实记录**：640×480 只有 `glClear` + swap，瓶颈是呈现路径上的
  SHM 拷贝（DRI3 未通），zink 还多一层 Vulkan 翻译，所以 CPU（llvmpipe）反而更快。
  这一行说明的是呈现链路的天花板，**不能**拿来说"GPU 没有用"；重负载（着色器/纹理密集）
  的 GPU vs CPU 对比**未测**。
- "设置"的 proot 中位数只来自 2 个有效样本：另 2 次 90 秒超时（单实例应用在 D-Bus 上被
  激活而不是新开进程，残留实例就测不出首帧），超时的不计入中位数但记在 evidence 168 里。
- Nautilus 拒绝以 root 运行，本会话的 guest 身份是 root，所以那一格是**未测**，不是慢。

第 7 维（空载 30 分钟的 RSS / 线程 / fd 增长与僵尸数）单独跑 soak，不放进计时的轮次里：

| 运行器 | 30 分钟空载 | 结论 |
|---|---|---|
| Husk | PSS 232 661 → 232 138 KiB，线程 47，fd 118，guest 僵尸 0（evidence 153） | 通过 |
| proot | RSS 恒定 3 480 KiB，线程 1，fd 3，僵尸 0（`soak-proot-20261124.log`） | 通过 |
| proot-distro | 采样到第 420 秒后 RSS / 线程 / fd 全部是 `NA`，会话已经不在了（`soak-proot-distro-20261124.log`） | **没跑完**：它的 `--kill-on-exit` 与持久的 `sleep` 冲突，会把会话拆掉 |
| Husk（GPU 桌面会话，另一个对象：`gnome-shell` on zink/PanVK） | PSS 137 349 → 139 930 KiB（前 60 秒 +2.5 MB 启动分配，之后 29 分钟 **+11 KB**），线程 33 恒定，fd 41 恒定，僵尸 0，全程同一 pid；结束后 X 根窗口仍 100% 非黑（evidence 169） | 通过 |

proot-distro 这一格我们**没有数据**，不拿别的数字顶替。电池放电曲线也没测：adb 需要 USB，
全程在充电。两行 Husk 是**不同对象**：一行是命令行树里的被测进程（evidence 153），
一行是 GPU 桌面会话（evidence 169），不要把两行的 PSS 相减。桌面这一行只覆盖空闲，
睡眠/唤醒与负载型 soak **未测**。

## 为什么

差距不是一个常数，它跟着 syscall 与路径密度走——这正是两种设计的区别所在。

- **Husk 不拦截 syscall。** 路径虚拟化在装载时做一次（改写每个对象的 GOT），之后程序
  自己的 `svc` 直接进 Android 内核。所以纯 syscall 循环几乎不额外付钱：`getpid` × 20 000
  62 ms 对 104 ms，`fork+exec` × 100 363 ms 对 550 ms——1.5–1.7×，这是进程本身的开销，
  不是翻译层的开销。
- **proot 用 ptrace 拦截每条 syscall。** 每个 `stat`、`open`、`close`、`readlink` 都要停住
  被跟踪进程、解码、路径翻译、再放行。所以路径密集的那些行跑得最多：`stat` × 20 000 5.7×、
  `open`+`close` × 20 000 6.8×、`find /usr` 3.7×、`grep -r` 3.3×、`tar` 解包 3.8×。
- **大块 I/O 打平，表里就这么写。** 256 MB 顺序写 1 294 ms 对 1 321 ms（1.0×），命中页缓存
  的读 133 ms 对 159 ms。数据成块进内核时，运行器没有可翻译的东西。`apt-get update`
  （7 347 ms 对 7 874 ms，1.1×）同理，它被镜像与解包主导。
- **构建与解释器在中间**，因为它们是进程、路径、CPU 的混合：`make -j4` 4.7×、`gcc` 2.2×、
  `import numpy` 1.8×、`git clone` 3.8×。

## 代价

- **成熟度。** proot 是十年积累下来的通用工具，各种发行版的坑都处理过。Husk 只跑它验证过
  的树：arm64、glibc 2.39、Ubuntu 24.04。loader 的补丁是版本断言的，换 glibc 会直接失败，
  而不是碰巧能用。
- **发行版覆盖。** 一个发行版、一个 ABI、一个设备族（arm64 Android 4 KiB 页已验证；
  16/64 KiB 只在 QEMU 上）。
- **rootfs 准备。** stock 的树要三步才能跑：libc 打补丁、绝对符号链接改相对、
  `husk-ldconfig` 替换静态 `ldconfig`（`docs/RUNNING.md`）。proot 一步都不要。
- **设备访问。** Husk 已给 guest 提供传感器 IIO 接口（中转，5 类默认传感器实测），proot 侧没有
  对等实现；USB、蓝牙仍受宿主侧权限和回调限制，NFC 与指纹归“不需要”。本轮没有把
  “Husk 有传感器接口”当成 proot 速度对比数字。
- **图形。** 桌面能出帧、默认走 GPU（第 5 维）。呈现仍要回读 + 拷贝（DRI3 未通），所以
  清屏 + 窗口呈现这一格反而输给 CPU；但**着色器密集的负载 GPU 快一个数量级**。四类负载分开
  写，见下节。proot 侧没有可比对象，那几格是「不可比」，不是「更快」。

## GPU 原生加速（2026-11-25，2400×1080 = 本机 X 屏幕）

同一份 `gl-probe` 二进制，只换 `GALLIUM_DRIVER`。`pbuf` 是离屏（无呈现），`xput` 是纯 X 传输，
`fill` 是每像素 48 次 `sin()` × 2 遍的着色器负载，每帧 `glFinish`。

| 负载 | GPU（zink→PanVK→Mali-G77） | 软件（llvmpipe） | 结论 |
|---|---:|---:|---|
| `fill` 着色器密集，2400×1080 | 23.84 ms/帧（41.9 fps） | 266.73 ms/帧（3.7 fps） | **GPU 快 11.2×** |
| `fill` 着色器密集，1280×720 | 14.90 ms/帧（67.1 fps） | 101.92 ms/帧（9.8 fps） | **GPU 快 6.8×** |
| `pbuf` 纯清屏，2400×1080 | 2.25 ms/帧 | 2.01 ms/帧 | 打平（清屏对 GPU 最不利） |
| `window` 清屏 + 呈现，2400×1080 | 50.18 ms/帧（19.9 fps） | 20.12 ms/帧（49.7 fps） | 软件快，见下 |

窗口那一格的拆法（2400×1080，ms/帧）：zink = 渲染 2.25 + X 传输 17.66 + **回读 30.27** = 50.18；
llvmpipe = 渲染 2.01 + X 传输 18.12 + 回读 0（像素本来就在内存里） = 20.12，残差 −0.01 就是噪声，
这一格同时是模型的自检。要消掉回读 + 传输只能走 dma-buf 直传，而这台机的 X server 是应用进程
里的 bionic Xorg，拿不到 `/dev/dri`/`/dev/dma_heap`，DRI3 停在 `Could not get DRI3 device`。
做法与原始输出：[evidence 174](design/evidence/174-present-cost-split-20261125.md)。

## 拦截层重写后的单次调用成本

### 2026-12-03 复核（`59773c63`：数字有效，但这一版未出厂）

同一台 RMX3357、同一份 guest 用户态、同一套 env（`NR_ROOTFS` / `NR_LD` /
`NR_LIBRARY_PATH` / `NR_SIGSYS=enosys` / `GLIBC_TUNABLES=glibc.pthread.rseq=0`），
只换 loader。harness 是 `python3` 循环 `os.stat()`，3 轮取最小值，每轮 2 万次；
`os.getpid()` 作参考基准（它不碰路径，用来扣掉 Python 解释器的循环成本）。

| 操作 | 出厂 `8ac037f4`（rev 50） | `59773c63`（rev 51，**未出厂**） | 倍数 |
|---|---:|---:|---:|
| `stat` 绝对路径 | 19.13 µs | **3.77 µs** | 5.1× |
| `stat` 相对路径 | 21.23 µs | **3.82 µs** | 5.6× |
| `os.getpid()`（对照） | 0.26 µs | 0.26 µs | — |

复现：把 [`tools/bench/device/bench-ld.sh`](../tools/bench/device/bench-ld.sh) 推到设备上，
`sh /data/local/tmp/bench-ld.sh <loader>`（参数只有 loader 路径）。

两件事要一起读：

1. **`8ac037f4` 是回退版，不是优化版。** `922e88d8` 为了躲 mutter 首帧 SIGSEGV，
   退回了「优化之前」的 loader，于是父目录 fd 缓存、cwd 缓存、挂载表节流一起没了。
   这解释了 19 µs 这个数——它不是「优化后还剩 19 µs」，而是压根没带优化。
2. **`59773c63` 没有进包。** 它优化在（3.77 µs）、errno 修复也在，但打进 App 后在
   **全新初始化的容器**上进桌面直接 `退出码 139`（`= SIGSEGV`，gnome-shell 被信号打死）。
   与 `922e88d8` 那次「mutter 首帧必崩」是同一批东西：父目录 fd 缓存、cwd 缓存、
   挂载表节流，我在 06:2x 重编 loader 时把它们带回来了。**当前出厂是 `eb7c16f5`**
   （`e48863c^` 的树 + 只加 `stat()` errno 修复），`stat` ≈ 19 µs，与 `8ac037f4` 同量级。
   提速整批归 0.0.40，见 `LEDGER.md` §28。**0.0.40 的出厂数字见下一节**，那一版把缓存转正了。

> 参数化说明：harness 与 2026-12-02 那轮不同（那轮是 C 程序 + `CLOCK_MONOTONIC`），
> 两轮的绝对值**不要互相换算**，只在本轮内部比较「旧 loader → 新 loader」。

### 2026-12-06 出厂（0.0.40 · `553be72a…` · 三层缓存转正）

0.0.40 的出厂 loader 是 `553be72a…`（1,398,272 B，与 LinuxHub APK 的
`assets/husk/arm64-v8a/libld.so` 同一份）。缓存不再是「实验开关」，而是**默认走分阶段启用**：
全新容器第一次桌面 `NR_PERF_CACHE=0`，预热标记落地后每次 `7`。两台参考机、全新容器、
同一份脚本，只改位掩码。**2026-12-06 在天玑 RMX3357 上按同一方法复测时，2026-12-03 那组
5.1× 没有复现**，所以下面把「历史」与「本机复测」分两行列，不要混用：

| 设备 | 测量日 / loader | 无缓存 | 全开（`7`） | 提升 | 状态 |
|---|---|---:|---:|---:|---|
| RMX3357（天玑 1200 / Mali-G77 / Android 13） | 2026-12-03 / `59773c63` | 19.13 µs | 3.77 µs | 5.1× | **未复现（见下）** |
| RMX3357（同机） | 2026-12-06 / `553be72a…`（出厂） | **23.63 µs** | **13.39 µs** | **1.76×** | 本机复测 |
| PLE110（SM8735 / Adreno 825 / Android 16） | 2026-12-06 / `553be72a…` | 22.73 µs | 15.67 µs | 1.45× | — |

#### RMX3357 本机复测（2026-12-06，出厂 loader `553be72a…`）

包 `com.linuxhub.myth` 202 / Myth-Zeus，全新初始化（`username=qwer`、`gpuProfile=mediatek`），
Ubuntu 24.04 rootfs；桌面 force-stop 后测。harness 与 12-03 那轮相同（Python `os.stat()` ×
20,000、3 轮取最小）：

| 操作 | `NR_PERF_CACHE=0` | `NR_PERF_CACHE=7` | 提升 |
|---|---:|---:|---:|
| `stat` 绝对路径（`/usr/bin/bash`） | 23.63 µs（25.57 / 23.90 / 23.63） | **13.39 µs（16.38 / 13.39 / 13.47）** | **1.76×** |

逐层（桌面开着时测，绝对值整体偏高，层次关系有效）：`0`→28.84、`1`→15.76、`2`→15.63、
`4`→16.46、`7`→15.99 µs。**单开任一层即到顶**，与 PLE110 同形。

`strace -c`（`stat` × 2,000）显示缓存把每条 `stat` 的 syscall 从 ≈27 条压到 ≈16 条（−40%），
但离「每个路径组件 2 条」还远：

| syscall | cache=0 | cache=7 |
|---|---:|---:|
| `readlinkat` | 12,848 | 4,730（其中 4,626 返回 `EINVAL`） |
| `openat` | 10,741 | 4,656 |
| `close` | 12,820 | 6,735 |
| `fstat` | 6,307 | 4,278 |
| `dup` / `fcntl` | 4,204 / 4,250 | 2,176 / 2,223 |
| `gettid` | 4,154 | 4,156 |
| **每条 `stat` 合计** | **≈27** | **≈16** |

形态固定：每个路径组件先 `readlinkat(fd,"run") = -1 EINVAL` 判符号链接，再
`openat(fd,"run",O_PATH|O_NOFOLLOW|O_DIRECTORY)` 取 fd；另有每条 `stat` 都付的
`gettid×2 + dup + fcntl + close×3`。

**为什么 5.1× 没复现：UNKNOWN，待查。** 已知差异只有三点：①历史值来自 `59773c63`（rev 51，
未出厂），本机是出厂 `553be72a…`；②两轮无缓存绝对值也不同（19.13 对 23.63 µs），说明测量
环境本身有漂移，不是单纯 loader 差异；③13.4 µs 这一档正好是 PLE110 的量级。定位之前，
**任何材料里都不写「Husk 快 5 倍」或「RMX3357 上 5.1 倍」。**

结论怎么用：

- **可以写**：「路径层缓存让 `stat` 变快：本机 RMX3357 出厂 loader 1.76×，PLE110 1.45×。」
- **不能写**：「Husk 快 5 倍」。5.1× 是 2026-12-03 的一次测量，12-06 同机同法未复现。
- **本轮不提供新的 Husk : PRoot 比例**：PRoot 没在这两轮条件下重测，单次绝对值与 20,000 次
  中位数也不能拼成一个成绩。

方法差异必须跟着数字一起说：本节是 Python `os.stat()` × 20,000、3 轮取最小；2026-12-02 那轮是
C 程序 + `CLOCK_MONOTONIC`。两轮绝对值不要互相换算。

### 2026-12-02 那一轮（C 程序口径，历史参考）

同一台机、同一个 C 程序（`/tmp/b.c`，10 万次循环，三次取中位数），当时还没带
`errno` 修复、也没经历过回退：

| 操作 | 原生 bionic（无拦截） | Husk 旧 loader | Husk 新 loader |
|---|---:|---:|---:|
| `stat` 相对路径 | 0.77 µs | 36.0 µs | 5.78 µs |
| `stat` 绝对路径 | 0.53 µs | 31.6 µs | 5.49 µs |
| `open` 绝对路径 | 1.72 µs | ~16 µs | 10.0 µs |
| `access` | 0.84 µs | — | 6.31 µs |
| `getpid`（对照） | 0.00 µs | 0.27 µs | 0.24 µs |

- **原生一列**：同一份源码用 NDK `aarch64-linux-android28-clang -O2` 编成 bionic 程序，
  在 `adb shell` 里直接跑。这是这台机器上「一次系统调用 + 一次 libc」的物理下限。
- 每次 `stat` 经过的系统调用（`strace -c`）：**9 条 → 2 条**。旧的一侧是
  readlinkat 9 / openat 7.5 / close 8.5 / fstat 4 / dup 3 / fcntl 3，全部花在
  「readlink 定位 fd、readlink 取工作目录、重读 `/run/husk/mounts`、再逐段 open+fstat
  判 symlink」；36 → 18.5 µs 是挂载表节流挣的，18.5 → 5.5 µs 是三份缓存挣的。

**对 PRoot 折算**（2026-11-24 同机 `stat × 20,000`：proot 3,734 ms、旧 Husk 650 ms）：
单次 proot **186.7 µs**、旧 loader 32.5 µs、新 loader 5.78 µs —— 新 loader ≈
**proot 的 1/32**、旧 loader 的 1/5.6，与「ptrace 往返 vs 进程内 GOT 调用」的机制一致。

**还没砍的**：`open` 走 `pathop`，没有父目录缓存，仍是现在最贵的一条（~10 µs）。
要加它得同时处理「创建 + 权限 + 归属」三条语义，单独一轮验证。

拦截到底拦了什么、屏蔽了什么、调试信息从哪出来：见证据
[`393-stat-errno-alternatives-20261203.md`](design/evidence/393-stat-errno-alternatives-20261203.md)
与 [`394-interception-map-and-info-channel-20261203.md`](design/evidence/394-interception-map-and-info-channel-20261203.md)。
