# 389 · 加载器真的读 guest 的 `ld.so.cache` 了

日期：2026-12-01　设备：RMX3357（`UKHMMB8PYTGECMNV`），包 `com.linuxhub.myth.husk`，
App 自建树 `files/linux/distributions/ubuntu-24.04/rootfs`，`NR_ROOTFS` 前缀 81 字节。

## 0 · 结论（FACT）

guest 的 `ld.so.cache` 从 0.0.35 起就一直在写、一直没人读（evidence 141 §1 记过原因，本轮修掉）。
修完后的实测：

```text
$ cd / && /opt/cachetest/hello          # NEEDED libctest.so，/opt/cachetest 不在 --library-path
hello ct=7
$ cd /tmp && /opt/cachetest/hello
hello ct=7
$ python3 -c 'import ctypes; ctypes.CDLL("libctest.so")'
dlopen ct= 7
```

`libctest.so` 只存在于 `/opt/cachetest`，只通过 `ld.so.conf.d` + `husk-ldconfig` 进缓存，
所以上面三行只可能来自缓存。

## 1 · 两个根因，缺一不可

### 1.1 加载器按宿主的 `/etc/ld.so.cache` 读

`_dl_load_cache_lookup` 调 `_dl_sysdep_read_whole_file (LD_SO_CACHE, &size, PROT_READ)`，
`LD_SO_CACHE` 是编译期字面量 `/etc/ld.so.cache`（`ld-stage1.so` 里只有一份，`0x20328`），
而且是 `ld.so` 内部直接调用——不是 GOT 槽，路径 shim 永远拦不到；启动依赖那一轮还发生在
`_dl_init`（shim 安装点）之前。所以读到的是 Android 宿主的路径，必然打不开。

### 1.2 `husk-ldconfig` 写的条目顺序，加载器搜不到

`_dl_load_cache_lookup` 对条目数组做**二分查找**，比较函数是 `_dl_cache_libcmp`
（数字段按数值比，数字排在非数字之后）。反汇编里分支是「名字比条目大 → 去**下半**找」，
也就是说数组必须是**降序**的；`BTreeMap<String>` 给的是字节序升序，正好相反。

实测（`lcg.bin` 是 guest 里 `ldconfig.real.glbc -C` 亲手写的缓存，1175 条）：

| 缓存 | 降序（按 `_dl_cache_libcmp`） | 二分查找找得到 `libctest.so` |
|---|---|---|
| `ldconfig.real.glbc` 写的 | 是 | 找到（下标 877） |
| 同一份按字节序重排 | 否 | 找不到 |
| `husk-ldconfig` 修的之前 | 否 | 找不到 |

这就是「写了 1154 条缓存，`ldconfig -p`（线性遍历）看得见，加载器一条也用不上」的原因。

## 2 · 改法

1. **加载器侧**（`runtime/crates/path-shim/src/rootcache.rs`，新文件）
   `nr-tools embed` 把 `_dl_load_cache_lookup` 里那一处 `bl _dl_sysdep_read_whole_file`
   改指 `nr_read_rootfs_cache`。这个函数：
   - 从 `/proc/self/environ` 里取 `NR_ROOTFS`（此时 `environ` 还没建好），读
     `$NR_ROOTFS/etc/ld.so.cache`；
   - 把字符串表里以 `/` 开头的**值**（路径）加 `NR_ROOTFS` 前缀，重写成一份匿名映射，
     条目文件的偏移同步改；原文件映射 `munmap` 掉；
   - 任何一步不像预期（magic、大小、条目/字符串的排布）就返回 `MAP_FAILED`，退回改之前的行为。
   为什么必须重写路径：加载器打开缓存给出的路径用的是**它自己的** `open`，不走 libc，
   所以 guest 绝对路径必须换成宿主路径。只改缓存文件不重写路径时，`LD_DEBUG=libs` 只打出
   `search cache=/etc/ld.so.cache` 然后直接走系统路径——实测。

   定位不是写死偏移：找 `adrp x0,<页>` + `add x0,x0,#off` 组成那串字面量地址、后面 8 条指令内
   的 `bl`，并要求 `bl` 后紧跟 `mov xN, x0` 和 `cmn x0, #1`（`MAP_FAILED` 检查）。多了、少了、
   形状不对都 `REFUSING` 不出包。

   这一路上踩到的两个坑（都已修，写在这里免得下次重犯）：
   - 第一版用 `[0u8; 4096]` / `[0u8; 8192]` 当缓冲区，被 LLVM 降成 `memset` 调用；
     `memset`/`memcpy` 是这个对象的外来符号，`nr_boot` 之前 GOT 还没填，execve 下去直接
     SIGSEGV。现在全部 `MaybeUninit` + 手写字节循环，不加任何外来调用。
   - 同一个原因，缓冲区和状态只能放栈上：`_dl_init` 之前 shim 的写段还是只读的。

2. **`husk-ldconfig` 侧**（`runtime/crates/ldconfig/src/main.rs`）
   新增 `cache_libcmp`（照 `elf/dl-cache.c` 抄的语义），条目按它**降序**写；字符串表跟着条目
   顺序写，加载器侧那句「key 偏移必须等于当前游标」的断言才对得上。

## 3 · 其它实测

- 缓存规模：`husk-ldconfig: wrote /etc/ld.so.cache (1153 entries)`；重写后 98 088 → 191 562 字节
  （每条路径 +81 字节前缀）。每个用到缓存的新进程多一份约 93 KB 的匿名映射。
- 回归（同一棵树、同一个 loader）：`ls /`、`ldconfig -p`、`gsettings get`、`/opt/firefox/firefox
  --version`（Mozilla Firefox 161.0）全部正常。
- 边界 1：默认目录里的**软链**会被 `ldconfig` 当成候选，缓存里记的是软链路径。把软链挪走之后
  必须重跑 `husk-ldconfig`，否则缓存里留着死路径（本轮踩过：`grep moz` 显示
  `/lib/aarch64-linux-gnu/libmozavutil.so`）。
- 边界 2：`/opt/firefox` 目前**不在** `ld.so.conf.d` 里，所以 Firefox 那三个私有库仍然靠软链；
  要不要把 `/opt/firefox` 写进 conf（那样三条软链可以删）是出装/初始化那边的决定，本轮没动。

## 4 · 仍未做（UNKNOWN / 下一步）

- 真机桌面会话跑一轮（本轮只测了命令与 `firefox --version`，没有起 GNOME）。
- 门禁 A 在 0.0.39 树上重跑（还是 11-24 的旧树）。
- 加载器里 `open_path` 的改写（evidence 141 §5）仍是终态：它能让 RUNPATH 与 cache 都原生生效，
  并顺带干掉这里的内存拷贝与前缀。本轮做的是「先让缓存真的能用」，两条路不冲突。
