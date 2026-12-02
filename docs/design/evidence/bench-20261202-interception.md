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

## 4. PRoot 对照：本轮**未实测**

设备上现在没有可运行的 proot（旧 PRoot 容器应用已删除，也没有 Termux）。
要补这一列，需要：静态 aarch64 proot 二进制 + 一棵 rootfs，把同一个 `/tmp/b.c`
放进 guest 跑同样 10 万次。结构上 PRoot 每条被拦 syscall 都要经过 ptrace
（两次上下文切换 + 信号往返），这个量级与「进程内函数调用 + 1 条真实系统调用」
不在同一个数量级；但**没有实测数字前不写成结论**。

## 5. 复现

```sh
# 原生
$NDK/aarch64-linux-android28-clang -O2 -o b-android b.c
adb push b-android /data/local/tmp/ && adb shell "cd /data/local/tmp && ./b-android"

# Husk（新 loader）
adb shell run-as com.linuxhub.myth.husk sh /data/local/tmp/gr.sh 'cd /tmp && ./b'
adb shell run-as com.linuxhub.myth.husk sh /data/local/tmp/gr.sh 'cd /tmp && NR_NOCACHE=1 ./b'
```
