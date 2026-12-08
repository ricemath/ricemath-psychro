Mutants not caught before this row: 1; killed by this row: 1; equivalent: 0.

| Location | Mutation | Status | Evidence |
|---|---|---|---|
| `src/batch.rs:65:9`, `<impl fmt::Display for BatchError>::fmt` | Replace the body with `Ok(Default::default())` | Killed | The mutant writes an empty message; `tests/mutants_8_batch.rs` checks the exact text `` length of `<argument>` is <found>, expected <expected> `` for a directly built error and for the error that `batch::dry_air_density` returns, so all three tests fail with the mutant. |

No mutant of this file is listed as equivalent.

Verification: the mutation was applied by hand to `src/batch.rs`, the three
tests of `tests/mutants_8_batch.rs` failed (the message was the empty string),
and the change was undone. With the real code the three tests pass.
