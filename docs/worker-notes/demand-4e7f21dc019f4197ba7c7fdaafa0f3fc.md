I will inspect the existing XLL uncertainty work and the reported Rust formatting failure.
I will preserve the task scope and generated-file rules, and fix any concrete findings.
I will run focused formatting, coverage, generator and XLL replay checks; the full gate is reserved for the factory.
Formatting, generated uncertainty headers, focused Ruff and repository lint checks pass. The language inventory test and XLL replay are next.
Workspace Clippy passed. mw-test fails before execution because it passes unrelated Python paths to Cargo; direct focused Rust and XLL gate-step commands are running instead.
All 15 focused Rust inventory, binding and documentation tests passed. The cross-build and C static analysis are running; all requested Rust lint configurations are being checked.
