# 391 · guest 进程 comm 复核 + LibreOffice 画布 GPU 能力实测（2026-12-01）

设备：Realme RMX3357 / MT6893 / Mali-G77 MC9 / Android 13，包名 `com.linuxhub.myth.husk`。
rootfs：`files/linux/distributions/ubuntu-24.04/rootfs`。会话由 App 正常起（gnome-shell 在跑）。

本轮做两件事：把总账里两条标 0.0.40 的条目先复核成事实，再决定要不要动代码。

---

## 1 · guest 进程 comm：已经是对的，总账那条是错判

### 1.1 结论

`comm` **不是** `libld.so`，早先那条「45 个 guest 进程 comm 一律 libld.so」的结论不成立。
修法（`prctl(PR_SET_NAME, basename)`）2026-11-23 就已经在 shim 里了，见 1.3。

### 1.2 实测

```
$ adb shell "cat /proc/28225/comm"   → gnome-shell
$ adb shell "cat /proc/28233/comm"   → dbus-daemon
$ adb shell "run-as … pgrep -x gnome-shell"   → 28225   (rc=0)
$ adb shell "run-as … pgrep -x dbus-daemon"   → 28233 28269 28487  (rc=0)
$ adb shell "run-as … pgrep -x mutter"        → (空) rc=1
```

`pgrep -x mutter` 为 0 不是 bug：合成器进程本身就叫 `gnome-shell`，mutter 是它里面的库，从来不是独立进程名。

`ps -A -o PID,COMM,ARGS` 里看到的是 `[gnome-shell]`、`[dbus-daemon]`、`[gvfsd]`、`[xdg-permission-]`。
方括号是 toybox 对「comm 与 argv[0] 基名不一致」的标记：comm 已被 shim 改成程序名，
argv 仍是 `libld.so --library-path … --argv0 /usr/bin/gnome-shell …` 那一行。这个括号本身
就是修好之后才会出现的形状。

### 1.3 代码位置

- `runtime/crates/path-shim/src/lib.rs:1544` `name_once()`：读 `/proc/self/cmdline`，
  跳过 loader 自身与 `--library-path`/`--argv0` 的值，取被跑程序的 basename，`prctl(PR_SET_NAME)`。
- `runtime/crates/path-shim/src/boot.rs:948` boot 第 5 步调用，在任何 guest 代码之前。
- 落地提交：`74d3e4e`（"proc: guest processes answer to their own names in ps, top and pgrep"）、
  `b1e9d48`，当时的证据是 evidence 146。
- 为什么不放在「第一次访问 guest 路径」时做：只碰 passthrough 路径的程序（`cat`、`ps`、`sleep`）
  永远不请求 root fd，那样它们会一直保留 loader 的名字——这段注释也在 boot.rs 里。

### 1.4 顺带更正

同一条错判也写进了总账「重复启动 20 次」那一行的注解（"comm 全是 libld.so，必须用 `pgrep -f`"）。
20/20 这个结果本身没错（用的就是 `pgrep -f`），但注解里的原因要改：`pgrep -x` 是能用的，
2026-12-01 复核时 `pgrep -x gnome-shell` 直接命中。

---

## 2 · LibreOffice 画布 GPU 加速：运行时侧开不出来，要换构建

### 2.1 先纠正一个错误判断

总账原来写的是「Ubuntu 24.04 的 LO 24.2 构建不带 Skia-Vulkan」。**这句是错的**：
Vulkan 代码就在库里。

```
$ strings libskialo.so | grep -c vulkan            → 33
$ strings libskialo.so | grep -c vkCreateInstance  → 2
$ strings libskialo.so | grep -c libvulkan         → 1
   另有 skgpu::VulkanInterface、skgpu::VulkanMemoryAllocator、
        sk_app::VulkanWindowContext、"Could not load vulkan library"
```

### 2.2 但配置里没有开关

`usr/lib/libreoffice/share/.registry/main.xcd` 里 Skia 相关的 schema 只有四个名字：

```
oor:name="Skia"            (组)
oor:name="UseSkia"
oor:name="ForceSkia"
oor:name="ForceSkiaRaster"
```

没有任何 Vulkan 项。也就是说这个构建里 Skia 后端的选择面只有 raster。

### 2.3 实测：强行开关也进不去

两个组合都试了（`--writer`，会话环境照抄 gnome-shell 的 `environ`：`GDK_BACKEND=wayland`、
`XDG_RUNTIME_DIR=/tmp/runtime-husk`、`MESA_LOADER_DRIVER_OVERRIDE=zink`、`GALLIUM_DRIVER=zink`、
`VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/husk_panvk_guest.json`）：

| 组合 | 进程里有 | 进程里没有 |
|---|---|---|
| `SAL_FORCESKIA=1 SV_APP_SKIA_VULKAN=1` | `libskialo.so` | `libvulkan.so.1`、`libEGL`、`libGL` |
| `SAL_FORCEGL=1 SAL_DISABLESKIA=1` | `libskialo.so`、`libcairo.so.2`、`libwayland-egl.so.1` | `libGL.so.1`、`libEGL.so.1`、`libvulkan.so.1` |

`SAL_FORCEGL` 没有把 VCL 的 OpenGL 画布拉起来，只留下 cairo——这个构建里 VCL OpenGL 已经没有了。
`SV_APP_SKIA_VULKAN` 也没有让 Skia 去 dlopen libvulkan（`libvulkan.so.1.3.275` 在树里是有的，
ICD 也在，所以不是「找不到」）。

### 2.4 结论与归属

- 运行时侧无解：`libld.so` 这层能做的只有让 libvulkan 可见，而现在的问题不在可见性。
- 要吃 GPU 画布得换 LibreOffice 构建（自建时打开 Skia 的 Vulkan 后端并在 VCL 里暴露配置项），
  或改 LO 源码里 `SkiaHelper::isVulkanAvailable()` 的平台分支。
- 因此这条**不进 0.0.39**，仍归 0.0.40，原因按本节重写。

### 2.5 顺手记下的两个坑（以后测 LO 会遇到）

1. `DISPLAY=:0` + `GDK_BACKEND=x11` 起不来：`Authorization required, but no authorization protocol
   specified` / `X11 error: Can't open display`——Xwayland 要 Xauthority，guest 里没有那份 cookie。
   正确姿势是不设 `DISPLAY`、`GDK_BACKEND=wayland`，跟会话里一致。
2. 上一轮被 `pkill` 掉的 soffice 会留下 profile 锁，下次启动弹
   "Another instance of LibreOffice is accessing your personal settings"。测试前要清
   `~/.config/libreoffice/4/.lock` 与 `4/user/.lock`。
3. `/usr/bin/soffice` 是 shell 脚本，`/usr/lib/libreoffice/program/soffice.bin` 才是 ELF；
   用 loader 直接跑脚本会报 `invalid ELF header`。

---

## 3 · 桌面里为什么拿不到 root（2026-12-01 补测）

会话以 `husk`(1000) 跑，两条提权路都不通：

| 路 | 现象 | 结论 |
|---|---|---|
| `sudo`（发行版本体） | 先 `PAM account management error: Socket operation on non-socket`（PAM 里 pam_systemd/审计要 `/dev/log`、`/run/systemd`），把 `/etc/pam.d/sudo` 换成 `pam_rootok`+`pam_permit` 后变成 `sudo: effective uid is not 0, is /usr/bin/sudo on a file system with the 'nosuid' option set` | **本体修不好**：sudo 靠 setuid 提权，本域里 root 就是 Android 应用 uid，setuid 位不起作用。**但它不需要本体**——见下面的接法 |
| `su` | `husk-su: password authentication is not available inside this container (only root may switch to another account)`（`runtime/crates/su/src/main.rs:238` 的策略） | **可以放开**：这是我们自己写的策略，而 guest 里的 uid 全部由 shim 模拟，husk→root 没有任何真实提权 |

改法（0.0.39 内落地）：只允许切到 root，侧向切换仍拒绝。真机验证
`su husk -c 'su -c id'` → `uid=0(root) gid=0(root)`。

### 3.1 · sudo 接在 husk-su 上（同一个二进制，两套参数表）

桌面里所有"要管理员"的按钮、apt 前端、第三方安装脚本都硬编码 `sudo`，光放开 `su`
不够。做法不是修 sudo 本体（那条死路上面已经量过），而是让 `sudo` 变成 husk-su 的
另一种拼写：`install-husk.sh` 把 `/usr/bin/sudo` 挪成 `sudo.shadow` 后软链到
`husk-su`，`crates/su/src/main.rs` 按 `argv[0]`（或包装脚本带的 `HUSK_SUDO=1`）切到
`parse_sudo`，按 sudo 的参数表解析：

* 位置参数一律是命令，用户只来自 `-u/--user`；
* `VAR=value` 在命令前是环境赋值，不进 argv；
* 短选项可连写（`-Eu root`、`-Hn`）；`-i` 登录 shell、`-s` 当前 shell、`-l` 列策略、
  `-v/-k/-K/-n/-S/-H` 接受但无操作（本来就没有密码）；
* 保留 `SUDO_USER` / `SUDO_UID` / `SUDO_GID` / `SUDO_COMMAND`——脚本靠它们判断
  "我是不是已经在特权上下文里"；`HUSK_SUDO` 在 exec 前从环境里删掉，避免漏给子进程。

真机（RMX3357，husk 身份，2026-12-01 18:0x）：

```
$ su husk -c 'sudo id'
uid=0(root) gid=0(root) groups=0(root),27(sudo)
$ su husk -c 'sudo sh -c "id -u"; sudo sh -c "cat /etc/shadow | wc -l"'
0
27
$ su husk -c 'sudo FOO=sudores env | grep -E "^FOO=|^SUDO_"'
SUDO_USER=husk  SUDO_UID=1000  SUDO_GID=1000  SUDO_COMMAND=env  FOO=sudores
$ su husk -c 'echo "echo shell-ok uid=$(id -u); exit" | sudo -s'
shell-ok uid=0
$ su husk -c 'sudo apt-get update -qq; echo rc=$?'
rc=0
$ su husk -c 'sudo -u nobody id'
sudo: password authentication is not available inside this container (only root,
or the account itself, may switch to a non-root account)   # 侧向切换仍拒
$ su husk -c 'sudo'      # 无命令
usage: sudo [-EHnS] [-u user] command [arg ...]            # rc=1
```

`sudo -s -c '…'` 也认（不是 sudo 的选项，但一堆脚本按 su 的肌肉记忆这么写）。

两条接法都验过：软链形态（`usr/bin/sudo -> husk-su`）和包装脚本形态
（`HUSK_SUDO=1 exec /usr/sbin/husk-su "$@"`，给已装好的树用 `install-su.sh` 补），
行为一致。

另外确认两件容易误判的事：

- 终端上面那两行不是错误，是 `/etc/bash.bashrc` 第 45–53 行给 `sudo` 组的登录提示
  （`To run a command as administrator (user "root"), use "sudo <command>"`），纯文字，不拦任何操作。
- 下载不需要 root：husk 身份下 `wget https://deb.debian.org/` 直接拿到 HTML；树里没有 `curl`，
  有 `wget` 和 `apt-get`。需要写系统目录的操作（`apt install`）才需要 root。
