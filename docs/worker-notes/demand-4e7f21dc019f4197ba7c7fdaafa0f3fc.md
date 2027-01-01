I will inspect the existing XLL uncertainty work and the reported Rust formatting failure.
I will preserve the task scope and generated-file rules, and fix any concrete findings.
I will run focused formatting, coverage, generator and XLL replay checks; the full gate is reserved for the factory.
Formatting, generated uncertainty headers, focused Ruff and repository lint checks pass. The language inventory test and XLL replay are next.
Workspace Clippy passed. mw-test fails before execution because it passes unrelated Python paths to Cargo; direct focused Rust and XLL gate-step commands are running instead.
All 15 focused Rust inventory, binding and documentation tests passed. The cross-build and C static analysis are running; all requested Rust lint configurations are being checked.
Windows cross-build with warnings as errors, clang-tidy and cppcheck passed. Fixture results were regenerated for the Wine XLL replay; all requested lint variants passed.
Final: corrected the reported Rust formatting finding. All 15 focused Rust tests, generator consistency, Rust/Python lint, Windows cross-build and C analysis passed. Wine checked 14 uncertainty functions and 29675 harness assertions with zero failures. The whole gate remains reserved for factory verification.
