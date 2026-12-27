#!/usr/bin/env bash
# Print one version's section of CHANGELOG.md (without its heading): the release notes.
#
#   scripts/changelog-notes.sh 0.3.0
#   scripts/changelog-notes.sh Unreleased
set -euo pipefail
[[ $# -eq 1 ]] || { echo "usage: scripts/changelog-notes.sh <version|Unreleased>" >&2; exit 1; }
cd "$(dirname "$0")/.."
awk -v v="${1#v}" '
    /^## \[/ { if (on) exit; on = index($0, "## [" v "]") == 1; next }
    /^\[[^]]*\]: / { if (on) exit }
    on { print }
' CHANGELOG.md | sed -e '/./,$!d' | awk '{ a[NR] = $0 } END { n = NR; while (n > 0 && a[n] == "") n--; for (i = 1; i <= n; i++) print a[i] }'
