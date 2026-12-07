Mutants missed before this row: 38; killed by this row: 0; equivalent: 38.

Locations refer to `src/simd/aarch64.rs` at the head of this row; `src/` is unchanged.
`cargo mutants --list -p ricemath-psychro -f src/simd/aarch64.rs` gives the same 38
mutants at the same lines and columns as the row text.

Two code facts make every one of these 38 mutants equal to the real code for the test
suite:

- **A. Not compiled on the mutation host.** `src/simd/mod.rs:9` declares `mod aarch64`
  only under `#[cfg(all(target_arch = "aarch64", target_feature = "neon"))]`. On an
  `x86_64` host (where the mutation run was made) the whole file, with its test module, is
  not built, so no test can execute a mutated line. A test in `tests/mutants_2_aarch64.rs`
  cannot reach it either, because the module is private and not built.
- **B. Test code, not library code.** Lines 101 to the end of the file are
  `#[cfg(all(test, feature = "std"))] mod tests`. cargo-mutants skips modules marked with a
  bare `#[cfg(test)]` but not `cfg(all(test, ...))`, so it mutates the test inputs
  (`SPECIAL`, `columns`) and the test driver (`compare`). These change only what the tests
  check, never a value that a user of the crate gets; a test that "kills" them would be a
  test of a test, which the row does not ask for.

| Location | Mutation | Reason |
|---|---|---|
| `107:9`, `tests::SPECIAL` | delete `-` of `-0.0` | Fact A, and fact B: the item is a test input; `0.0` is already in the table. |
| `110:9`, `tests::SPECIAL` | delete `-` of `-5e-324` | Fact A, and fact B: the item is a test input; `5e-324` is already in the table. |
| `115:9`, `tests::SPECIAL` | delete `-` of `-1.0` | Fact A, and fact B: the item is a test input; `1.0` is already in the table. |
| `118:9`, `tests::SPECIAL` | delete `-` of `-1e300` | Fact A, and fact B: the item is a test input; `1e300` is already in the table. |
| `125:9`, `tests::columns` | body to `[vec![]; 3]`, `[vec![0.0]; 3]`, `[vec![1.0]; 3]`, `[vec![-1.0]; 3]` | Fact A, and fact B: `columns` only makes the test input columns. |
| `127:35`, `tests::columns` | `n * n` to `n + n`, `n / n` (stride of column 2) | Fact A, and fact B: it changes only the order of the test input triples. |
| `128:33`, `128:37`, `tests::columns` | `*` to `+` or `/` in `n * n * n` | Fact A, and fact B: it changes only the count of special test triples. |
| `128:71`, `tests::columns` | `/` to `%` or `*` in `i / stride` | Fact A, and fact B: it changes only which special value goes into a test lane. |
| `128:80`, `tests::columns` | `%` to `/` or `+` in `... % n` | Fact A, and fact B: it changes only which special values (if any) go into the test lanes. |
| `130:23`, `131:23`, `132:23`, `tests::columns` | `^=` to `&=` or `\|=` (xorshift steps) | Fact A, and fact B: it changes only the pseudo-random test lanes. |
| `130:32`, `132:32`, `tests::columns` | `<<` to `>>` (xorshift shifts) | Fact A, and fact B: it changes only the pseudo-random test lanes. |
| `131:32`, `tests::columns` | `>>` to `<<` (xorshift shift) | Fact A, and fact B: it changes only the pseudo-random test lanes. |
| `134:72`, `tests::columns` | `/` to `%` or `*` in the unit scaling | Fact A, and fact B: it changes only the range of the pseudo-random test lanes. |
| `135:23`, `tests::columns` | `-` to `+` or `/` in `unit - 0.25` | Fact A, and fact B: it changes only the range of the pseudo-random test lanes. |
| `135:31`, `tests::columns` | `*` to `+` or `/` in `... * scale` | Fact A, and fact B: it changes only the range of the pseudo-random test lanes. |
| `145:9`, `tests::compare` | body to `()` | Fact A, and fact B: `compare` is the test driver; with an empty body the NEON test asserts nothing. |
| `147:68`, `tests::compare` | `i * n` to `i + n` or `i / n` | Fact A, and fact B: it changes only the start offsets that the test driver checks. |
| `151:45`, `tests::compare` | `start + n` to `start - n` or `start * n` | Fact A, and fact B: it changes only the slice that the test driver checks (an out-of-range slice falls back to empty through `unwrap_or_default`). |

Count check: 4 deletes, 4 replaced bodies of `columns`, 2 at `127:35`, 4 at `128:33`/`128:37`,
2 at `128:71`, 2 at `128:80`, 6 `^=` changes, 3 shift changes, 2 at `134:72`, 4 at
`135:23`/`135:31`, 1 replaced body of `compare`, 2 at `147:68` and 2 at `151:45`: 38.

No mutant shows a fault in the real code: none of the 38 touches a NEON kernel.

Note for a later row (not done here, because `src/` and `tools/` are outside this row):
on an `aarch64` host the module is built and some of these mutants (for example the empty
`compare`) could be caught by self-checks of the test helpers. Marking the module with a
bare `#[cfg(test)]` and gating `std` inside it would make cargo-mutants skip it.
