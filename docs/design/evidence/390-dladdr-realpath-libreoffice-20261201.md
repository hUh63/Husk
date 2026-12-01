# 390 · LibreOffice 打不开：`dladdr` 报宿主路径 + `realpath` 不解析软链

日期：2026-12-01　设备：RMX3357（`UKHMMB8PYTGECMNV`），包 `com.linuxhub.myth.husk`，
App 自建树 `files/linux/distributions/ubuntu-24.04/rootfs`。

## 0 · 结论（FACT）

LibreOffice 24.2.7 现在能起：`soffice --version` 出
`LibreOffice 24.2.7.2 420(Build:2)`，Writer 在真机桌面上正常开窗、正常绘制（截图 14:21）。

修之前它 100% 立刻死在同一个地方：

```text
$ cd / && HOME=/home/husk soffice --version
terminate called after throwing an instance of 'com::sun::star::uno::DeploymentException'

$ PYTHONPATH=/usr/lib/libreoffice/program python3 -c 'import uno; uno.getComponentContext()'
SystemError: Error during bootstrapping uno (RuntimeException):
  Cannot open uno ini file:///data/user/0/com.linuxhub.myth.husk/files/linux/distributions/
  ubuntu-24.04/rootfs/lib/aarch64-linux-gnu/unorc at ./cppuhelper/source/defaultbootstrap.cxx:53
```

`unorc` 在 `/usr/lib/libreoffice/program/unorc`，好好的。它去找
`lib/aarch64-linux-gnu/unorc`，说明它把 `libuno_sal.so.3` 的目录算成了多架构目录。

## 1 · 三个事实叠出来这一个错

### 1.1 这个 `.so` 是通过软链找到的

```text
/usr/lib/aarch64-linux-gnu/libuno_sal.so.3 -> ../libreoffice/program/libuno_sal.so.3
```

pyuno / soffice 这次是按 soname 经缓存找到的，命中的就是这条软链，于是加载器记在
link_map 里的名字是软链，不是真文件。

### 1.2 `dladdr()` 把宿主路径原样交出去

```text
dladdr.fname = /data/user/0/com.linuxhub.myth.husk/files/linux/distributions/
               ubuntu-24.04/rootfs/lib/aarch64-linux-gnu/libuno_sal.so.3
```

真机上（不套 rootfs）glibc 在这里给的是 `/usr/lib/aarch64-linux-gnu/libuno_sal.so.3`。
LibreOffice 的 `rtl::Bootstrap` 拿这个字符串算出 `$BRAND_BASE_DIR`，只做 dirname，
不做 realpath，于是目录里没有 `unorc`，bootstrap 直接抛 DeploymentException。

### 1.3 `realpath()` 对「已经带 rootfs 前缀的路径」不解析软链

```text
$ ./rprobe <rootfs>/lib/aarch64-linux-gnu/libuno_sal.so.3   # 修前
  -> /lib/aarch64-linux-gnu/libuno_sal.so.3                 # 原样，软链没解
$ ./rprobe /usr/lib/aarch64-linux-gnu/libuno_sal.so.3       # 同一个文件，走 guest 路径
  -> /usr/lib/libreoffice/program/libuno_sal.so.3           # 正确
```

`realpath_impl` 里那条「输入已经在 root 下 → 只剥前缀」的早退分支，把 realpath 做成了
字符串切分。这条分支本来是给 gcc / `/proc/self/fd` 这种「内核已经把真路径给我了」的
场景省一次 chase，可它假设真路径一定是最终形态——软链不成立。

## 2 · 改动（都在 path-shim，两份都进了加载器）

1. `realpath_impl`：root 下的路径先剥前缀，再走和 guest 路径完全相同的
   `resolve_parent_follow` + `real_path` 链路，软链照解。失败仍是原来的 errno。
2. 新增 `dladdr` / `dladdr1` 拦截：调 libc 原版（`nr_resolve_name_skip` 跳过自己），
   拿到的 `dli_fname` 若在 root 下，就先剥前缀再用上面同一条链路规范化，答案写进
   8 个静态槽轮转（调用方会留住这个指针），把 `dli_fname` 指过去。
   非 root 路径、解析失败一律不动，保持 libc 原样。

拦截两个符号后加载器 `interposed` 214 → 216，`out_size` 1263104 → 1328640。

## 3 · 真机验证

```text
$ ./uprobe                                   # dlopen libuno_sal.so.3 + dladdr + realpath
exe=/tmp/uprobe
fname=/usr/lib/libreoffice/program/libuno_sal.so.3
realpath=/usr/lib/libreoffice/program/libuno_sal.so.3

$ HOME=/home/husk soffice --version
LibreOffice 24.2.7.2 420(Build:2)

$ Firefox: /opt/firefox/firefox --version -> Mozilla Firefox 161.0     （无回归）
$ ls /、ldconfig -p（1154 条）、gsettings get …                        （无回归）
```

GUI：`soffice --writer` 在真机会话里起窗，GTK3 → Wayland(WD) 上屏，菜单栏、工具栏、
标尺、文档页全部正常（14:19 / 14:21 两次截图）。

## 4 · 还有一半不是运行时的事

修完上面两条，命令行起来了，但 GUI 仍然报 `X11 error: Can't open display`。原因是
这棵 rootfs 只装了 `libvclplug_genlo.so`（X11 后端），没装 `libvclplug_gtk3lo.so`：

```text
$ ls /usr/lib/libreoffice/program/libvclplug*
libvclplug_genlo.so            # 只有这个
```

`libreoffice-gnome` 在多架构里只是 Recommends `libreoffice-gtk3`，离线清单（LinuxHub
`tools/offline/ubuntu-24.04-desktop-apps.txt` + `build_vendor_apps.py`）里没有单独列它，
按 `--no-install-recommends` 装就正好缺这一步。补装 `libreoffice-gtk3` 之后
`SAL_USE_VCLPLUGIN` 不用设、`DISPLAY` 不用设，GTK3 后端自动选中，Writer 直接开窗。
清单已同步补上这个包。

## 5 · 0.0.16 那套「LibreOffice 补丁」要不要删（判据）

App 侧 `VendorRuntimeRepair` 做两件事：把 `share/.registry` 拷到 `/etc/libreoffice/registry`，
把 `/usr/lib/libreoffice/program` 写进 `/etc/ld.so.conf.d/libreoffice.conf`。

- 两条都不是本次故障的原因，删掉也不会修好：DeploymentException 出在 dladdr/realpath，
  补装 gtk3 之前 X11 报错出在缺 VCL 后端。
- 第二条今天仍在干活：`ldconfig -p | grep -c libreoffice` = 137，LO 的私有库就是靠它
  进缓存的，删了要靠别的路径兜。
- 第一条幂等、无副作用，保留。

结论：不删。它是「装完 Ubuntu 包之后的一次性整理」，跟运行时换没换 loader 无关。
