# 392：`/proc/version` 的 stat/statx 与 LibreOffice 启动

日期：2026-12-02 · 设备：RMX3357 / MT6893 / Android 13

## 结论

Husk 已经合成 `/proc/version`、`/proc/sys/kernel/osrelease` 的读取内容；但
`oosplash` 在启动前还会对 `/proc/version` 做 `stat()`，coreutils 9 则优先走
`statx()`。只接管 `open()`/`newfstatat()` 不足以让这些调用看到同一个文件。

本轮把这两个合成文件接到 `stat_like()` 与 `statx()`：

- `virt_open()` 造出只读 memfd；
- 通过 `/proc/self/fd/<fd>` 对同一个描述符执行 `fstat()` / `statx()`；
- 返回值与普通文件一致后关闭 fd。

## 真机输出

设备上原子替换 loader：

```text
$ sha256sum files/linux/husk/libld.so
d8236d0200feb8fd10e2c598d2456f5aa852e4b7d5670acf0971986b7911f695
```

验证：

```text
$ sh files/linux/q.sh "stat -c %F:%s /proc/version; head -1 /proc/version; stat -c %F:%s /proc/sys/kernel/osrelease"
regular file:34
Linux version 4.19.191+ (Android)
regular file:10
rc=0
```

同一设备上 LibreOffice 的启动器不再被 `/proc not mounted` 拦住：

```text
$ sh files/linux/q.sh '/usr/lib/libreoffice/program/oosplash --version'
LibreOffice 24.2.7.2 420(Build:2)
oosplash_rc=0
```

## 备注

`/proc/version` 不再暴露宿主内核的完整 build 字符串；它只保留 `uname()` 给出的
release，并明确标注 `(Android)`。这符合容器视图，也足够通过 `/proc` 挂载探测。
