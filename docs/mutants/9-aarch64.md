Mutants not caught before this row: 38; killed by this row: 0; equivalent: 38.

Equivalent here means: for the command of this row on an x86-64 host. `src/simd/mod.rs:9`
declares `mod aarch64` only for `target_arch = "aarch64"` with `target_feature = "neon"`, so no
test on that host can tell a changed file from the real one. All 38 places are also in the test
module of the file (the table `SPECIAL` and the helpers `columns` and `compare`), not in a NEON
kernel, so none shows a fault in the library.

This does not mean that the aarch64 tests miss all 38. `docs/mutants/6-aarch64.md` records a
cross-target run under QEMU: 32 caught, 4 unviable (the bodies at `125:9`) and 2 missed
(`130:32` and `132:32`, which change the stream of pseudo-random test inputs and keep it spread).
Those results are quoted from that file and were not run again for this row.

The mutants below are the list in the text of this row; the mutation tool was not run again for
this row. This row adds no test. All locations are in `src/simd/aarch64.rs`. In each reason,
"not built" means that `src/simd/mod.rs:9` leaves the file out of an x86-64 build.

| Location | Mutation | Reason |
|---|---|---|
| `107:9` | delete `-` of `-0.0` | This input in `SPECIAL` is not built. |
| `110:9` | delete `-` of `-5e-324` | This input in `SPECIAL` is not built. |
| `115:9` | delete `-` of `-1.0` | This input in `SPECIAL` is not built. |
| `118:9` | delete `-` of `-1e300` | This input in `SPECIAL` is not built. |
| `125:9` | body of `columns` to `[vec![-1.0]; 3]` | The helper `columns` is not built. |
| `125:9` | body of `columns` to `[vec![0.0]; 3]` | The helper `columns` is not built. |
| `125:9` | body of `columns` to `[vec![1.0]; 3]` | The helper `columns` is not built. |
| `125:9` | body of `columns` to `[vec![]; 3]` | The helper `columns` is not built. |
| `127:35` | `*` to `+` | This column stride in `columns` is not built. |
| `127:35` | `*` to `/` | This column stride in `columns` is not built. |
| `128:33` | `*` to `+` | This count of special lanes in `columns` is not built. |
| `128:33` | `*` to `/` | This count of special lanes in `columns` is not built. |
| `128:37` | `*` to `+` | This count of special lanes in `columns` is not built. |
| `128:37` | `*` to `/` | This count of special lanes in `columns` is not built. |
| `128:71` | `/` to `%` | This index into `SPECIAL` in `columns` is not built. |
| `128:71` | `/` to `*` | This index into `SPECIAL` in `columns` is not built. |
| `128:80` | `%` to `+` | This index into `SPECIAL` in `columns` is not built. |
| `128:80` | `%` to `/` | This index into `SPECIAL` in `columns` is not built. |
| `130:23` | `^=` to `&=` | This generator step in `columns` is not built. |
| `130:23` | `^=` to `\|=` | This generator step in `columns` is not built. |
| `130:32` | `<<` to `>>` | This generator step in `columns` is not built. |
| `131:23` | `^=` to `&=` | This generator step in `columns` is not built. |
| `131:23` | `^=` to `\|=` | This generator step in `columns` is not built. |
| `131:32` | `>>` to `<<` | This generator step in `columns` is not built. |
| `132:23` | `^=` to `&=` | This generator step in `columns` is not built. |
| `132:23` | `^=` to `\|=` | This generator step in `columns` is not built. |
| `132:32` | `<<` to `>>` | This generator step in `columns` is not built. |
| `134:72` | `/` to `%` | This scaling of a random lane in `columns` is not built. |
| `134:72` | `/` to `*` | This scaling of a random lane in `columns` is not built. |
| `135:23` | `-` to `+` | This scaling of a random lane in `columns` is not built. |
| `135:23` | `-` to `/` | This scaling of a random lane in `columns` is not built. |
| `135:31` | `*` to `+` | This scaling of a random lane in `columns` is not built. |
| `135:31` | `*` to `/` | This scaling of a random lane in `columns` is not built. |
| `145:9` | body of `compare` to `()` | The helper `compare` is not built. |
| `147:68` | `*` to `+` | This window start in `compare` is not built. |
| `147:68` | `*` to `/` | This window start in `compare` is not built. |
| `151:45` | `+` to `*` | This window end in `compare` is not built. |
| `151:45` | `+` to `-` | This window end in `compare` is not built. |
