#!/bin/sh
# Build the no_std ownership consistency probe against the guest runtime libc.
set -eu
HERE=$(cd "$(dirname "$0")" && pwd)
if [ -z "${NDK:-}" ]; then
    case "$(uname -s)" in
        Darwin) ndk_host=darwin-x86_64 ;;
        *)      ndk_host=linux-x86_64 ;;
    esac
    NDK=${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$HOME/Library/Android/sdk}}/ndk/29.0.14206865/toolchains/llvm/prebuilt/$ndk_host
fi
LIBC_SO=${LIBC_SO:?set LIBC_SO to the guest runtime libc.so.6}
[ -x "$NDK/bin/clang" ] || { echo "missing clang: $NDK/bin/clang" >&2; exit 1; }
[ -f "$LIBC_SO" ] || { echo "missing guest libc: $LIBC_SO" >&2; exit 1; }
rustc --target aarch64-unknown-linux-gnu \
    -C linker="$NDK/bin/clang" \
    -C link-arg=--target=aarch64-linux-gnu \
    -C link-arg=-nostdlib \
    -C link-arg=-nostartfiles \
    -C link-arg=-pie \
    -C link-arg=-Wl,--dynamic-linker=/lib/ld-linux-aarch64.so.1 \
    -C link-arg=-Wl,-e,_start \
    -C link-arg=-Wl,--no-as-needed \
    -C link-arg="$LIBC_SO" \
    -C panic=abort \
    -C opt-level=2 \
    -o "$HERE/owner-probe" "$HERE/owner-probe.rs"
file "$HERE/owner-probe"
