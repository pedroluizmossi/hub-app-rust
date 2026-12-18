#!/usr/bin/env bash
# Prints the next release version (without the `v`) from the commits since the last release
# tag, or nothing when none of them asks for a release. Used by .github/workflows/release.yml.
#
#   tools/next-version.sh [commit]     # default HEAD
#
# Rules (Conventional Commits, read from each commit's subject and body):
#   breaking (`feat!:`, `fix(x)!:`, a `BREAKING CHANGE:` line) → major; minor while under 1.0
#   feat → minor
#   fix, perf → patch
#   anything else (docs, ci, chore, build, refactor, test, style, merges) → no release
#
# The last release is the highest `vX.Y.Z` tag reachable from the commit; pre-release tags
# (`v0.6.0-rc1`) don't count. With no tag at all, nothing is printed.
set -euo pipefail

target="${1:-HEAD}"

last=$(git tag --merged "$target" --list 'v[0-9]*' | grep -E '^v[0-9]+\.[0-9]+\.[0-9]+$' |
    sort -V | tail -n 1 || true)
[[ -n "$last" ]] || exit 0

IFS=. read -r major minor patch <<< "${last#v}"

# 0 nothing, 1 patch, 2 minor, 3 breaking
level=0
while read -r sha; do
    subject=$(git log -1 --format=%s "$sha")
    body=$(git log -1 --format=%b "$sha")
    if [[ "$subject" =~ ^[a-z]+(\([^\)]*\))?!: ]] || grep -qE '^BREAKING[ -]CHANGE:' <<< "$body"; then
        level=3
    elif [[ "$subject" =~ ^feat(\([^\)]*\))?: ]]; then
        level=$(( level > 2 ? level : 2 ))
    elif [[ "$subject" =~ ^(fix|perf)(\([^\)]*\))?: ]]; then
        level=$(( level > 1 ? level : 1 ))
    fi
done < <(git rev-list --no-merges "$last..$target")

case "$level" in
    0) exit 0 ;;
    1) patch=$((patch + 1)) ;;
    2) minor=$((minor + 1)); patch=0 ;;
    3)
        if (( major == 0 )); then
            minor=$((minor + 1)); patch=0
        else
            major=$((major + 1)); minor=0; patch=0
        fi
        ;;
esac
echo "$major.$minor.$patch"
