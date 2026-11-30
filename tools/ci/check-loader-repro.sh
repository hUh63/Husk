#!/bin/sh
# Two builds of the same inputs must produce the same bytes.
#
# Why: evidence 350 §3 recorded one build of 869888 B whose publish_exe_guest()
# worked (/proc/self/exe -> /usr/bin/readlink) and another of 738816 B where it
# did not (/proc/self/exe fell back to the host loader path). Only 3 of the 38
# acceptance checks noticed, so "gate A is green" cannot be the only guard.
# A byte-diff between two builds of the same tree catches that class before it
# reaches a device (defect H37).
#
# Build both pristine loader inputs twice to exercise different glibc layouts.
# This is a host build regression, not a second supported rootfs or desktop line.
# Needs NDK. Builds into temporary OUT directories.
set -eu
ROOT=$(cd "$(dirname "$0")/../.." && pwd)
: "${NDK:?set NDK=<ndk>/bin}"
case "$NDK" in
    */bin) READELF=$NDK/llvm-readelf ;;
    *) READELF=$NDK/bin/llvm-readelf ;;
esac
export LC_ALL=C
entry_of() {
    "$READELF" --file-header "$1" | awk '/Entry point address:/ {print tolower($4)}'
}

# Guard against a hard-coded loader layout coming back.
SRC="$ROOT/runtime/crates/nr-tools/src/main.rs"
if grep -nE 'e_entry[[:space:]]*(==|!=)[[:space:]]*0x' "$SRC" >/dev/null 2>&1; then
    echo "loader repro: FAIL (hard-coded e_entry in nr-tools; the layout must be derived from the file)" >&2
    grep -nE 'e_entry[[:space:]]*(==|!=)[[:space:]]*0x' "$SRC" >&2
    exit 1
fi
for needle in "fn derive_layout" "DL_INIT_FP" "PT_GNU_PROPERTY"; do
    if ! grep -q "$needle" "$SRC"; then
        echo "loader repro: FAIL (nr-tools lost '$needle')" >&2
        exit 1
    fi
done

for DISTRO in ubuntu-24.04 ubuntu-26.04; do
    A=$(mktemp -d)
    B=$(mktemp -d)
    trap 'rm -rf "$A" "$B"' EXIT
    OUT="$A" DISTRO="$DISTRO" sh "$ROOT/tools/loader/build-embedded-loader.sh" >"$A/build.log" 2>&1 || {
        echo "loader repro: FAIL ($DISTRO first build failed; see $A/build.log)" >&2
        tail -20 "$A/build.log" >&2
        exit 1
    }
    OUT="$B" DISTRO="$DISTRO" sh "$ROOT/tools/loader/build-embedded-loader.sh" >"$B/build.log" 2>&1 || {
        echo "loader repro: FAIL ($DISTRO second build failed; see $B/build.log)" >&2
        tail -20 "$B/build.log" >&2
        exit 1
    }
    [ -f "$A/libld.so" ] && [ -f "$B/libld.so" ] || {
        echo "loader repro: FAIL ($DISTRO build did not produce libld.so in OUT)" >&2
        exit 1
    }
    input=$(sh "$ROOT/tools/loader/loader-for-distro.sh" "$DISTRO")
    expected_entry=$(entry_of "$ROOT/tools/loader/$input")
    entry=$(entry_of "$A/libld.so")
    if [ -z "$entry" ] || [ "$entry" != "$expected_entry" ]; then
        echo "loader repro: FAIL ($DISTRO entry $entry, want $expected_entry)" >&2
        exit 1
    fi
    headers=$("$READELF" --program-headers "$A/libld.so")
    if printf '%s\n' "$headers" | grep -q GNU_PROPERTY; then
        echo "loader repro: FAIL ($DISTRO still advertises PT_GNU_PROPERTY)" >&2
        exit 1
    fi
    sa=$(sha256sum "$A/libld.so" | cut -d' ' -f1)
    sb=$(sha256sum "$B/libld.so" | cut -d' ' -f1)
    size=$(wc -c <"$A/libld.so" | tr -d ' ')
    if [ "$sa" != "$sb" ]; then
        echo "loader repro: FAIL ($DISTRO non-deterministic build: $sa vs $sb, $size B)" >&2
        exit 1
    fi
    echo "loader repro: PASS $DISTRO ($sa, $size B, entry $entry, no PT_GNU_PROPERTY)"
    rm -rf "$A" "$B"
    trap - EXIT
done
