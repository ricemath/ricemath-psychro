Plan: add Usage/Errors/Examples/See also to public fns 31-43 of src/si.rs (docs only). Owner goal: user-facing rustdoc. Then cargo test --doc, cargo doc, gate.
Read fns 31-43, specs, system.rs. fns are in si module only, so doctests import ricemath_psychro::si::<fn>; replace old Errors/Examples in place. Next: edit.
- 2026-12-01T18:30:26Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-34d8d20a3c784024bdbdb2cb3c096dda.md.
Docs edit applied to 13 fns. Next: doctests, cargo doc, gate.
cargo test --workspace passed (95 doctests). gate.sh stops at C lint (clang-tidy on untouched capi/*.c); cargo doc needs approval, not run. Fixed one Errors bullet; re-testing.
Final: doctests 95 ok, fmt ok. Not verified here: cargo doc link warnings, gate steps after C lint. Done.
