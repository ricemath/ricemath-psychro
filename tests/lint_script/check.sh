#!/bin/sh
# Test of tools/lint.sh in a temporary git repository with two language folders and a false linter.
set -eu
here=$(cd "$(dirname "$0")/../.." && pwd)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/bin" "$tmp/repo/tools" "$tmp/repo/go" "$tmp/repo/perl/lib" "$tmp/repo/perl/t"
cp "$here/tools/lint.sh" "$tmp/repo/tools/lint.sh"
# False linters: they pass, except golangci-lint, which fails when go/bad exists.
for tool in gofmt go perlcritic podchecker; do printf '#!/bin/sh\nexit 0\n' >"$tmp/bin/$tool"; done
printf '#!/bin/sh\n[ ! -e bad ]\n' >"$tmp/bin/golangci-lint"
chmod +x "$tmp/bin/"*
cd "$tmp/repo"
: >go/a.go
: >perl/lib/A.pm
git init -q .
git add -A
git -c user.name=t -c user.email=t@example.invalid commit -q -m base
git update-ref refs/remotes/origin/main HEAD
run() { PATH="$tmp/bin:$PATH" HOME="$tmp" sh tools/lint.sh "$@" 2>&1; }

# A clean branch names no language.
out=$(run)
case "$out" in *"lint:"*) echo "FAIL: a clean branch names a language: $out"; exit 1 ;; esac

# A new file that is not in git: only this language.
: >go/new.go
out=$(run)
case "$out" in *"lint: go is done"*) ;; *) echo "FAIL: go not linted: $out"; exit 1 ;; esac
case "$out" in *perl*) echo "FAIL: perl linted: $out"; exit 1 ;; esac

# A finding: exit 1 and the language is named.
: >go/bad
if out=$(run); then echo "FAIL: a finding gave exit 0"; exit 1; fi
case "$out" in *"lint: go has findings"*) ;; *) echo "FAIL: language not named: $out"; exit 1 ;; esac

# A missing tool is an error.
rm "$tmp/bin/golangci-lint" go/bad
if out=$(PATH="$tmp/bin:/usr/bin:/bin" HOME="$tmp" sh tools/lint.sh go 2>&1); then echo "FAIL: a missing tool passed"; exit 1; fi
echo "lint script test: ok"
