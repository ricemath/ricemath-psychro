# Python package

## Status

The platform wheel `pyrmathpsychro` holds two layers: the compiled pyo3 module
`pyrmathpsychro._native_pyo3` (abi3, Python 3.11 and newer) and the ctypes layer
over the C library in `pyrmathpsychro/_lib/`. `import pyrmathpsychro` takes each
function from the compiled module, and from the ctypes layer only when that module
does not import (for example in a checkout without a built module). Both layers have
the same functions, return the same bits and raise the same error classes.

## Install

```sh
pip install pyrmathpsychro
```

The package needs Python 3.11 or newer. The wheel uses abi3, so one wheel works on
all Python versions from 3.11. Wheels are built for Linux x86_64 and aarch64
(manylinux), macOS x86_64 and arm64 (macOS 11.0 or newer) and Windows AMD64. The
wheel needs no runtime dependency. See the [install guide](python-install.md), the
[wheel notes](python-wheels.md) and the [Python notes](python-notes.md).

### Build from source

maturin builds the wheel from `python/pyproject.toml`. First copy the C library of
`capi/` to `python/pyrmathpsychro/_lib/`. Then run maturin in `python/`. On Linux,
from the repository root:

```sh
cargo build --release --locked -p ricemath-psychro-capi
mkdir -p python/pyrmathpsychro/_lib
cp target/release/libricemath_psychro_capi.so python/pyrmathpsychro/_lib/
(cd python && maturin build --release --locked)
```

`tools/gate.sh` does these steps, installs the wheel in a separate folder and replays
the fixtures through both layers.

## Setup

In a checkout, build the shared library and make the Python package importable:

```sh
cargo build --release -p ricemath-psychro-capi
PYTHONPATH=python python3 python/examples/example.py
```

The loader tries the path in `RICEMATH_PSYCHRO_LIB`, then `_lib/` in the installed
package, then `target/release` of the checkout. The file name is
`libricemath_psychro_capi.so` on Linux, `libricemath_psychro_capi.dylib` on macOS and
`ricemath_psychro_capi.dll` on Windows. To use another library, set the variable before
the import:

```sh
PYTHONPATH=python RICEMATH_PSYCHRO_LIB=/absolute/libricemath_psychro_capi.so \
  python3 python/examples/example.py
```

## API

Import with `import pyrmathpsychro as psy`. The dispatch API has the same shape as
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
  `calc_from_t_dew_point` or `calc_from_t_wet_bulb`. Both hold all eight state fields:
  `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`,
  `moist_air_volume`, `degree_of_saturation`. The supplied humidity property is retained.
  `call` and `call32` return the same eight properties as a dictionary.
- `call_batch`(name, variant, inputs, out, out_status) and `call32_batch` (the same arguments):
  evaluate one function over buffers; see [Batch calls](#batch-calls).
- `call_array`(name, variant, inputs) and `call32_array` (the same arguments): the same over
  NumPy arrays, a pandas Series or lists. They return the value arrays and the status array.
  They need NumPy: `pip install pyrmathpsychro[numpy]`.
  Statistics: `call_array` and `call_batch` (binary64) take `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `first_row=` and `values=False` (statistics only, no result array). With one of them the call also returns a `BulkStatistics` object with `merge`; with none the return value is the same as before. The library calculates the statistics, not a Python loop. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. See the [bulk data guide](guide/bulk-data.md).
- `air_state`(t_dry_bulb, *, pressure, rel_hum=None, t_dew_point=None, t_wet_bulb=None): the whole
  state of moist air from the dry-bulb temperature, the pressure and exactly one of the three
  humidity values. It returns the frozen record `AirState`; an absent field is `None`. Plain
  numbers only: a caller with measured inputs uses the uncertain forms of `calc_from_rel_hum`,
  `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.
- `batch_kernel`(): the name of the kernel that evaluates the batch lanes.
- `__version__`: version reported by the loaded native library.

Inputs must contain exactly the names listed in `FunctionInfo.inputs`; missing or
extra names raise `TypeError`. Values are converted to Python floats before the C call.
The [C function inventory](generated/c-functions.md) lists signatures and units.

`PsychroError` exposes `status` (the full native status), `code` (the low-byte error
code), `kind` (the portable error name), `input` (the offending input name, or an empty
string), `function` and `variant`. Its subclasses are `OutOfRangeError`,
`InconsistentInputsError`, `NoConvergenceError`, `NonFiniteError`,
`UnknownFunctionError`, `UnknownVariantError` and `LengthMismatchError`. `LibraryNotFoundError` is an
`OSError` raised during import if the selected library cannot be found; it does not
carry the computation error attributes.

Plain call: `psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})` returns a dictionary with `sat_vap_pres` in Pa.

### Numbers with an uncertainty

Optional measured results use `UncertainResult` and `UncertainMoistAir`;
`NearLimitWarning` reports a nearby limit. See [Uncertainty](#uncertainty).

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

## Batch calls

`call_batch(name, variant, inputs, out, out_status)` and `call32_batch` accept
mappings of input and output names to contiguous one-dimensional buffers of equal
length. Inputs use the buffer protocol, with format `d` for binary64 or `f` for
binary32; output buffers must be writable. The writable status buffer uses format
`i` (32-bit integers). Each lane gets zero on success or the native error status;
failed lanes have NaN outputs. Invalid buffers raise `BufferError`; unequal lengths
raise `LengthMismatchError`, with `argument`, `expected` and `found` attributes.
For other functions, the ctypes layer evaluates the lanes one at a time.
NumPy arrays work through the buffer protocol; NumPy is not needed. Standard-library
`array.array` and `memoryview` buffers work too.

Six functions use the SIMD batch module: `moist_air_enthalpy`,
`t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`, `moist_air_density`,
`dry_air_density` and `hum_ratio_from_vap_pres`. All other functions use the dispatch
table. `batch_kernel()` reports the active kernel of the compiled module.
Source builds can enable SIMD with `maturin build --features simd`; the default
build uses scalar kernels. The ctypes backend reports `ctypes`.


For `moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`,
`moist_air_volume`, `moist_air_density`, `dry_air_density` and
`hum_ratio_from_vap_pres`, both Python backends use plain values and separate
status columns. The ctypes backend makes one C call for the whole array.
Inputs and results keep the scalar SI or IP units. Inputs are copied before
outputs are written, so read-only inputs and overlapping buffers work.

```python
from array import array
import math
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": array("d", [20.0, math.nan]), "hum_ratio": array("d", [0.01, 0.01])}
out = {"moist_air_enthalpy": array("d", [0.0, 0.0])}
status = array("i", [-1, -1])
psy.call_batch("moist_air_enthalpy", "si", inputs, out, status)
print(f"{out['moist_air_enthalpy'][0]:.2f} {status[0]}")
print(f"{str(math.isnan(out['moist_air_enthalpy'][1])).lower()} {status[1]}")
```

```text
45502.00 0
true 260
```

## PsychroLib names

`pyrmathpsychro.psychrolib` has the 45 function names of
[PsychroLib](https://github.com/psychrometrics/psychrolib), so a program that was written
for PsychroLib changes one import line:

```python
from pyrmathpsychro import psychrolib as psy

psy.SetUnitSystem(psy.SI)
print(f"{psy.GetTDewPointFromRelHum(25.0, 0.5):.2f}")
```

`SetUnitSystem` chooses `SI` or `IP`; `GetUnitSystem` returns the choice and `isIP` tells
whether it is `IP`. Every thread of the process shares the choice. Before the first choice, a
function that depends on the unit system raises `ValueError`. This module is the only part of
the package with such a state. The four temperature conversions do not depend on it.

The functions return the same values as `call`. The three `CalcPsychrometrics` functions return
a tuple of seven values in the order of PsychroLib, without the humidity property that you give.
The differences from PsychroLib are:

- Arguments are positional-only.
- Errors are the classes of this package. All are also `ValueError`, except
  `NoConvergenceError`, which is an `ArithmeticError`.
- The other unit-state helpers of PsychroLib do not exist.

The results are not bit-for-bit those of PsychroLib. This package is not a part of the
PsychroLib project. `python/tests/test_psychrolib.py` checks every name.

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

`python/pyo3/tests/test_replay.py` replays the same lines through the scalar, state and
batch functions of the compiled module. The gate runs both replays against the
installed wheel.

## Call overhead

Run `python3 python/pyo3/bench/overhead.py` with the installed wheel. The benchmark
reports median nanoseconds per call over five
repeats. `--quick` is the smoke-test mode. The final row compares a Python loop
of pyo3 calls (left numeric column) with a pyo3 batch of 10,000 lanes (right numeric
column), reporting nanoseconds per lane; the ratio is left divided by right.
One full run measured:

| call | ctypes ns/call | pyo3 ns/call | ratio |
| --- | ---: | ---: | ---: |
| moist_air_enthalpy | 6424.99 | 1323.71 | 4.85 |
| sat_vap_pres | 6198.29 | 1125.00 | 5.51 |
| t_wet_bulb_from_rel_hum | 14479.04 | 10554.52 | 1.37 |
| moist_air_enthalpy batch (pyo3 loop / batch) | 1082.47 | 30.41 | 35.60 |

Machine: x86_64, Python 3.14.4, batch_kernel()=scalar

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
ip rel_hum=0.5
ip vap_pres=0.229827896993
ip moist_air_enthalpy=29.3015575373
ip moist_air_volume=13.7443946804
ip degree_of_saturation=0.49205636794
f32 si sat_vap_pres=3169.21655
kind=out_of_range input=t_dry_bulb status=257
```

## Uncertainty

Plain calls do not change. To include measurement uncertainty, replace one input
number with an object that has numeric `nominal` and `std_dev` attributes and
supports arithmetic. Other inputs can stay plain numbers. The package does not
import or require `pyrmathuncertain`.

```python
import pyrmathpsychro as psy
from pyrmathuncertain import Uncertain  # optional, supplied by your application

plain = psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})
measured = psy.call("sat_vap_pres", "si", {"t_dry_bulb": Uncertain(25.0, 0.1)})
```

Each measured output uses the input objects' arithmetic, so reusing a measurement
in later calls keeps its correlation. A `covariance(other)` method, or a
`covariance(x, y)` function in the type's module, supplies correlations to the
calculation near formula seams. Standard deviations use the input's unit;
for temperature they are temperature differences. Zero means an exact input.
Negative or non-finite standard deviations raise `PsychroError` naming `std_dev`.

An input limit or a continuous formula corner within two standard deviations emits
`NearLimitWarning` with the input name and returns the full result. A jump makes
that field `None`; the result's `unavailable` mapping explains why, and its printed
form shows the reasons. A single unavailable output raises `PsychroError`.
`moist_air` and `moist_air32` expose the same mapping on measured states.
Batch calls accept numeric buffers only; measured numbers raise `TypeError`.


The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.
