#!/usr/bin/env bash
# Installs a Temurin JDK 25 on a GitHub runner and puts it first on PATH.
set -euo pipefail

case "$RUNNER_OS" in
  Linux) os=linux; ext=tar.gz ;;
  macOS) os=mac; ext=tar.gz ;;
  Windows) os=windows; ext=zip ;;
  *) echo "unknown runner OS $RUNNER_OS" >&2; exit 1 ;;
esac
case "$(uname -m)" in
  x86_64 | AMD64) arch=x64 ;;
  arm64 | aarch64) arch=aarch64 ;;
  *) arch=x64 ;;
esac

dest="$RUNNER_TEMP/jdk25"
mkdir -p "$dest"
archive="$RUNNER_TEMP/jdk25.$ext"
curl -fsSL -o "$archive" "https://api.adoptium.net/v3/binary/latest/25/ga/$os/$arch/jdk/hotspot/normal/eclipse"
if [[ "$ext" == zip ]]; then
  python -m zipfile -e "$archive" "$dest"
else
  tar -xzf "$archive" -C "$dest"
fi
home=$(find "$dest" -maxdepth 1 -mindepth 1 -type d | head -n 1)
if [[ "$os" == mac ]]; then home="$home/Contents/Home"; fi
echo "JAVA_HOME=$home" >> "$GITHUB_ENV"
echo "$home/bin" >> "$GITHUB_PATH"
"$home/bin/java" -version
