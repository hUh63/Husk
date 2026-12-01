#!/bin/sh
# Guest-side installer: point `su` and `runuser` at husk-su.
#
# util-linux' su is dynamically linked, so it does pass through the shim - but
# it cannot change identity: its change of identity runs initgroups() inside
# libc, whose setgroups() never reaches the interposer (the real syscall is
# refused, uid != 0), and its PAM stack answers "su: System error". husk-su
# needs no privilege at all: identity inside this runtime is NR_FAKE_UID /
# NR_FAKE_GID, which husk-su sets before exec'ing the shell (evidence 139).
#
# dpkg-divert, not overwrite: these files belong to `util-linux`, so a plain
# replace is reverted by the next upgrade and makes `dpkg -V` complain forever.
set -e
BIN=/usr/sbin/husk-su
[ -x "$BIN" ] || { echo "install-su: $BIN missing"; exit 1; }
for t in /usr/bin/su /usr/sbin/runuser; do
    [ -e "$t" ] || continue
    if [ -f "$t" ] && head -n 1 "$t" 2>/dev/null | grep -q 'husk-su'; then
        continue  # already our wrapper
    fi
    dpkg-divert --local --rename --add "$t" >/dev/null 2>&1 || true
    printf '#!/bin/sh\nexec %s "$@"\n' "$BIN" > "$t.husk.new"
    chmod 755 "$t.husk.new"
    mv "$t.husk.new" "$t"
done
# sudo 走同一条路，但要用 sudo 的参数表，所以在包装脚本里带一个标记（shell 没有
# `exec -a`，光靠 argv[0] 分不出来）。husk-su 读到它就把自己当 sudo 解析。
S=$(command -v sudo 2>/dev/null || true)
if [ -n "$S" ] && [ -f "$S" ] && { [ -L "$S" ] || ! head -n 2 "$S" 2>/dev/null | grep -q 'HUSK_SUDO'; }; then
    [ -L "$S" ] || cp -f "$S" "$S.shadow"
    printf '#!/bin/sh\nHUSK_SUDO=1 exec %s "$@"\n' "$BIN" > "$S.husk.new"
    chmod 755 "$S.husk.new"
    mv "$S.husk.new" "$S"
    echo "sudo: installed (-> $BIN)"
fi
echo "su: installed"
