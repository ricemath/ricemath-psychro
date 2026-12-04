# PSYCHRO-CAPI-MUTANTS-6-ERROR-CODE

The missed mutant deletes the `ErrorKind::NoConvergence` arm in `capi/src/lib.rs` `error_code`. I will check whether any exported call can produce that kind. If none can, the mutant is equivalent and goes in `docs/mutants/capi-6-error-code.md`. Tests in `capi/tests/mutants_6_error_code.rs` will lock the reachable C results (kind, name, bits) against the core.

`src/system.rs::bisect` is the only producer. Its two callers use 200 iterations on brackets at most 540 degrees wide, which meet the `1.0e-14` width or midpoint-adjacency stop in about 56 halvings. `Error::new` is private, so a test cannot build this error.

Next: write the test and the equivalence note, then run the new test, `cargo mutants`, and `tools/gate.sh`.
Wrote `capi/tests/mutants_6_error_code.rs` and `docs/mutants/capi-6-error-code.md`. Running the new tests next.
The 10 new tests passed in 0.00 s. Clippy on `ricemath-psychro-capi` is clean. Next: the offline cargo-mutants sweep of `capi/src/lib.rs`.
cargo-mutants 27.1.0: 26 tested, 25 caught, 1 missed (`error_code` delete `NoConvergence`), no timeouts, about 63 s. Documented as equivalent. Next: `tools/gate.sh` with writable caches under `target/`.
Gate stopped at the wasm example diff: `FORCE_COLOR` painted the error code. `STATUS.md` was unchanged. Rerunning the gate with `FORCE_COLOR` unset.
Second `tools/gate.sh` exited 0, last line `GATE GREEN`. Production `capi/src/` is unchanged. The missed arm stays equivalent: no exported call can produce `NoConvergence`. Done.
- 2026-12-04T21:53:52Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T21:58:25Z launcher: no commit for 60 s; 664 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T21:59:26Z launcher: no commit for 60 s; 725 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T22:00:27Z launcher: no commit for 60 s; 786 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T22:01:57Z launcher: no commit for 60 s; 877 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T22:02:58Z launcher: no commit for 60 s; 937 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
- 2026-12-04T22:03:58Z launcher: no commit for 60 s; 997 s elapsed. Files changed so far: capi/tests/mutants_6_error_code.rs, docs/mutants/capi-6-error-code.md, docs/worker-notes/demand-7e8bbf593b4e4a04bc83d4cecb687992.md.
