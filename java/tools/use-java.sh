#!/usr/bin/env bash
# Use a runner-provided JDK with the final Foreign Function and Memory API.
set -euo pipefail
for variable in JAVA_HOME_25_X64 JAVA_HOME_25_ARM64; do
  candidate=${!variable:-}
  if [[ -n "$candidate" && -x "$candidate/bin/javac" ]]; then
    echo "JAVA_HOME=$candidate" >> "$GITHUB_ENV"
    echo "$candidate/bin" >> "$GITHUB_PATH"
    exit 0
  fi
done
echo 'ERROR: this runner must provide JDK 25 (JAVA_HOME_25_X64 or JAVA_HOME_25_ARM64)' >&2
exit 1
