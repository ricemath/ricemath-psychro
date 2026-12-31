I will correct the reported possibly unbound variable in tools/gen_capi.py.
I will inspect repository rules and the generator control flow before editing.
I will preserve generated API behavior and run focused generation and lint checks.
The full gate is reserved for the factory under this session's instructions.
Moved out_names before the helper branch; Pyright reports zero errors, generator --check passes unchanged, and Ruff passes. Next: focused C API tests and Rust checks.
