# Worker notes: PSYCHRO-CAPI-MUTANTS-18-ERROR-CODE

Plan: the one missed mutant (delete arm `ErrorKind::NoConvergence` in `error_code`) is the same
one rows 16 and 17 listed as equivalent. Check that the reachability facts still hold, add a
small supporting test file (indirect solver exports), write
docs/mutants/capi-18-error-code.md, run cargo mutants and tools/gate.sh.

- Checked: `Error::new` is still pub(crate); `bisect` in src/system.rs is the only producer; si32/ip32 have no own solver.
- Wrote capi/tests/mutants_18_error_code.rs (2 tests, pass in 0.00 s) and the mutant document.
- Next: cargo mutants on capi/src/lib.rs, then tools/gate.sh.
