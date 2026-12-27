#!/usr/bin/env bash
# Cut a Trackking release: bump the version in Cargo.toml (and Cargo.lock), turn the
# changelog's Unreleased section into the new version's, check that everything builds,
# passes tests and clippy, then commit and tag vX.Y.Z.
#
#   scripts/release.sh patch        # 0.1.0 -> 0.1.1
#   scripts/release.sh minor        # 0.1.0 -> 0.2.0
#   scripts/release.sh major        # 0.1.0 -> 1.0.0
#   scripts/release.sh 0.3.0        # explicit version
#   scripts/release.sh -n minor     # dry run: show what would happen, change nothing
#
# Nothing is pushed; the script prints the push command at the end.
set -euo pipefail

die() { echo "release: $*" >&2; exit 1; }

dry_run=false
if [[ "${1:-}" == "-n" || "${1:-}" == "--dry-run" ]]; then
    dry_run=true
    shift
fi
[[ $# -eq 1 ]] || die "usage: scripts/release.sh [-n] <patch|minor|major|X.Y.Z>"

cd "$(git rev-parse --show-toplevel)"
command -v cargo >/dev/null || PATH="/opt/homebrew/opt/rustup/bin:$PATH"
command -v cargo >/dev/null || die "cargo not found"

# current version: the first `version = "..."` line (the [package] one)
current=$(awk -F'"' '/^version *= *"/ { print $2; exit }' Cargo.toml)
[[ "$current" =~ ^([0-9]+)\.([0-9]+)\.([0-9]+)$ ]] || die "can't read version from Cargo.toml"
major=${BASH_REMATCH[1]} minor=${BASH_REMATCH[2]} patch=${BASH_REMATCH[3]}

case "$1" in
    patch) new="$major.$minor.$((patch + 1))" ;;
    minor) new="$major.$((minor + 1)).0" ;;
    major) new="$((major + 1)).0.0" ;;
    *)
        [[ "$1" =~ ^v?([0-9]+\.[0-9]+\.[0-9]+)$ ]] || die "not a version: $1"
        new=${BASH_REMATCH[1]}
        ;;
esac
tag="v$new"

# the new version must be higher than the current one
newer=$(printf '%s\n%s\n' "$current" "$new" | sort -t. -k1,1n -k2,2n -k3,3n | tail -1)
[[ "$new" != "$current" && "$newer" == "$new" ]] || die "$new is not newer than $current"
git rev-parse -q --verify "refs/tags/$tag" >/dev/null && die "tag $tag already exists"
[[ -z "$(git status --porcelain)" ]] || die "working tree not clean: commit or stash first"
# the changelog must say what is in the release
[[ -f CHANGELOG.md ]] || die "CHANGELOG.md is missing"
grep -q '^## \[Unreleased\]' CHANGELOG.md || die "CHANGELOG.md has no '## [Unreleased]' section"
unreleased=$(scripts/changelog-notes.sh Unreleased)
grep -q '^- ' <<<"$unreleased" || die "CHANGELOG.md: nothing under [Unreleased]; describe the release first"
grep -q "^## \[$new\]" CHANGELOG.md && die "CHANGELOG.md already has a section for $new"
branch=$(git rev-parse --abbrev-ref HEAD)
[[ "$branch" == "main" ]] || echo "release: note: releasing from branch '$branch', not main"

echo "release: $current -> $new (tag $tag) on $branch"
if $dry_run; then
    echo "release: dry run: would update Cargo.toml + Cargo.lock, date the changelog's"
    echo "         Unreleased section as $new, run tests and clippy,"
    echo "         commit \"Release $new\" and tag $tag. Release notes:"
    sed 's/^/    /' <<<"$unreleased"
    exit 0
fi

# from here on, undo the version edit if anything fails
restore() {
    git checkout -q -- Cargo.toml Cargo.lock CHANGELOG.md
    die "failed; Cargo.toml, Cargo.lock and CHANGELOG.md restored"
}
trap restore ERR

awk -v new="$new" '!done && /^version *= *"/ { sub(/"[^"]*"/, "\"" new "\""); done = 1 } { print }' \
    Cargo.toml > Cargo.toml.tmp && mv Cargo.toml.tmp Cargo.toml

# changelog: Unreleased becomes "[new] - date" under a fresh, empty Unreleased; the compare
# links at the bottom move on
today=$(date +%Y-%m-%d)
awk -v new="$new" -v old="$current" -v today="$today" '
    /^## \[Unreleased\]/ && !s { print; print ""; print "## [" new "] - " today; s = 1; next }
    /^\[Unreleased\]: / && !l {
        url = $2; sub(/compare\/.*/, "", url)
        print "[Unreleased]: " url "compare/v" new "...HEAD"
        print "[" new "]: " url "compare/v" old "...v" new
        l = 1; next
    }
    { print }
    END { if (!s || !l) exit 1 }' CHANGELOG.md > CHANGELOG.md.tmp && mv CHANGELOG.md.tmp CHANGELOG.md

echo "release: building and testing..."
cargo build --release --quiet          # also updates Cargo.lock's entry for trackking
cargo test --quiet
cargo clippy --quiet --all-targets -- -D warnings

git add Cargo.toml Cargo.lock CHANGELOG.md
git commit -q -m "Release $new"
git tag -a "$tag" -m "Trackking $new"
trap - ERR
cargo build --release --quiet          # rebuild so the binary carries the new tag's version

echo "release: tagged $tag ($(git rev-parse --short HEAD)); the binary reports: $(target/release/trackking --version)"
if git remote | grep -q .; then
    echo "release: publish with: git push --follow-tags"
else
    echo "release: no git remote yet; add one, then: git push --follow-tags"
fi
