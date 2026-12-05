Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:38:9`, `error_code` | Delete match arm `ErrorKind::NoConvergence => 3` | The sole producer is `src/system.rs::bisect`, whose two production callers pass `MAX_ITERATIONS` on finite temperature brackets, so it ends by width before the cap and no exported C function receives that error; `Error::new` is `pub(crate)`, so a test outside the core crate cannot build one to reach the private `error_code`. |

`capi/tests/mutants_12_error_code.rs` pins the exact kind names and low byte for
code 3 and its neighbours, so a change to the decoder arms for kind 3 is caught.
