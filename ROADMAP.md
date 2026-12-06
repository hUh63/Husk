# 路线图

这份文件是**对外承诺**的范围。内部口径在 [`docs/GOALS.md`](docs/GOALS.md)；两份冲突时以
GOALS 为准，并改这份文件。

## 已交付（0.0.1，2026-11-24）

- **loader + path shim**：glibc 用户态作为普通应用进程直接在 Android 内核上跑，零 `ptrace`、
  零 namespace、零虚拟化。
- **guest 基础与容器打平**：`bash`、locale、用户管理、`dpkg`、`apt`（装包与配置）、`getent`、
  `sudo`（走 guest 自己的替身），实测清单见 [`docs/COMPATIBILITY.md`](docs/COMPATIBILITY.md)。
- **会话稳定**：参考设备上 30 分钟空载，RSS 不涨、线程数与 fd 数不变、零僵尸（evidence 153）。
- **可重跑的对比**：一条命令把同一份 rootfs 交给三个运行器，数字与日志都在仓库里
  （[`docs/BENCHMARKS.md`](docs/BENCHMARKS.md)）。

## 0.0.38 追加（已发布 2026-11-29）

- **高通端 WD 桌面跑通**（2026-11-29）：合成器留在 guest、输出直接进 Android Surface 的 dmabuf，
  Adreno 825 上桌面完整上屏，动效运行在 GPU 上。真机验收结论：动效流畅、应用秒开。
  实现与缺陷记账在 HuskWD（`HuskWD-0.1.7-qcom`），本仓库保留 GPU 驱动侧（Turnip 源码构建 + H67）。
- **天玑侧随后**（2026-12-01 完成）：只换 GPU profile（PanVK + kbase），呈现链不动。

## 0.0.39（已发布 2026-12-01）

- **天玑端 WD 桌面跑通**：同一套 HuskWD 后端在 Mali-G77 上跑 2400×1080 桌面，首帧上屏、
  Xwayland 与鼠标点击、剪贴板双向、连续 30 分钟 60.69 fps（HuskWD evidence 378–380）。
  到这里两条 GPU 链都走同一条呈现链，差别只在 GPU profile 与设备节点。
- **加载器开始读 guest 自己的 `/etc/ld.so.cache`**，`realpath`/`dladdr` 交出规范化 guest 路径，
  私有库的应用（LibreOffice、Firefox）不再需要往默认目录塞软链。
- **音频双向、音视频同步、浏览器内视频、VA 资产入库**在真机收口。
- 门禁 A 在 0.0.39 树上 38/38，重复启动 20/20。

## 0.0.40（已发布 2026-12-06）

- **路径层三层缓存转正**：cwd / fd→路径 / 父目录 fd，加挂载表节流。`stat` × 20,000 在
  RMX3357 上 23.63 → 13.39 µs（1.76×，出厂 loader 复测；12-03 记的 5.1× 未复现），PLE110 上
  22.73 → 15.67 µs（1.45×）。默认 0，
  宿主 App 预热后每轮发 `7`。
- **沙箱策略与 Firefox 参数统一到 `execve`**：策略在加载器层注入，不再依赖应用壳脚本；
  `env -i` 清空环境后子进程也不再被 Android seccomp 打死。
- **Chromium 系落地**：Chromium 150 / VSCode / Claude Desktop 能在本运行时下启动、出窗口、
  跑本地 JS。GPU 仍是 `--disable-gpu` 保底。
- **共享存储修好**：`/sdcard` 上的 `..` 词法折叠、`mkdir -p`、子进程 cwd。

0.0.40 没有重跑整套门禁 A（0.0.39 树的 38/38 仍是最新一次完整结果），验收口径见
[`docs/RESULTS.md`](docs/RESULTS.md) §0.3。

## 下一步（按挡不挡用户排，不按好玩程度排）

1. **CI 接上**：workflow 已写好，推送 token 还差 `workflow` 权限；接上后徽章才有真状态。
2. **独立安装走通**：不装 APK，只用 tarball + `install-husk.sh` + `./husk run` 起 `bash`、跑
   `apt`。
3. ~~**两条 SoC 线路都改走 Wayland(WD) 呈现**~~ **已交付**：Anland 式 dmabuf 链（消费者在
   Android 侧拥有 buffer，合成器直接往里画，daemon 只搬 fd）在高通 Adreno 825 与天玑 Mali-G77
   两台参考机上都跑通，合成器在 HuskWD，X11 只作过渡。详见 `LEDGER.md` §22。
4. **静态二进制**：拦不住，看到的是 Android 路径；需要链接层答案或显式白名单。
5. **第二个发行版**：loader 是版本断言的，换树要重新验证，不是加分支。
6. **编解码零拷贝**：H.264 走平台解码器已验证；HEVC / VP9 / AV1 与相机缓冲还在拷贝。

## 不做

`root`、解 Bootloader、硬件虚拟化、`ptrace`、Termux 作为交付形态、跨机型适配，以及任何把
软件渲染说成硬件加速的说法。
