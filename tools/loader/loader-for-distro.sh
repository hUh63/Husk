#!/bin/sh
# Print the checked-in pristine loader input for a guest distribution.
# Keeping an input here does not provision or qualify that distribution rootfs.
#
# Single implementation: tools/loader/build-embedded-loader.sh calls this to pick
# its input, and tools/ci/test-loader-distro-selection.sh calls it to prove the
# mapping. A second copy of the table is how a 26.04 tree silently ends up built
# from the 24.04 loader.
#
#   ubuntu-24.04 (noble)    -> ld-noble2404-ld.so      [default]
#   ubuntu-26.04 (resolute) -> ld-resolute2604-ld.so
DISTRO=${1:-${DISTRO:-ubuntu-24.04}}
case "$DISTRO" in
    ubuntu-24.04|24.04|noble) printf '%s\n' ld-noble2404-ld.so ;;
    ubuntu-26.04|26.04|resolute) printf '%s\n' ld-resolute2604-ld.so ;;
    *)
        echo "loader-for-distro: unknown DISTRO '$DISTRO' (want ubuntu-24.04 or ubuntu-26.04)" >&2
        exit 1
        ;;
esac
