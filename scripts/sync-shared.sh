#!/usr/bin/env bash
# Copy the files that the three templates share from CJ-PY-TEMPLATES, which owns them.
#
#   scripts/sync-shared.sh           copy them from the commit in shared-ref.txt
#   scripts/sync-shared.sh <ref>     move to the latest commit of a branch or tag, then copy
#   scripts/sync-shared.sh --check   change nothing; fail when a copy differs
#
# SHARED_SOURCE is another place to read that repository from, such as a local checkout.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
source_repo="${SHARED_SOURCE:-https://github.com/cjgalvisc96/CJ-PY-TEMPLATES.git}"
check=false ref=""
case "${1:-}" in
  --check) check=true ;;
  -*) echo "sync-shared: unknown option $1" >&2; exit 2 ;;
  *) ref="${1:-}" ;;
esac

workdir="$(mktemp -d "${TMPDIR:-/tmp}/sync-shared.XXXXXX")"
trap 'rm -rf "$workdir"' EXIT
git init --quiet "$workdir"
git -C "$workdir" fetch --quiet --depth 1 "$source_repo" "${ref:-$(cat shared-ref.txt)}"
git -C "$workdir" -c advice.detachedHead=false checkout --quiet FETCH_HEAD

different=0
while IFS= read -r file; do
  case "$file" in ""|"#"*) continue ;; esac
  [ -f "$workdir/$file" ] || { echo "sync-shared: not in CJ-PY-TEMPLATES: $file" >&2; exit 1; }
  if cmp --silent "$workdir/$file" "$file"; then continue; fi
  different=$((different + 1))
  if $check; then
    echo "differs: $file" >&2
  else
    mkdir -p "$(dirname "$file")"
    cp "$workdir/$file" "$file"
    echo "copied: $file"
  fi
done < "$workdir/shared-files.txt"

if $check; then
  [ "$different" = 0 ] || {
    echo "Edit shared files in CJ-PY-TEMPLATES, then run: task sync:shared REF=<branch>" >&2
    exit 1
  }
  echo "The shared files match CJ-PY-TEMPLATES."
else
  git -C "$workdir" rev-parse HEAD > shared-ref.txt
  echo "$different shared files changed."
fi
