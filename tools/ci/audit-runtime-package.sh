#!/bin/sh
# Keep every active runtime surface on the shipped Android package id.
#
# Historical evidence and released CHANGELOG entries keep their original package
# names because they record what actually ran at that time. Live scripts and
# current documentation must never drift back to a retired package: a stale
# default can make a test read or write another installed app.
set -eu
cd "$(dirname "$0")/../.."

canonical=com.linuxhub.myth.husk
tmp=$(mktemp -d "${TMPDIR:-/tmp}/husk-package-audit.XXXXXX")
trap 'rm -rf "$tmp"' EXIT HUP INT TERM
fail=0

# Collect every com.linuxhub.*husk occurrence outside immutable history.
# TODO-*.md is a planning/field-notes file at the repo root: it names the
# black-box host the numbers were taken on. It is not part of the runtime
# tarball (make dist packages an explicit file list), so it is excluded the
# same way evidence/ and CHANGELOG are.
git grep --untracked -n -E 'com\.linuxhub\.[A-Za-z0-9_.-]*husk' \
    -- ':!docs/design/evidence/**' ':!CHANGELOG.md' ':!TODO-*.md' > "$tmp/ids" || true

# A line may contain the canonical id and an unrelated stale id. Remove the
# canonical spelling first, then reject any second com.linuxhub.*husk on it.
awk -v canonical="$canonical" '
    {
        line = $0
        gsub(canonical, "", line)
        if (line ~ /com\.linuxhub\.[A-Za-z0-9_.-]*husk/) print
    }
' "$tmp/ids" > "$tmp/noncanonical"

if [ -s "$tmp/noncanonical" ]; then
    echo "runtime package audit: noncanonical package id" >&2
    sed 's/^/  /' "$tmp/noncanonical" >&2
    fail=1
fi

check_literal() {
    file=$1
    expected=$2
    label=$3
    if ! grep -Fqx "$expected" "$file"; then
        echo "runtime package audit: $label is not pinned to $canonical" >&2
        echo "  expected in $file: $expected" >&2
        fail=1
    fi
}

check_literal Makefile 'PKG        ?= com.linuxhub.myth.husk' 'Makefile PKG default'
check_literal runtime/crates/nr-tools/src/provision.rs '    let mut app = "com.linuxhub.myth.husk".to_string();' 'nr-tools provision default'
check_literal tools/bench/bench.env 'PKG=${PKG:-com.linuxhub.myth.husk}' 'benchmark package default'

# Husk 是运行时，不是 APK：2026-11-29 起仓库里不再有 Gradle 壳。
# 一旦有人把 app/ 壳加回来，就会编出同包名的 APK，装机时能把正式应用顶掉
# （2026-11-29 真实发生过：versionCode 38 的壳装上去盖了 201 的正式包）。
if [ -e app/app/build.gradle.kts ]; then
    echo "runtime package audit: husk 仓库里又出现了 Gradle 壳 app/app/build.gradle.kts" >&2
    echo "  husk 只发行运行时包，APK 由 Linuxhub 应用仓库负责" >&2
    fail=1
fi
if git ls-files | grep -qE '^app/(app/)?build\.gradle\.kts$'; then
    echo "runtime package audit: 版本控制里仍有 Gradle 壳" >&2
    fail=1
fi

if [ "$fail" -ne 0 ]; then
    echo "runtime package audit: FAIL" >&2
    exit 1
fi

echo "runtime package audit: PASS ($canonical)"
