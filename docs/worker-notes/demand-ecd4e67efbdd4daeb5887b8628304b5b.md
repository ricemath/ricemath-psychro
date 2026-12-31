I will correct the reported possibly unbound variable in tools/gen_capi.py.
I will inspect repository rules and the generator control flow before editing.
I will preserve generated API behavior and run focused generation and lint checks.
The full gate is reserved for the factory under this session's instructions.
Moved out_names before the helper branch; Pyright reports zero errors, generator --check passes unchanged, and Ruff passes. Next: focused C API tests and Rust checks.
Rust fmt and C API Clippy pass. mw-test failed before execution because it passed a Python test path to Cargo; running the selected Rust tests directly instead.
Finished: C API number_forms (5 tests), number_forms_generated (259 tests), and refactory_fixture_bits (3 tests) pass; lint inventory remains 4. Pyright, Ruff, generator --check, Rust fmt and C API Clippy pass. Full gate remains for factory verification.
