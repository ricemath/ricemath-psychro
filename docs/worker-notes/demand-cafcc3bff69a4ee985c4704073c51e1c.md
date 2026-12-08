# Worker notes: PSYCHRO-CAPI-MUTANTS-18-ERROR-CODE

Plan: the one missed mutant (delete arm `ErrorKind::NoConvergence` in `error_code`) is the same
one rows 16 and 17 listed as equivalent. Check that the reachability facts still hold, add a
small supporting test file (indirect solver exports), write
docs/mutants/capi-18-error-code.md, run cargo mutants and tools/gate.sh.

- Checked: `Error::new` is still pub(crate); `bisect` in src/system.rs is the only producer; si32/ip32 have no own solver.
- Wrote capi/tests/mutants_18_error_code.rs (2 tests, pass in 0.00 s) and the mutant document.
- Next: cargo mutants on capi/src/lib.rs, then tools/gate.sh.
- 2026-12-08T09:57:44Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T09:58:45Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T09:59:45Z launcher: no commit for 60 s; 240 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T10:00:46Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T10:01:46Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T10:02:47Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T10:03:47Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- 2026-12-08T10:04:48Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: capi/tests/mutants_18_error_code.rs, docs/mutants/capi-18-error-code.md, docs/worker-notes/demand-cafcc3bff69a4ee985c4704073c51e1c.md.
- cargo mutants needed a permission prompt, so it was not run. Fallback: deleted the arm by hand, all capi tests passed (mutant survives, as documented), restored the arm (git diff of capi/src empty).
- tools/gate.sh: last line GATE GREEN. Done.
