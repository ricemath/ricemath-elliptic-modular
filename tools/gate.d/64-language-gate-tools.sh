#!/usr/bin/env bash
set -euo pipefail

root="$PWD"
bin="$root/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done

check_missing_tool() {
  local script="$1"
  local tool="$2"
  local output
  local status
  if output="$(PATH="$bin" bash "$root/$script" 2>&1)"; then
    status=0
  else
    status=$?
  fi
  if [[ "$status" -ne 1 ]] || ! grep -Fxq "MISSING TOOL: $tool" <<<"$output"; then
    printf 'FAIL: %s returned %s or omitted its missing-tool diagnostic\n%s\n' "$script" "$status" "$output" >&2
    exit 1
  fi
}

for script_tool in \
  'kotlin/gate.sh kotlinc' \
  'php/gate.sh php' \
  'swift/gate.sh swift' \
  'vb/gate.sh dotnet'; do
  read -r script tool <<<"$script_tool"
  check_missing_tool "$script" "$tool"
done

if grep -n 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo 'FAIL: a language gate still contains a skipped-tool check' >&2
  exit 1
fi

echo 'Language gate missing-tool checks ok'
