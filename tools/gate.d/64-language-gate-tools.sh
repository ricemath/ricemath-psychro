#!/usr/bin/env bash
set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
path="$bin"
failed=0

check_missing_tool() {
  local script="$1" tool="$2" output status
  set +e
  output="$(PATH="$path" bash "$script" 2>&1)"
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" <<< "$output"; then
    printf 'language gate tool check failed: %s (status %s)\n' "$script" "$status" >&2
    failed=1
  fi
}

for script_tool in 'kotlin/gate.sh kotlinc' 'php/gate.sh php' 'swift/gate.sh swift' 'vb/gate.sh dotnet'; do
  read -r script tool <<< "$script_tool"
  check_missing_tool "$script" "$tool"
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo 'language gate scripts contain a skipped check' >&2
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo 'Language gate scripts fail with named missing tools'
