Inspect SONAME test and release workflow against the reported clippy failure.
Preserve test coverage and the existing Linux/macOS missing-library error behavior.
Make the smallest scoped correction, then run focused checks for the changed files.
Confirmed cross CI builds the C library before emulated tests; release CI builds it before Linux workspace tests.
Changed the skip diagnostic to write through locked stdout, avoiding clippy's print_stdout lint.
