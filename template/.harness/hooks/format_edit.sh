#!/bin/sh
# Format the Rust file an agent just edited. Reads the tool call as JSON on stdin.
# Exit code 2 hands the problem back to the agent: the file does not parse.
file=$(grep -o '"file_path": *"[^"]*"' | head -n 1 | cut -d'"' -f4)
case $file in *.rs) ;; *) exit 0 ;; esac
[ -f "$file" ] && command -v rustfmt >/dev/null || exit 0
formatted=$(mktemp)
trap 'rm -f "$formatted"' EXIT
# From stdin, so rustfmt leaves the modules that the file declares alone.
rustfmt --edition 2024 --emit stdout <"$file" >"$formatted" || exit 2
cmp -s "$file" "$formatted" || cat "$formatted" >"$file"
