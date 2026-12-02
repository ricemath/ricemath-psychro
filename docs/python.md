# Python ctypes API

## Status

Parts 1 to 4 are complete: ctypes calls, complete moist-air states, fixture replay
with equal bits, and thread tests with this checked example. The pyo3 package is complete; neither
package is published.

## Two Python packages

`ricemath_psychro` in `python/` is pure Python over this repository's C library,
using only the Python standard library. Python needs no compiler to load an existing
shared library; building that library from source needs Rust. The compiled package
of the PYO3 rows belongs in `python/pyo3/` and is separate from these ctypes bindings.

The published user wheel remains **`ricemath-thermo`**, maintained in the
`ricemath-thermo-python` repository. This work does not change that package.

## Setup

From the repository root, build the shared library and make the Python package importable:

```sh
cargo build --release -p ricemath-psychro-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader defaults to `target/release/libricemath_psychro_capi.so` on Linux,
`libricemath_psychro_capi.dylib` on macOS, or `ricemath_psychro_capi.dll` on Windows.
To use another location, set `RICEMATH_PSYCHRO_LIB` to the shared library path before
importing, while keeping `python/` on the Python module search path:

```sh
PYTHONPATH=python RICEMATH_PSYCHRO_LIB=/path/to/libricemath_psychro_capi.so \
  python3 python/examples/example.py
```

## API

Import with `import ricemath_psychro as psy`. The dispatch API has the same shape as
[`wasm/js/psychro.js`](../wasm/js/psychro.js): function name, unit variant, named inputs,
and named outputs. No global unit setting is needed.

- `names`: immutable tuple of all 45 function names.
- `functions`: read-only mapping from names to `FunctionInfo`, with an integer `index`, a string
  `name`, and `inputs`, `outputs` and `variants` tuples describing each signature.
- `has`(name, variant): whether a function supports `"si"` or `"ip"`.
- `call`(name, variant, inputs): binary64 computation, returning a dictionary of floats.
- `call32`(name, variant, inputs): binary32 inputs and outputs, represented as Python floats.
- `moist_air`(name, variant, inputs) and `moist_air32`(name, variant, inputs):
  return immutable `MoistAir` and `MoistAir32` dataclasses for `calc_from_rel_hum`,
  `calc_from_t_dew_point` or `calc_from_t_wet_bulb`. Both retain all eight state fields:
  `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`,
  `moist_air_volume`, `degree_of_saturation`. The supplied humidity property is retained;
  `call` and `call32` return only the seven properties calculated by the C function.
- `__version__`: version reported by the loaded native library.

Inputs must contain exactly the names listed in `FunctionInfo.inputs`; missing or
extra names raise `TypeError`. Values are converted to Python floats before the C call.
The [C function inventory](generated/c-functions.md) lists signatures and units.

`PsychroError` exposes `status` (the full native status), `code` (the low-byte error
code), `kind` (the portable error name), `input` (the offending input name, or an empty
string), `function` and `variant`. Its subclasses are `OutOfRangeError`,
`InconsistentInputsError`, `NoConvergenceError`, `NonFiniteError`,
`UnknownFunctionError` and `UnknownVariantError`. `LibraryNotFoundError` is an
`OSError` raised during import if the selected library cannot be found; it does not
carry the computation error attributes.

## Units and precision

Use `"si"` for degC, Pa, J/kg and m³/kg, or `"ip"` for degF, psi, Btu/lb and ft³/lb.
Relative humidity is a fraction from 0 to 1. Humidity ratio is kg/kg or lb/lb.
The four temperature conversions are available only in their respective unit systems;
check `has` or `FunctionInfo.variants`.

`call` and `moist_air` use binary64. For `call32` and `moist_air32`, Python inputs
first round to binary32 at the C boundary. As the [C header](../capi/generated/ricemath_psychro.h)
states, these inputs widen to binary64 for computation and each successful output
rounds once to binary32. A Python float represents the resulting binary32 value exactly.
This is the same f32 contract as the Rust and C APIs.

## Threads

The library has no global state or lock. The C header and the [C thread contract](c-api.md#threads)
permit independent simultaneous calls. `ctypes.CDLL` releases the Python lock during
the C call. The bindings allocate separate outputs for each call.

`python/tests/test_threads.py` uses eight threads to run `call` and `call32` four times
over the first 50 fixture-bits lines of each function, unit variant and precision,
plus all error lines. It compares every output bit and each error's class, code, kind,
input and status with serial calls, and requires completion in under 20 seconds.

## Equal bits

The part 3 replay in `python/tests/test_replay.py` checks every native fixture-bits line,
including both precisions, SI and IP, errors, and the additional IP calls of route U.
It compares output bits, error code, kind and input with the native Rust build.
Bundle lines also check the complete dataclasses. The gate generates the reference
stream with the committed Rust `fixture_bits` example; no fixture values are typed.

The replay covers **10,758 binary64 lines and 10,758 binary32 lines** (21,516 total),
including **1,708 error lines** across both precisions. The gate runs the replay and
prints these counts with `test_replay_counts` when pytest output capture is disabled.

## pyo3 package

`python/pyo3/` provides the compiled module `ricemath_psychro_pyo3`. It has its
own `Cargo.lock` and is not in the workspace. The package is not published; the
user wheel remains `ricemath-thermo` in the `ricemath-thermo-python` repository.

Build from the repository root with maturin:

```sh
maturin build --offline --release -m python/pyo3/Cargo.toml
```

This builds an abi3 wheel for Python 3.11 and newer. Import it as
`import ricemath_psychro_pyo3 as psy`. Its function names, unit variants, named
inputs and computation exception classes are the same as the ctypes package.
`call` and `call32` return dictionaries; for bundles these include all eight
state fields, also available through `moist_air` and `moist_air32`.
The extension needs no separately loaded C library.

`call_batch(name, variant, inputs, out, out_status)` and `call32_batch` accept
mappings of input and output names to contiguous one-dimensional buffers of equal
length. Inputs use the buffer protocol, with format `d` for binary64 or `f` for
binary32; output buffers must be writable. The writable status buffer uses format
`i` (32-bit integers). Each lane gets zero on success or the native error status;
failed lanes have NaN outputs. Invalid buffers raise `BufferError`; unequal lengths
raise `LengthMismatchError`, with `argument`, `expected` and `found` attributes.
NumPy arrays work through the buffer protocol; NumPy is not needed. Standard-library
`array.array` and `memoryview` buffers work too.

Six functions use the SIMD batch module: `moist_air_enthalpy`,
`t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`,
`dry_air_density` and `hum_ratio_from_vap_pres`. All other functions use the dispatch
table. `batch_kernel()` reports the active kernel.

`python/pyo3/tests/test_replay.py` replays every fixture-bits line through scalar
calls (including all eight bundle fields through both APIs) and through batches
grouped by function, variant and precision. The replay checks equal output bits,
including NaN bits, and error codes, kinds and input names. It requires the gate's
`RICEMATH_PSYCHRO_FIXTURE_BITS` file and validates its `END` count. This run replayed
21,516 lines: 10,758 F64 and 10,758 F32, including 1,708 error lines.

Run `python3 python/pyo3/bench/overhead.py` with both packages importable and the
C shared library available. The benchmark reports median nanoseconds per call over
five repeats. `--quick` is the smoke-test mode. The final row compares a Python loop
of pyo3 calls (left numeric column) with a pyo3 batch of 10,000 lanes (right numeric
column), reporting nanoseconds per lane; the ratio is left divided by right.
One full run measured:

| call | ctypes ns/call | pyo3 ns/call | ratio |
| --- | ---: | ---: | ---: |
| moist_air_enthalpy | 8181.69 | 1204.04 | 6.80 |
| sat_vap_pres | 6076.46 | 1502.78 | 4.04 |
| t_wet_bulb_from_rel_hum | 20220.21 | 14126.38 | 1.43 |
| moist_air_enthalpy batch (pyo3 loop / batch) | 1554.79 | 53.86 | 28.87 |

Machine: x86_64, Python 3.14.4, batch_kernel()=x86-64-v3 avx2

The numbers vary per machine and the gate does not compare them.

## Example

[`python/examples/example.py`](../python/examples/example.py) computes all eight fields
at 25 degC, relative humidity 0.5 and 101325 Pa using `moist_air`. It then calls the
IP bundle at 77 degF, relative humidity 0.5 and 14.696 psi, calls the binary32 saturation
pressure at 25 degC, and catches the range error at 500 degC. State values use `%.12g`
and the binary32 pressure uses `%.9g`. Run it with the Setup command above.
`python/tests/test_example.py` runs this file in a subprocess and checks the following
output exactly; an empty expected block fails.

<!-- expected output of python/examples/example.py -->
```text
si hum_ratio=0.00988104369075
si t_wet_bulb=17.8893422516
si t_dew_point=13.8639732695
si rel_hum=0.5
si vap_pres=1584.60823507
si moist_air_enthalpy=50321.9588022
si moist_air_volume=0.858043263853
si degree_of_saturation=0.49205633642
ip hum_ratio=0.00988100448257
ip t_wet_bulb=64.1960550313
ip t_dew_point=56.9551514235
ip vap_pres=0.229827896993
ip moist_air_enthalpy=29.3015575373
ip moist_air_volume=13.7443946804
ip degree_of_saturation=0.49205636794
f32 si sat_vap_pres=3169.21655
kind=out_of_range input=t_dry_bulb status=257
```
