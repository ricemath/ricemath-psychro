# Lint of the languages other than Rust and Python, in one script.
step "lint script: test with a false linter"
sh tests/lint_script/check.sh
step "lint script: tools/lint.sh --all"
sh tools/lint.sh --all
