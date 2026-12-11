Mutants missed before this row: 1; killed by this row: 0; equivalent: 1.

| Location | Mutation | Reason |
|---|---|---|
| `capi/src/lib.rs:33:9`, `error_code` | Delete the `ErrorKind::NoConvergence` match arm | The only core source of `NoConvergence` is `bisect` in `src/system.rs`, which stops on a bracket of 1e-14 or on adjacent floats long before its 200-iteration cap for every bracket the exported functions pass, and `Error::new` is `pub(crate)` so no C-API test can build the error. |

The kind-name and mask checks for all kinds are in `capi/tests/mutants_20_error_code.rs`.
