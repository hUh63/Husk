# 路径拦截成本基准（2026-12-02，真机 RMX3357）

设备：realme RMX3357（MediaTek 天玑），Android 13 / SDK 33，内核 4.19.191，8 核，4 KiB 页。
方法：同一个 C 程序（`/tmp/b.c`），100 000 次循环，`CLOCK_MONOTONIC` 取时，取三次中位数。
同一台机器、同一进程形态，只有拦截层不同。

## 1. 三段对照

| 操作 | 原生 bionic（无拦截） | Husk 旧 loader | Husk 新 loader（本日） |
|---|---|---|---|
| `stat` 相对路径 | 0.77 µs | 36.0 µs | **5.78 µs** |
| `stat` 绝对路径 | 0.53 µs | 31.6 µs | **5.49 µs** |
| `open` 绝对路径 | 1.72 µs | ~16 µs | **10.0 µs** |
| `access` | 0.84 µs | — | **6.31 µs** |
| `getpid`（对照） | 0.00 µs | 0.27 µs | 0.24 µs |

- 原生一列：同一份源码用 NDK `aarch64-linux-android28-clang -O2` 编成 bionic 程序，
  在 `adb shell` 里直接跑，路径 `/data/local/tmp/benchfile`。
- 旧 loader 一列：改动前在同一台机上实测（`stat` 36.0 / 31.6 µs）。
- 新 loader：`5.78 / 5.49 µs`；`NR_NOCACHE=1`（关掉三层路径缓存）回到 18.5 / 14.2 µs，
  说明「5.5 µs」里 18.5→5.5 这一段是缓存挣来的，18.5 和 36 之间那一段是挂载表节流挣来的。

## 2. 系统调用数（`strace -c`，同一批操作）

| 版本 | 每次 `stat` 的系统调用 |
|---|---|
| 旧 loader | 9 条：readlinkat 9 / openat 7.5 / close 8.5 / fstat 4 / dup 3 / fcntl 3 |
| 新 loader | 2 条：`fstatat` + 偶尔一次挂载表复验 |

根因：每次 stat 都要 `readlink("/proc/self/fd/N")` 定位 fd、`readlink("/proc/self/cwd")`
拿工作目录、**重读一遍 `/run/husk/mounts`**，再用 open/fstat/dup/fcntl 逐段判 symlink。

## 3. 现在的差距在哪

Husk 5.5 µs vs 原生 0.5 µs ≈ 10×。剩下的开销不在「拦截动作」（GOT 重定向本身是
进程内调用），而在：

1. `open` 走的 `pathop` 还没有父目录缓存，仍要逐段走（10.0 µs，是当前最贵的一条）；
2. 每次路径操作仍要拼 guest→host 路径、过一遍挂载表前缀匹配、做一次 normalize。

## 4. PRoot 对照（用 2026-11-24 20k 轮转数据折算单次成本）

本轮没有现跑 proot（设备上已无 proot 二进制），但 2026-11-24 的 5 轮轮转基准
（`bench-{husk,proot}-20261124-1640-il.log`）在同一台机、同一份 rootfs 上跑过
`stat × 20,000`，可直接折算成单次成本，跟本轮 10 万次微基准同一量纲：

| 运行器 | `stat` 单次成本 | 说明 |
|---|---:|---|
| proot | **186.7 µs** | 3,734 ms / 20,000；每条路径 syscall 都 ptrace 往返 |
| Husk 旧 loader | **32.5 µs** | 650 ms / 20,000；等价本轮“旧 loader”一列（36.0 µs 同一量级） |
| Husk 新 loader | **5.78 µs** | 本轮 10 万次微基准相对路径 |

折算：新 loader ≈ **proot 的 1/32**（32×），≈ **旧 loader 的 1/5.6**。这个量级和机制一致——
PRoot 每条被拦调用要两次上下文切换 + 信号往返，Husk 是进程内 GOT 调用 + 1 条真实 syscall。

> ⚠️ **可用性修正（2026-12-02 真机）**：把这版 loader（78b98b5e，stat 缓存 + 裸 syscall 5→20）
> 打进 App 后，**gnome-shell/mutter 首帧必 SIGSEGV**（“GNOME 已退出，退出码 139”），换回
> 8ac037f4（revision 50）立刻正常。所以上面的 5.78 µs 是**机制上限**，不是当前可发布的数值；
> App 侧已回退到旧 loader，这一版性能需在 loader 里修好首帧回归后再上。收不进可用能力前，
> README/总账不把它当“已达成”。

## 5. 复现

```sh
# 原生
$NDK/aarch64-linux-android28-clang -O2 -o b-android b.c
adb push b-android /data/local/tmp/ && adb shell "cd /data/local/tmp && ./b-android"

# Husk（新 loader）
adb shell run-as com.linuxhub.myth.husk sh /data/local/tmp/gr.sh 'cd /tmp && ./b'
adb shell run-as com.linuxhub.myth.husk sh /data/local/tmp/gr.sh 'cd /tmp && NR_NOCACHE=1 ./b'
```
