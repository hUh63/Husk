#!/system/bin/sh
# usage: bench-ld.sh <loader>
LD=$1
F=/data/user/0/com.linuxhub.myth/files/linux
R=$F/distributions/ubuntu-24.04/rootfs
LP="$R/lib/aarch64-linux-gnu:$R/usr/lib/aarch64-linux-gnu:$R/usr/lib:$R/lib:$R/usr/lib/aarch64-linux-gnu/mesa"
cd $R || exit 1
exec $LD --library-path "$LP" usr/bin/env -i \
  HOME=/home/husk USER=husk LOGNAME=husk SHELL=/bin/bash \
  PATH=/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin \
  LANG=C.UTF-8 TERM=xterm-256color \
  NR_ROOTFS=$R NR_LD=$LD NR_LIBRARY_PATH="$LP" \
  NR_SIGSYS=enosys GLIBC_TUNABLES=glibc.pthread.rseq=0 \
  /usr/bin/python3 -c '
import os, time
os.chdir("/etc")
def bench(fn, n=20000):
    t = time.perf_counter()
    for _ in range(n):
        fn()
    return (time.perf_counter() - t) / n * 1e6
best = {}
for name, fn in [
    ("stat_abs", lambda: os.stat("/etc/hostname")),
    ("stat_rel", lambda: os.stat("hostname")),
    ("getpid",   lambda: os.getpid()),
]:
    best[name] = min(bench(fn) for _ in range(3))
for k, v in best.items():
    print("%s %.2f us/op" % (k, v))
'
