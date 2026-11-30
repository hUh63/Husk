# 381：loader 布局推导与两份 glibc 输入回归

记录日期：2026-11-29（原始构建与门禁）。提交日期：2026-11-30。
原始基线 `56e9aa661f85646b1e50e7424fb389c5dc108b52`；2026-11-30 由作者 rebase 到
`ced45de`，以 `0b92e67` 合入 main。编号原为 377，与本仓库 HuskWD 侧已占用的 377 冲突，
合入后改为 381。

## 范围与环境

本轮只改 loader 构建：从 ELF 推导 `_dl_init`、调用点及 shim 位置，清除
`PT_GNU_PROPERTY`，保留按 `DISTRO` 选择输入。26.04 的原始 `ld.so` 仅为回归输入；
没有引入 26.04 rootfs、桌面、benchmark 分支或 APK 构建。

执行环境为 NX769J 上的 ARM64 Arch 容器，kernel `6.1.25-sjszero`、Rust 1.99.1、
LLVM 23.1.3。这里是 native host 构建测试，不是 Android `untrusted_app` 中的 guest 验收。
本轮没有复验 GL、合成器、输入或天玑设备，也没有触发远端 CI。

本机 `NDK=/usr/bin GUEST_SYSROOT=/` 使用原生 LLVM；CI 使用 NDK 的 clang/LLVM。
`RUSTUP_TOOLCHAIN=husk-port-1.99.1` 指向已有 Rust 安装，不改变默认工具链。
本机 host 与 guest target 同为 ARM64，host std 工具需要系统 C 链接器；仅在仓库外用
以下 cargo 包装处理，freestanding path-shim 仍使用仓库配置的 `rust-lld`：

```sh
case " $* " in
    *" -p path-shim "*) ;;
    *) export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=/usr/bin/cc ;;
esac
exec "$HOME/.cache/rust-1.99.1/bin/cargo" "$@"
```

## 命令与结果

在仓库根目录执行：

```sh
make lint
make check
sh tools/ci/test-loader-distro-selection.sh
sh tools/ci/check-loader-repro.sh
make loader
make loader DISTRO=ubuntu-26.04
```

- `make lint`：RC=0，执行了完整的 `cargo fmt --all --check`。
- loader 选择测试：RC=0，覆盖默认值、环境变量、别名、非法发行版及 Makefile 传参。
- 两份 loader 各构建两次：RC=0，字节相同，入口匹配对应输入，输出均无 `PT_GNU_PROPERTY`。
- 默认构建输出在 `runtime/target/loader/ubuntu-24.04/libld.so`；26.04 输入输出在
  `runtime/target/loader/ubuntu-26.04/libld.so`，构建后 `app/` 仍不存在。
- runtime package/boundary、private paths、session/rootfs、PanVK/Turnip bundle、
  PipeWire 审计、shell 语法与版本检查均 RC=0；CI YAML 解析通过且没有 apk job。

| 输入 | 输出 bytes | 输出 SHA-256 |
|---|---:|---|
| noble | 1263104 | `43f6e91971e10b54c32ec22d337de18134262ed2f6a00106e89188744c7f9076` |
| resolute | 1263168 | `bce9f8c1c20ffdf6f5bac14c1272cdd29b201c6e30717a85a9031e1bbab660f8` |

这些是当前上游 shim 的构建结果，不能与旧版设备验证的 loader 哈希混用。

## 2026-11-29：make check 阻塞（历史记录）

当日 `make check` 确实执行，最终 RC=2，未记为通过。runtime workspace 的 aarch64 cargo check、
host 单元测试、clippy 和 app-rs Android cargo check 已完成，随后停在：

```text
sh tools/ci/test-release-notes.sh
release-notes test: release body repeats a version heading
```

生成的 Release 正文含上游已有标题 `## 移交 0.0.39（2026-11-28 登记，0.0.38 未做）`。
当时 `CHANGELOG.md`、`VERSION`、生成器与测试脚本相对基线均无差异，未在 loader 补丁中修改它们。
停点之后的独立脚本、loader 复现、tools 构建及版本检查另行执行，结果见日志。
本地没有 release tags，offline release audit 明确跳过 tag sequence，不计为覆盖。

## 原始输出

只将个人绝对路径替换为 `<repo>` / `<workspace>` / `<home>`，并清理行尾空格；
未删节编译诊断、测试结果或退出码。

- [完整 make check 输出](381-loader-layout-check.log)
- [loader 构建、字节复现及 ELF 输出](381-loader-layout-build.log)
- [工具版本、其他门禁、基线阻塞与输入哈希](381-loader-layout-gates.log)

## 2026-11-30：修复阻塞后的完整复验

基于 rebase 后的 `796b1a126fd808e5754e3f52fba25b4dda134044`，将 `CHANGELOG.md`
中的待办小节标题改为“移交待办”，把原有登记日期、未完成版本和移交版本保留到正文。
生成器会将小节标题提升为 Release 正文标题；这项调整避免正文出现版本标题，未修改生成器或测试门禁。

沿用上述 ARM64 原生 LLVM 与仓库外 cargo 包装环境，实际完整执行 `make check`，
最终 **RC=0，用时 22.08 秒**。

- cargo fmt、workspace cargo check、host 单元测试、clippy、app-rs Android cargo check 完成。
- release-notes 与其余 CI shell 门禁通过。
- 两份 loader 各构建两次，字节一致，SHA-256 与上表一致。
- 文档链接检查：408 个 Markdown 文件，0 个坏链接；版本检查：`0.0.38`。
- 本地仍无 release tags，tag sequence 按脚本标记 SKIP，仍不计为覆盖。

[本次完整 make check 输出](381-loader-layout-check-20261130.log) 保留全部诊断与 `COMMAND_RC=0`。
日志 SHA-256：`6f4dbe4d34ba42ae7b27a3a70a4bc2fb6edba86ecae7eac9ceb29e4dfeececf2`。

## 2026-11-30：合入前的独立复验（本仓库维护者）

合入 PR #2 前，在 macOS + NDK 29 + rustc 1.100 上独立复跑，工具链与作者不同，
sha256 因此不同，尺寸与结构一致：

- `make lint`：RC=0。
- `sh tools/ci/test-loader-distro-selection.sh`：PASS。
- `sh tools/ci/check-loader-repro.sh`：两份输入各构建两次字节一致；noble 1263104 B、
  resolute 1263168 B，两者均无 `PT_GNU_PROPERTY`，入口分别 `0x1aa40` / `0x1c5c0`。
- 18 个 `tools/ci/*.sh` 门禁全部 RC=0；`husk-tools check-links` 408 个文件 0 坏链；
  `version ok: 0.0.38`。
- `cargo test -p nr-tools`：7/7 通过。`cargo clippy -p nr-tools --target aarch64-unknown-linux-gnu`
  警告 14 条，与未改动的 main 完全一致，零新增。

关键回归：用本分支构建的 noble loader 与 `ced45de` 构建结果 **字节完全相同**
（`0c55ff383bc4e3d1891b997ca2a134aca47e25d87598a66f1bf5d773766c744d`，1263104 B），
也与 App 内下发的那份 `assets/husk/arm64-v8a/libld.so` 相同（2026-11-29 18:19）。
即：布局推导落到与原硬编码值相同的地址上，交付资产零变化。

未覆盖：全量 `cargo check --workspace` 与设备验收在本机未执行，缺 `GUEST_SYSROOT`；
作者的 resolute rootfs 真机测试属其自有环境，未复验。
