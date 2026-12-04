Mutants missed before this row: 26; killed by this row: 25; equivalent: 1.

Tests: `capi/tests/mutants_1_error_code.rs`. Locations refer to `capi/src/lib.rs`
before this row; production code is unchanged.

| Location | Mutation | Reason |
|---|---|---|
| `38:9`, `error_code` | Delete `ErrorKind::NoConvergence` match arm | All exported callers obtain errors from core functions whose only `NoConvergence` source is `src/system.rs::bisect`, and both production calls use 200 iterations on finite temperature brackets at most 540 degrees wide, which reach the width or adjacent-float exit before that cap. |

This equivalence applies to the current exported API and core implementation, not
arbitrary hypothetical `Error` values: `Error::new` is private to the core crate.
The small-cap core unit test can produce this error but is not a C API caller.
The kind-name export is tested with code 3 independently of solver reachability.

The other 25 listed mutations are covered as follows:

| Location | Mutations | Observable assertion |
|---|---|---|
| `35:5`, `error_code` | Replace with `-1`, `0`, or `1` | Exported errors return exact codes 257, 513, 769, 260, 516 and 772. |
| `36:9`, `error_code` | Delete `OutOfRange` arm | Out-of-range calls return kind 1 and the core kind name. |
| `37:9`, `error_code` | Delete `InconsistentInputs` arm | A wet bulb above its dry bulb returns exactly 514 and the core kind name. |
| `41:56`, `error_code` | `==` to `!=` | Errors on the first, second and third arguments preserve their exact input positions. |
| `42:10`, `error_code` | `+` to `*` or `-` | Exact packed codes include both kind and position. |
| `42:39`, `error_code` | `*` to `+` or `/` | A third-argument error returns exactly 769. |
| `42:51`, `error_code` | `+` to `*` or `-` | A first-argument error returns exactly 257. |
| `48:5`, `rm_psychro_error_kind` | Replace with `-1`, `0`, or `1` | The exported decoder returns every documented kind and unknown low bytes. |
| `48:10`, `rm_psychro_error_kind` | `&` to `^` or `\|` | Nonzero high bits, including the sign bit, leave the expected low byte unchanged. |
| `54:5`, `rm_psychro_error_kind_name` | Replace with null | Every static-string check asserts non-null before reading. |
| `55:9` through `60:9`, `rm_psychro_error_kind_name` | Delete each of arms 0 through 5 | Every documented kind has its exact string checked with and without input bits. |
| `68:5`, `rm_psychro_version` | Replace with null | The version export must return non-null and the exact version string. |

Each test documents its Given/When/Then behavior and runs without iteration-heavy
work. Successful boundary calls match core result bits; error calls preserve a
sentinel's bits. This API exposes static NUL-terminated strings, not a text-copy
buffer, error-detail structure, or callback interface.

Validation used cargo-mutants 27.1.0 with the packet's offline command: 26
mutants, 21 caught, one missed (the equivalent arm above), no timeouts, and four
build failures. A serial filtered rerun of those four caught all four, giving
25 distinct caught mutants overall. The five new tests passed in 0.00 seconds;
Clippy passed with warnings denied.
