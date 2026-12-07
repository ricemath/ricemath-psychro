# Spec format v0

One YAML file per function in `spec/psychro/<function>.yaml`. The checker (`tools/speccheck`, run by
`tools/gate.sh`) enforces every rule below. The rules follow section 3 of the ricemath plan (file 24).
The checker only reads YAML and JSON lines; it never runs code under test.

## Fields

| Field | Rule |
|---|---|
| `id` | `thermo.psychro.<file stem>` |
| `summary` | One sentence. |
| `class` | `exact`, `closed`, `iterative`, `composite` or `bundle`. |
| `formula_tex` | Required for `exact` and `closed`. |
| `depends_on` | Required for `composite` and `bundle`: names of other specs. |
| `variants` | `si` and `ip`, or one of them with a `single_variant` reason. Each has `inputs`, `outputs`, `constants`. |
| inputs | `name`, `unit`, `description`, and either `range: {min, max}` with `range_source`, or `range: "range not stated by the source"` with a `tested_range: {min, max}`. |
| `citations` | Each has `source`, `locator`, `read`. `read: direct` needs `read_by` and `read_on`. `read: via` needs `via`, the carrier that was read. Paid and print works are further reading in a See also line in `notes`, not formula sources. A `doi` must look like a DOI. |
| `behaviour` | `out_of_range`, `lower_bound`, `branch_points`, `non_finite`; for `iterative` also `solver` and a numeric `solver_tolerance`. Optional text keys: `hot_humid_states`, `error_input`, `additional_guard` (PSY-7), `inconsistent_inputs` (PSY-8: where this error occurs; present exactly when the function can return it). An input may carry a `note`. |
| `accuracy` | `numerical` (a `basis` and numeric `rel` and `abs` per variant) and `model` (a `statement` with a `citation`, or `not stated`). These are the two accuracies of design point P8. |
| `validation` | At least two routes of different kinds, at least one that shares no code, at least one of O, X, T, M. Each route has `kind`, `shares_code`, `tolerance`. A function with a solver needs route O. |
| `edge_cases`, `edge_cases_excluded` | Every code S01 to S14 is listed, or excluded with a reason, never both. |
| `examples` | Each has `variant`, `inputs` and `outputs` with exactly the names of the variant. |
| `upstream` | `name`, `file`, and the 40 character `commit` of the code the spec was read from. |
| `tags` | At least one. |

## Validation routes

| Kind | Meaning | Shares code with the implementation |
|---|---|---|
| O | High-precision oracle (mpmath, 50 digits), written from the cited equations | no |
| X | Another implementation (PsychroLib 2.5.0) | no |
| T | Published table values (as carried by the PsychroLib tests) | no |
| M | Another model (CoolProp), loose tolerance | no |
| I | Inverse function: round trip | yes |
| C | Composition of other specs | yes |
| L | Limit: a state with a known answer | yes |
| U | Same state in SI and IP | yes |
| P | Property test | yes |

## Fixtures

`tests/fixtures/<oracle|psychrolib|table|coolprop>/<function>.jsonl`. Line 1 is `{"header": {...}}` with
`generator`, `generator_version`, `precision` and `date`. Every other line is one row: `id`, `variant`,
`route`, `edge` (codes S01 to S11), `inputs` (text of the exact binary64 value), and either `expected`
(30 digit text from the oracle, or the value as the source printed it) or `error` (`kind` and `input`).
Error kinds: `out_of_range`, `inconsistent_inputs`, `no_convergence`, `non_finite`.
Oracle files also hold the rows of routes I, L and U. No number is typed by hand: all come from
`tools/oracle/gen_fixtures.py`.

## Single-precision API (S13)

The `si32` and `ip32` modules expose the function inventory of `si` and `ip`, respectively,
with f32 numeric inputs and outputs and the existing `Error` type. Bundles return `MoistAir32`,
whose fields and units match `MoistAir`.

Unless a function's spec explicitly states a precision exception, widen each f32 input exactly
to f64, perform the complete computation (including composition and solvers) through the f64 API,
and round each successful numeric result to f32 once at the end. For bundles, round every field
only after the complete f64 bundle succeeds. Domain checks operate on the widened inputs and
errors pass through unchanged. There are currently no spec precision exceptions.

Final rounding uses Rust's f64-to-f32 cast: nearest representable f32 with ties to even;
overflow can produce infinity and underflow can produce subnormals or signed zero. A successful
finite f64 result that overflows f32 remains a successful result. The existing numerical accuracy
bounds describe the f64 computation before this additional rounding; they are not f32 error bounds.
Under owner D45, exact conversions, closed formulas, iterative solvers, composites and bundles
are published-coefficient calculations. The solvers invert the published-coefficient
saturation and wet-bulb formulas; their callers inherit the same classification.
S13 exclusions describe only the original f64 fixture coverage. Substitute coverage is
`tests/f32_api.rs` (rounding and errors) and `tests/fixtures_replay.rs` (spec f32 bounds).

## Reproducible output bits

For the same input bits, successful results are bit-identical on every platform using
IEEE 754 round-to-nearest arithmetic with gradual underflow. This covers the f64 and f32
APIs in the standard Rust floating-point environment. All transcendental operations in
`src/` go through the private `src/math.rs` module and pinned `libm` 0.2.16 with
architecture-specific paths disabled and software floating-point routines selected.
Hardware square root is permitted; fused multiply-add is not used by the core.

`tests/determinism.rs` hashes every fixture row in sorted file order, preserving row order,
with length-prefixed fields, named outputs in sorted order, and little-endian IEEE 754 bits.
It includes both f64 and f32 results and error kind/input for failed calls. The FNV-1a
checksum is committed in the test, independent of native endianness or Rust Hasher.
This regression check shares implementation code and is not an independent validation route;
the existing oracle replay and spec tolerances remain required. Intentional bit changes
require review and a newly measured checksum.

Acceptance: `tests/features/portable_math.feature` scenarios "All transcendental calls use
the portable math boundary", "Existing fixture tolerances hold", and "Fixture outputs retain
their exact bits", implemented by `tests/test_bdd_portable_math.py`.

## Page metadata and edge-case descriptions

Every function has `formula_tex`, including composition formulas and the equations
solved by iterative functions. `validation[].tolerance_unit` states how to interpret
the numeric tolerance. For relative comparisons the error is
`abs(got - reference) / (abs(reference) + floor)`. Floors are in the output unit:
`1e-7` for humidity ratios and specific humidity, `1e-9` for vapour pressure deficit,
`1` for temperatures, enthalpies, relative humidity and degree of saturation, and
`0` otherwise. If the denominator is zero, use the absolute difference.
Solver dew/wet-bulb outputs use absolute K (IP differences multiplied by 5/9).
Route U converts SI results to IP and uses K for temperature differences; other
outputs use the absolute difference divided by the magnitude of the converted SI
value, or the absolute difference if that value is zero. Route T uses
its fixture row's relative or absolute tolerance. Route I applies the rule to the
recovered input, using the solver status of either function; reciprocal pairs use
`abs(product - 1)`.
An unmeasured model retains `statement: not stated` and a `note` explaining the
missing reference coverage; agreement between implementations is not model validation.

The page generator reads this table for both covered and excluded edge codes.
S13 exclusions in the original fixtures describe f64 coverage; the f32 API has
separate contract tests, as described above.

| Code | Description |
|---|---|
| S01 | Inputs at the limits of the stated range. |
| S02 | Inputs just outside the stated range, including nonpositive pressure. |
| S03 | Non-finite inputs: NaN and positive or negative infinity. |
| S04 | Branch points and adjacent floating-point values, including triple and freezing points. |
| S05 | Inconsistent pairs of inputs, such as dew point or wet bulb above dry bulb. |
| S06 | Physical limits, such as zero humidity and saturation. |
| S07 | Solver stress near bracket limits and branch points. |
| S08 | Inverse-function round trips. |
| S09 | Limits of the tested range where the source states no range. |
| S10 | Agreement between SI and IP after unit conversion. |
| S11 | Negative zero inputs. |
| S12 | Batch inputs with one independent result per element. |
| S13 | Single-precision API behavior, checked separately from the original f64 fixtures. |
| S14 | Repeatability and cross-platform bit equality where the math contract promises it. |
