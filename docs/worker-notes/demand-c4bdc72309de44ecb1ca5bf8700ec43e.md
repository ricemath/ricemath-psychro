Plan: remove expect/nolint exceptions in listed files, fix code, lower baseline.txt, run gate.
Removed 3 go nolint (switch, filepath.Clean); Rust/C exceptions kept (casts, helpers, docsgen).
