#!/bin/sh
# Download the library of Oracle that the driver needs (Instant Client Basic Lite) into a folder:
#
#   scripts/oracle-client.sh .oracle     then run programs with LD_LIBRARY_PATH=.oracle
#
# Its licence (BASIC_LITE_LICENSE, kept next to it) is Oracle's, not an open-source one.
set -eu

release=2326200 version=23.26.2.0.0
case "$(uname -s)-$(uname -m)" in
  Linux-x86_64) arch=x64 sum=c5e97765e633ad02597b8274c35efe5c10bd249a3285e34ee58fa7b318243225 ;;
  Linux-aarch64) arch=arm64 sum=1de02a6d7a56cbbd5f6a4f6ddfc5b66340dc0cbf42b1e2ea80975f35c4c2ccd0 ;;
  *) echo "Only for Linux. Elsewhere, install Instant Client from oracle.com." >&2; exit 1 ;;
esac

mkdir -p "$1"
target=$(cd "$1" && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
curl -fsSL --retry 3 -o "$work/client.zip" \
  "https://download.oracle.com/otn_software/linux/instantclient/$release/instantclient-basiclite-linux.$arch-$version.zip"
echo "$sum  $work/client.zip" | sha256sum --check --quiet
unzip -q "$work/client.zip" -d "$work"
cd "$work"/instantclient_*
cp libclntsh.so.23.1 libclntshcore.so.23.1 libnnz.so libociicus.so legacy.so BASIC_LITE_LICENSE "$target"
ln -sf libclntsh.so.23.1 "$target/libclntsh.so"

# The client also needs libaio, under the name it had before Debian 13 and Ubuntu 24.04.
for libaio in /usr/lib/*/libaio.so.1t64 /usr/lib/*/libaio.so.1 /usr/lib64/libaio.so.1; do
  [ -e "$libaio" ] || continue
  cp -L "$libaio" "$target/libaio.so.1"
  exit 0
done
echo "libaio is missing: install the package libaio1t64 (Debian, Ubuntu) or libaio." >&2
exit 1
