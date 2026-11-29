# GPU 按芯片补丁（单一入口）

> 目的：**每颗芯片要单独打的补丁，只能走这一张表**。不要再出现散落的
> `if (model == ...)`，也**不要**把芯片补丁写进 `etc/husk/gpu-env.extra`——
> 那个文件对所有设备生效，会让无关机型吃补丁（见 H67 的门禁）。

## 1 两个实现、同一张表

| 位置 | 角色 |
|---|---|
| `runtime/crates/gpu-env/src/lib.rs` → `CHIP_PATCHES` | 标准运行时（dist / 非 App 安装路径） |
| App `HuskRuntime.kt` → `chipPatchLines()` | 设备上实际写 `etc/husk/gpu-env` 的那一份 |

两张表必须逐条一致；新增芯片时**两边同时加**，并补单测（Rust 侧已有
`only_a825_matches_a_chip_patch` / `a825_build_persists_chip_patch_into_guest_env`）。

## 2 型号从哪来

App 侧读 Android 的 `/sys/class/kgsl/kgsl-3d0/gpu_model`（真机形如 `Adreno825`），
写进 `etc/husk/gpu-model`；**guest/proot 里没有 `/sys`，所以不能在 guest 侧判定**。
Rust 侧读同一个文件（`read_gpu_model`），因此 guest 侧的会话/诊断也能用同一来源。

归一化：`Adreno825` / `Adreno (TM) 825` / `adreno-825` → `adreno825`
（小写 + 只留字母数字 + 去掉 `tm`）。

## 3 行的语义

- `!K=V`：**覆盖**既有值（写进 `etc/husk/gpu-env` 生效，loader 认这个前缀）
- `K=V`：缺失才补
- 传给 `execve` 的环境里去掉了 `!` / `-` 前缀
- 顺序：`family 默认行` → `芯片补丁` → `gpu-env.extra`（人工 A/B 仍可覆盖）

## 4 现有条目

| 型号 | 补丁 | 原因 |
|---|---|---|
| `adreno825` | `!TU_DEBUG=sysmem` | **H67**：825 的 gmem/sysmem 参数上游与 `whitebelyash/mesa-tu8` 均未实机验证；横屏 2362×1080 下最左 ~65px 出现整屏高半透明脏柱 + 圆角黑块，挡住 dock。关 GMEM 平铺即消失（evidence 376）。代价：失去 GMEM 加速，**故仅 825** |

`Adreno (TM) 830`（lfdevs 正式支持）等型号**不得**命中任何补丁——已有单测守住。

## 5 加一颗新芯片的流程

1. 在该型号上取证（现象 + 变量对照实验，像 evidence 376 那样）；
2. 在账本里开缺陷号（H 系列）；
3. 往两张表的 `CHIP_PATCHES` / `chipPatchLines()` 各加一条，写清 `why`；
4. 补单测：命中 / 不命中（拿一颗同家族正常型号当反例）；
5. 真机验证 + evidence；
6. 如果补丁是性能敏感的（如 `sysmem`），必须写进发布门禁：**只对该型号生效**。

## 6 根治路线优先于运行期补丁

运行期补丁是止血。能改驱动的就改驱动（例如 825 应走
`mesa-tu8` 的 `disable_gmem=True` 或修正 gmem/sysmem 参数后重编 Turnip），
让**默认路径**就正确，届时把表里那条删掉。
