#!/bin/sh
# Guard the per-distribution loader selection.
#
# Each glibc input has its own ld.so; the patcher checks its instruction sites.
# This does not provision a second distribution tree. This test
# covers the three ways that can silently rot:
#   1. the distro -> loader table drifting (one implementation, exercised here),
#   2. an input file disappearing or the two inputs becoming the same file,
#   3. the Makefile no longer passing DISTRO through - the build would then
#      quietly produce a 24.04 loader for a 26.04 tree.
set -eu
cd "$(dirname "$0")/../.."
fail=0
say() { printf '%s\n' "$*"; }

expect_loader() { # <distro> <expected file>
    got=$(sh tools/loader/loader-for-distro.sh "$1" 2>/dev/null) || got="<error>"
    if [ "$got" != "$2" ]; then
        say "loader distro: FAIL ($1 -> $got, want $2)"
        fail=1
    fi
}
expect_loader ubuntu-24.04 ld-noble2404-ld.so
expect_loader ubuntu-26.04 ld-resolute2604-ld.so
expect_loader 24.04 ld-noble2404-ld.so
expect_loader noble ld-noble2404-ld.so
expect_loader 26.04 ld-resolute2604-ld.so
expect_loader resolute ld-resolute2604-ld.so
if [ "$(DISTRO= sh tools/loader/loader-for-distro.sh)" != ld-noble2404-ld.so ]; then
    say "loader distro: FAIL (default is not noble)"
    fail=1
fi
if [ "$(DISTRO=ubuntu-26.04 sh tools/loader/loader-for-distro.sh)" != ld-resolute2604-ld.so ]; then
    say "loader distro: FAIL (DISTRO environment ignored)"
    fail=1
fi
if sh tools/loader/loader-for-distro.sh ubuntu-25.10 >/dev/null 2>&1; then
    say "loader distro: FAIL (unknown distro accepted)"
    fail=1
fi

for f in tools/loader/ld-noble2404-ld.so tools/loader/ld-resolute2604-ld.so; do
    if [ ! -f "$f" ]; then
        say "loader distro: FAIL (missing $f)"
        fail=1
    fi
done
if [ -f tools/loader/ld-noble2404-ld.so ] && [ -f tools/loader/ld-resolute2604-ld.so ]; then
    a=$(sha256sum tools/loader/ld-noble2404-ld.so | cut -d' ' -f1)
    b=$(sha256sum tools/loader/ld-resolute2604-ld.so | cut -d' ' -f1)
    if [ "$a" = "$b" ]; then
        say "loader distro: FAIL (the two loaders are the same file)"
        fail=1
    fi
fi

# The default has to stay 24.04: every existing instruction and the 24.04 tree
# itself assume it.
if ! make -n loader 2>/dev/null | grep -q 'DISTRO="ubuntu-24.04"'; then
    say "loader distro: FAIL (make loader no longer defaults to ubuntu-24.04)"
    fail=1
fi
for d in ubuntu-24.04 ubuntu-26.04; do
    if ! make -n loader DISTRO=$d 2>/dev/null | grep -q "DISTRO=\"$d\""; then
        say "loader distro: FAIL (make loader DISTRO=$d does not pass DISTRO through)"
        fail=1
    fi
done

if [ "$fail" -eq 0 ]; then
    say "loader distro: PASS (two loader inputs, one mapping, Makefile wiring)"
fi
exit "$fail"
