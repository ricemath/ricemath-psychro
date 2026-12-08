Mutants missed before this row: 38; killed: 32 (by the tests already in the module, which this row adds nothing to); equivalent: 2 (the other 4 do not compile, so the tool reports them unviable).

All 38 mutants sit in the `#[cfg(all(test, feature = "std"))]` module of `src/simd/aarch64.rs`:
the table `SPECIAL` and the test helpers `columns` and `compare`. No mutant touches a NEON
kernel, so none shows a fault in the real code, and this row changes no line of `src/`.
They are the same 38 places as in `docs/mutants/4-aarch64.md`. The self-checks that row added
(`special_values_have_distinct_bits`, `columns_hold_every_special_triple_then_spread_lanes`,
`compare_feeds_whole_column_then_adjacent_windows`, `compare_reports_a_lane_whose_bits_differ`)
already kill every viable mutant except the two equivalent ones, so this row adds no test
file.

## Why the row's command reports 38 MISSED

`src/simd/mod.rs` compiles `aarch64.rs` only when `target_arch = "aarch64"` and
`target_feature = "neon"`, and the test module also needs the features `simd` and `std`.
On an `x86_64` host, with default features, the mutated file is not built, so the tests pass
for every mutant and cargo-mutants reports all 38 as MISSED. That count says nothing about
the tests of this module.

## How the results below were made

cargo-mutants 27.1.0, cross-built for `aarch64-unknown-linux-gnu` and run under user-mode
QEMU, with only the tests of this module:

```sh
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc \
CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu" \
CARGO_NET_OFFLINE=true cargo mutants -p ricemath-psychro -f src/simd/aarch64.rs \
  --no-shuffle -j 4 -o target/mutants-aarch64-qemu --features simd \
  --cargo-arg=--target=aarch64-unknown-linux-gnu -- --lib simd::aarch64
```

Result: `38 mutants tested in 23m: 2 missed, 32 caught, 4 unviable`.

| Location | Mutation | Result and reason |
|---|---|---|
| `src/simd/aarch64.rs:107:9` | delete `-` | Caught: `special_values_have_distinct_bits` finds two equal bit patterns (`0.0` is already in `SPECIAL`). |
| `src/simd/aarch64.rs:110:9` | delete `-` | Caught: `special_values_have_distinct_bits` finds two equal bit patterns (`5e-324` is already in `SPECIAL`). |
| `src/simd/aarch64.rs:115:9` | delete `-` | Caught: `special_values_have_distinct_bits` finds two equal bit patterns (`1.0` is already in `SPECIAL`). |
| `src/simd/aarch64.rs:118:9` | delete `-` | Caught: `special_values_have_distinct_bits` finds two equal bit patterns (`1e300` is already in `SPECIAL`). |
| `src/simd/aarch64.rs:125:9` | body to `[vec![-1.0]; 3]`, `[vec![0.0]; 3]`, `[vec![1.0]; 3]`, `[vec![]; 3]` | Unviable: an array repeat expression needs a `Copy` element and `Vec<f64>` is not `Copy`, so the mutant does not build. |
| `src/simd/aarch64.rs:127:35` | `*` to `+`, `*` to `/` | Caught: the stride of column 2 changes, so fewer than n³ distinct special triples occur. |
| `src/simd/aarch64.rs:128:33` | `*` to `+`, `*` to `/` | Caught: the column length differs from n³ + 100 000. |
| `src/simd/aarch64.rs:128:37` | `*` to `+`, `*` to `/` | Caught: the column length differs from n³ + 100 000. |
| `src/simd/aarch64.rs:128:71` | `/` to `%`, `/` to `*` | Caught: fewer than n³ distinct special triples occur. |
| `src/simd/aarch64.rs:128:80` | `%` to `+`, `%` to `/` | Caught: `get` returns `None` for most lanes, so the column length differs. |
| `src/simd/aarch64.rs:130:23` | `^=` to `&=`, `^=` to `\|=` | Caught: the state becomes constant, so the random lanes have too few distinct values. |
| `src/simd/aarch64.rs:130:32` | `<<` to `>>` | Equivalent: `columns` only has to give spread pseudo-random lanes, and the mutated xorshift still gives over 99 000 distinct lanes over the full range [-0.25, 0.75] × scale; only a copy of the generator in the test could tell the two apart. |
| `src/simd/aarch64.rs:131:23` | `^=` to `&=`, `^=` to `\|=` | Caught: the state becomes constant, so the random lanes have too few distinct values. |
| `src/simd/aarch64.rs:131:32` | `>>` to `<<` | Caught: with three left shifts the state has a short cycle, so the random lanes have too few distinct values. |
| `src/simd/aarch64.rs:132:23` | `^=` to `&=`, `^=` to `\|=` | Caught: the state becomes constant, so the random lanes have too few distinct values. |
| `src/simd/aarch64.rs:132:32` | `<<` to `>>` | Equivalent: `columns` only has to give spread pseudo-random lanes, and the mutated xorshift still gives over 99 000 distinct lanes over the full range [-0.25, 0.75] × scale; only a copy of the generator in the test could tell the two apart. |
| `src/simd/aarch64.rs:134:72` | `/` to `%`, `/` to `*` | Caught: the random lanes leave the range [-0.25, 0.75] × scale. |
| `src/simd/aarch64.rs:135:23` | `-` to `+`, `-` to `/` | Caught: the random lanes leave the range [-0.25, 0.75] × scale. |
| `src/simd/aarch64.rs:135:31` | `*` to `+`, `*` to `/` | Caught: the random lanes leave the range [-0.25, 0.75] × scale or miss its ends. |
| `src/simd/aarch64.rs:145:9` | body of `compare` to `()` | Caught: `compare_feeds_whole_column_then_adjacent_windows` records no call and `compare_reports_a_lane_whose_bits_differ` does not panic. |
| `src/simd/aarch64.rs:147:68` | `*` to `+`, `*` to `/` | Caught: the windows of n lanes are no longer adjacent from lane 0, which the recording test checks. |
| `src/simd/aarch64.rs:151:45` | `+` to `*`, `+` to `-` | Caught: the input slice length differs from the output length, or the subtraction overflows. |

Count check: 4 deletes, 4 unviable bodies, 2 at `127:35`, 4 at `128:33`/`128:37`, 2 at
`128:71`, 2 at `128:80`, 6 `^=` changes, 3 shift changes, 2 at `134:72`, 4 at
`135:23`/`135:31`, 1 body of `compare`, 2 at `147:68` and 2 at `151:45`: 38.
