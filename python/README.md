# pyrmathpsychro

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet. The page for Python is [ricemath.com/psychro/python.html](https://ricemath.com/psychro/python.html).

`pyrmathpsychro` is the Python package of this library. It has 45 functions, in SI units and in IP (inch-pound) units. You need no knowledge of Rust. The package works like any other Python package: install it with `pip`, import it, call a function.

## Install

```sh
pip install pyrmathpsychro
```

- The package needs Python 3.11 or newer.
- One wheel (the file that `pip` installs) works on all Python versions from 3.11.
- Wheels exist for Linux (x86_64 and aarch64), macOS (x86_64 and arm64, macOS 11.0 or newer) and Windows (AMD64).
- The wheel has no other package to install. For the array functions, install the extra: `pip install pyrmathpsychro[numpy]`.

| Platform | Package | State |
|---|---|---|
| Linux, macOS and Windows (Python 3.11 and newer) | wheel | on PyPI |
| Other systems with Rust (for example FreeBSD, riscv64 or ppc64le) | source package | not on PyPI yet |
| Free-threaded Python (3.14t) | wheel | built by the workflow, not on PyPI yet |

Then add this line to your program:

```python
import pyrmathpsychro as psy
```

How the package finds its compiled code, and how to build it from a checkout, are in the [Python guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/python.md).

Try it in a notebook: [first steps with pyrmathpsychro](https://colab.research.google.com/github/ricemath/ricemath-psychro/blob/main/notebooks/first_steps.ipynb)

## Quick start

This program calculates the state of air at 25 degC, 50 % relative humidity and 101325 Pa (normal sea-level pressure). Relative humidity is a fraction from 0 to 1, not a percentage.

```python
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
air = psy.moist_air("calc_from_rel_hum", "si", inputs)
print(f"dew point: {air.t_dew_point:.2f} degC")
print(f"wet bulb: {air.t_wet_bulb:.2f} degC")
print(f"enthalpy: {air.moist_air_enthalpy:.0f} J/kg")
```

```text
dew point: 13.86 degC
wet bulb: 17.89 degC
enthalpy: 50322 J/kg
```

This program shows an error. It gives 50 for 50 % relative humidity, but the limit is 1:

```python
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except psy.OutOfRangeError as error:
    print("failed:", error)
    print("bad input:", error.input)
```

```text
failed: vap_pres_from_rel_hum (si): out_of_range on input rel_hum
bad input: rel_hum
```

## Command line

The package runs from the shell. SI is the default; `--ip` selects IP, `--json` prints JSON, and `--list` prints the function names.

```console
$ python -m pyrmathpsychro sat_vap_pres 25
3169.2164701436163
$ python -m pyrmathpsychro --json calc_from_rel_hum 25 0.5 101325
```

## Functions

Every function is one call: `psy.call(name, variant, inputs)`. `name` is the name of the function, `variant` is `"si"` or `"ip"`, and `inputs` is a dictionary of named numbers. The result is a dictionary of named numbers.

- SI units: degrees Celsius (degC), pascal (Pa), kilogram (kg), cubic metre (m3), joule (J), metre (m).
- IP units: degrees Fahrenheit (degF), pounds per square inch (psi), pound (lb), cubic foot (ft3), Btu, foot (ft).
- The tables below give the SI unit. The IP form has the same name and the same inputs.
- The four temperature-scale functions exist in one unit system each.

Index of the 45 functions:

| Group | Functions |
|---|---|
| Complete states | [`calc_from_rel_hum`](#calc_from_rel_hum), [`calc_from_t_dew_point`](#calc_from_t_dew_point), [`calc_from_t_wet_bulb`](#calc_from_t_wet_bulb) |
| Humidity conversions | [`degree_of_saturation`](#degree_of_saturation), [`hum_ratio_from_rel_hum`](#hum_ratio_from_rel_hum), [`hum_ratio_from_specific_hum`](#hum_ratio_from_specific_hum), [`hum_ratio_from_t_dew_point`](#hum_ratio_from_t_dew_point), [`hum_ratio_from_t_wet_bulb`](#hum_ratio_from_t_wet_bulb), [`hum_ratio_from_vap_pres`](#hum_ratio_from_vap_pres), [`rel_hum_from_hum_ratio`](#rel_hum_from_hum_ratio), [`sat_hum_ratio`](#sat_hum_ratio), [`specific_hum_from_hum_ratio`](#specific_hum_from_hum_ratio) |
| Moist-air properties | [`dry_air_density`](#dry_air_density), [`dry_air_enthalpy`](#dry_air_enthalpy), [`dry_air_volume`](#dry_air_volume), [`hum_ratio_from_enthalpy_and_t_dry_bulb`](#hum_ratio_from_enthalpy_and_t_dry_bulb), [`moist_air_density`](#moist_air_density), [`moist_air_enthalpy`](#moist_air_enthalpy), [`moist_air_volume`](#moist_air_volume), [`sat_air_enthalpy`](#sat_air_enthalpy), [`t_dry_bulb_from_enthalpy_and_hum_ratio`](#t_dry_bulb_from_enthalpy_and_hum_ratio), [`t_dry_bulb_from_moist_air_volume_and_hum_ratio`](#t_dry_bulb_from_moist_air_volume_and_hum_ratio) |
| Relative humidity | [`rel_hum_from_t_dew_point`](#rel_hum_from_t_dew_point), [`rel_hum_from_t_wet_bulb`](#rel_hum_from_t_wet_bulb) |
| Saturation and vapour pressure | [`rel_hum_from_vap_pres`](#rel_hum_from_vap_pres), [`sat_vap_pres`](#sat_vap_pres), [`vap_pres_from_hum_ratio`](#vap_pres_from_hum_ratio), [`vap_pres_from_rel_hum`](#vap_pres_from_rel_hum), [`vap_pres_from_t_dew_point`](#vap_pres_from_t_dew_point), [`vapor_pressure_deficit`](#vapor_pressure_deficit) |
| Atmosphere and station pressure | [`sea_level_pressure`](#sea_level_pressure), [`standard_atm_pressure`](#standard_atm_pressure), [`standard_atm_temperature`](#standard_atm_temperature), [`station_pressure`](#station_pressure) |
| Temperature scales | [`t_celsius_from_t_kelvin`](#t_celsius_from_t_kelvin), [`t_fahrenheit_from_t_rankine`](#t_fahrenheit_from_t_rankine), [`t_kelvin_from_t_celsius`](#t_kelvin_from_t_celsius), [`t_rankine_from_t_fahrenheit`](#t_rankine_from_t_fahrenheit) |
| Dew point | [`t_dew_point_from_hum_ratio`](#t_dew_point_from_hum_ratio), [`t_dew_point_from_rel_hum`](#t_dew_point_from_rel_hum), [`t_dew_point_from_t_wet_bulb`](#t_dew_point_from_t_wet_bulb), [`t_dew_point_from_vap_pres`](#t_dew_point_from_vap_pres) |
| Wet bulb | [`t_wet_bulb_from_hum_ratio`](#t_wet_bulb_from_hum_ratio), [`t_wet_bulb_from_rel_hum`](#t_wet_bulb_from_rel_hum), [`t_wet_bulb_from_t_dew_point`](#t_wet_bulb_from_t_dew_point) |

Index of the other names of the package:

- Calls: [`call`](#call), [`call32`](#call32), [`moist_air`](#moist_air), [`moist_air32`](#moist_air32), [`has`](#has)
- Batch calls: [`call_batch`](#call_batch), [`call32_batch`](#call32_batch), [`batch_kernel`](#batch_kernel)
- Array calls: [`call_array`](#call_array), [`call32_array`](#call32_array)
- Lists: [`names` and `functions`](#names-and-functions)
- Result classes: [`MoistAir`](#moistair), [`MoistAir32`](#moistair32), [`FunctionInfo`](#functioninfo)
- PsychroLib names: [`pyrmathpsychro.psychrolib`](#pyrmathpsychropsychrolib)

### `call`

**In plain words:** Runs one of the 45 functions by its name and gives you the answer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `str` | none | the function name, for example `"sat_vap_pres"` | one of `names` |
| `variant` | `str` | none | the unit system | `"si"` or `"ip"` |
| `inputs` | `Mapping[str, SupportsFloat]` | by function | the input names and their numbers | exactly the inputs of the function; each limit is in its section below |

**Result:** `dict[str, float]`. The keys are the output names of the function. Each value is a Python `float`.

**Errors:**

- `UnknownFunctionError` (also `KeyError`): `name` is not in `names`. Correct the name.
- `UnknownVariantError` (also `ValueError`): the function does not exist in that unit system. Use `has` to ask first.
- `OutOfRangeError`, `InconsistentInputsError`, `NonFiniteError` and `NoConvergenceError`: see the section of each function below.
- `TypeError`: an input name is missing or too many. Give exactly the names of the function.

**Example:**

```python
import pyrmathpsychro as psy

print(psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0}))
```

```text
{'sat_vap_pres': 3169.2164701436163}
```

**Method:** It calls the C interface of the Rust core. The core does the calculation, so Python gets the same bits as Rust.

### `call32`

**In plain words:** The same as `call`, with f32 (32-bit) numbers.

**Call:** `call32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`

**Inputs:** the same as `call`. The core rounds each input to f32 first.

**Result:** `dict[str, float]`. Each f32 result becomes a Python `float` with the same value.

**Errors:** the same as `call`.

**Example:**

```python
import pyrmathpsychro as psy

print(psy.call32("sat_vap_pres", "si", {"t_dry_bulb": 25.0}))
```

```text
{'sat_vap_pres': 3169.216552734375}
```

**Method:** It calls the f32 form of the function in the Rust core.

### `moist_air`

**In plain words:** Calculates a whole moist-air state and gives it as one `MoistAir` object.

**Call:** `moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `str` | none | one of `"calc_from_rel_hum"`, `"calc_from_t_dew_point"`, `"calc_from_t_wet_bulb"` | one of the three names |
| `variant` | `str` | none | the unit system | `"si"` or `"ip"` |
| `inputs` | `Mapping[str, SupportsFloat]` | by function | the inputs of that function | see [`calc_from_rel_hum`](#calc_from_rel_hum) |

**Result:** a [`MoistAir`](#moistair) object.

**Errors:** the same as `call`.

**Example:**

```python
import pyrmathpsychro as psy

air = psy.moist_air(
    "calc_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(air.vap_pres)
```

```text
1584.6082350718082
```

**Method:** It calls the same function as `call` and puts the eight outputs in a `MoistAir` object.

### `moist_air32`

**In plain words:** The same as `moist_air`, with f32 (32-bit) numbers. It gives a `MoistAir32` object.

**Call:** `moist_air32(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir32`

**Inputs:** the same as `moist_air`.

**Result:** a [`MoistAir32`](#moistair32) object.

**Errors:** the same as `call`.

**Example:**

```python
import pyrmathpsychro as psy

air = psy.moist_air32(
    "calc_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(air.t_dew_point)
```

```text
13.863973617553711
```

**Method:** It calls the f32 form of the function in the Rust core.

### `has`

**In plain words:** Tells you if a function exists in a unit system.

**Call:** `has(name: str, variant: str) -> bool`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `str` | none | a function name | any text |
| `variant` | `str` | none | a unit system | any text |

**Result:** `bool`. `True` when the function exists in that unit system.

**Errors:** none.

**Example:**

```python
import pyrmathpsychro as psy

print(psy.has("sat_vap_pres", "ip"))
print(psy.has("t_kelvin_from_t_celsius", "ip"))
```

```text
True
False
```

**Method:** It looks the name up in `functions`.

### `call_batch`

**In plain words:** Runs one function over many sets of inputs in one call. It writes the answers in buffers that you give.

**Call:** `call_batch(name: str, variant: str, inputs: Mapping[str, Buffer], out: Mapping[str, Buffer], out_status: Buffer) -> None`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `name` | `str` | none | the function name | one of `names` |
| `variant` | `str` | none | the unit system | `"si"` or `"ip"` |
| `inputs` | `Mapping[str, Buffer]` | by function | one f64 buffer for each input name, for example `array.array("d")` or a NumPy array | all buffers have the same length |
| `out` | `Mapping[str, Buffer]` | by function | one writable f64 buffer for each output name | the same length as the inputs |
| `out_status` | `Buffer` | none | a writable buffer of 32-bit integers (`array.array("i")`) | the same length as the inputs |

**Result:** `None`. The function writes the answers in `out` and one status number for each row in `out_status`. Status 0 means success. A row that fails gets a status that is not 0 and `nan` in each output. A failed row does not raise an error.

**Errors:**

- `LengthMismatchError` (also `ValueError`): two buffers have different lengths. Make them equal. The error has the attributes `argument`, `expected` and `found`.
- `BufferError`: a buffer is not contiguous, is read-only (an output) or has the wrong number format. Pass f64 buffers (`"d"`) that are contiguous.
- `UnknownFunctionError` and `UnknownVariantError`: as in `call`.
- `TypeError`: an input or output name is missing or too many.

**Example:**

```python
import array

import pyrmathpsychro as psy

t_dry_bulb = array.array("d", [10.0, 20.0, 30.0])
out = {"sat_vap_pres": array.array("d", [0.0] * 3)}
status = array.array("i", [0] * 3)
psy.call_batch("sat_vap_pres", "si", {"t_dry_bulb": t_dry_bulb}, out, status)
print(list(out["sat_vap_pres"]))
print(list(status))
```

```text
[1227.9952754407839, 2338.8037000739732, 4246.030243592604]
[0, 0, 0]
```

One row fails here, and the other row still has its answer:

```python
import array

import pyrmathpsychro as psy

t_dry_bulb = array.array("d", [10.0, 500.0])
out = {"sat_vap_pres": array.array("d", [0.0] * 2)}
status = array.array("i", [0] * 2)
psy.call_batch("sat_vap_pres", "si", {"t_dry_bulb": t_dry_bulb}, out, status)
print(out["sat_vap_pres"][0], out["sat_vap_pres"][1])
print(list(status))
```

```text
1227.9952754407839 nan
[0, 257]
```

**Method:** It runs the function for each row in order. The compiled module can use a faster kernel for the same result.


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

### `call32_batch`

**In plain words:** The same as `call_batch`, with f32 (32-bit) buffers.

**Call:** `call32_batch(name: str, variant: str, inputs: Mapping[str, Buffer], out: Mapping[str, Buffer], out_status: Buffer) -> None`

**Inputs:** the same as `call_batch`. The input and output buffers hold f32 numbers (`array.array("f")`). `out_status` holds 32-bit integers.

**Result:** `None`, as in `call_batch`.

**Errors:** the same as `call_batch`.

**Example:** use the example of `call_batch` with `"f"` in place of `"d"` in the first three buffers.

**Method:** It runs the f32 form of the function for each row.

### `call_array`

**In plain words:** Runs one function over an array and gives you arrays back. It needs NumPy: install it with `pip install pyrmathpsychro[numpy]`.

**Call:** `call_array(name: str, variant: str, inputs: Mapping[str, Any]) -> tuple[dict[str, ndarray], ndarray]`

**Inputs:** `name` and `variant` are as in `call_batch`. `inputs` has one array-like for each input name: a list, a NumPy array (also strided or f32), or a pandas Series. All have the same length.

**Result:** a pair. The first item is a dict with one f64 array for each output name. The second item is an array of 32-bit status numbers. Status 0 means success. A row that fails gets a status that is not 0 and `nan`. Each value is the same, bit for bit, as the value of the scalar `call`.

**Errors:**

- `ImportError`: NumPy is not installed. The message names `pyrmathpsychro[numpy]`.
- `LengthMismatchError` (also `ValueError`): the inputs have different lengths.
- `ValueError`: an input has more than one dimension.
- `UnknownFunctionError` and `UnknownVariantError`: as in `call`.

**Example with an array:**

```python
import numpy as np

import pyrmathpsychro as psy

values, status = psy.call_array("sat_vap_pres", "si", {"t_dry_bulb": np.array([10.0, 20.0, 30.0])})
print(values["sat_vap_pres"].tolist())
print(status.tolist())
```

```text
[1227.9952754407839, 2338.8037000739732, 4246.030243592604]
[0, 0, 0]
```

**Example with a DataFrame column** (pandas is not a requirement of the package):

```python
import pandas as pd

import pyrmathpsychro as psy

frame = pd.DataFrame({"t": [10.0, 20.0, 30.0]})
values, status = psy.call_array("sat_vap_pres", "si", {"t_dry_bulb": frame["t"]})
frame["pws"] = values["sat_vap_pres"]
print(frame["pws"].tolist())
```

```text
[1227.9952754407839, 2338.8037000739732, 4246.030243592604]
```

**Method:** It makes the arrays contiguous, then makes one call to `call_batch`. It does no arithmetic of its own.

**Statistics:** `call_array` and `call_batch` (binary64) take `summary=True`, `limits=[...]`, `histogram=(low, high, bins)`, `groups=...`, `first_row=` and `values=False` (statistics only, no result array). With one of them the call also returns a `BulkStatistics` object with `merge`; with none the return value is the same as before. The library calculates the statistics, not a Python loop. The statistics describe the results of the formula, not the uncertainty of the inputs. A failed row is counted and left out. A percentile from a histogram is a range between two bin edges. See the [bulk data guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/bulk-data.md).

### `call32_array`

**In plain words:** The same as `call_array`, with f32 (32-bit) arrays.

**Call:** `call32_array(name: str, variant: str, inputs: Mapping[str, Any]) -> tuple[dict[str, ndarray], ndarray]`

**Inputs:** the same as `call_array`. The inputs are converted to f32.

**Result:** the same as `call_array`, with f32 value arrays.

**Errors:** the same as `call_array`.

**Method:** It makes one call to `call32_batch`.

### `batch_kernel`

**In plain words:** Tells you the name of the code that runs the rows of a batch call.

**Call:** `batch_kernel() -> str`

**Inputs:** none.

**Result:** `str`, the kernel name.

**Errors:** none.

**Example:**

```python
import pyrmathpsychro as psy

print(isinstance(psy.batch_kernel(), str))
```

```text
True
```

**Method:** It reports the kernel that this installation selected.

### `names` and `functions`

**In plain words:** `names` lists the 45 function names. `functions` tells you the input names, output names and unit systems of each.

**Call:** `names: tuple[str, ...]` and `functions: Mapping[str, FunctionInfo]`

**Inputs:** none. These are values, not calls.

**Result:** `names` is a tuple of `str`. `functions[name]` is a `FunctionInfo` object with these fields:

- `index` (`int`): the position of the function.
- `name` (`str`): the function name.
- `inputs` (`tuple[str, ...]`): the input names, in order.
- `outputs` (`tuple[str, ...]`): the output names, in order.
- `variants` (`tuple[str, ...]`): `("si", "ip")`, or one of them.

**Errors:** `functions[name]` raises `KeyError` when `name` is not a function name.

**Example:**

```python
import pyrmathpsychro as psy

print(len(psy.names))
print(psy.functions["sat_vap_pres"].inputs)
print(psy.functions["sat_vap_pres"].variants)
```

```text
45
('t_dry_bulb',)
('si', 'ip')
```

**Method:** They come from the table of the C interface when the package loads.

### `MoistAir`

**In plain words:** One moist-air state with all its main properties. `moist_air` gives it, and it cannot be changed (it is frozen).

**Fields:** all are `float`, in the units of the unit system you asked for.

| Field | Unit (SI) | Meaning |
|---|---|---|
| `hum_ratio` | kg/kg | humidity ratio: kg of water for each kg of dry air |
| `t_wet_bulb` | degC | wet-bulb temperature |
| `t_dew_point` | degC | dew-point temperature |
| `rel_hum` | 1 | relative humidity, a fraction from 0 to 1 |
| `vap_pres` | Pa | vapour pressure |
| `moist_air_enthalpy` | J/kg | enthalpy for each kg of dry air |
| `moist_air_volume` | m3/kg | volume for each kg of dry air |
| `degree_of_saturation` | 1 | humidity ratio divided by the humidity ratio of full air |

**Example:** see [`moist_air`](#moist_air).

### `MoistAir32`

**In plain words:** The same as `MoistAir`, for `moist_air32`. It has the same eight fields. Each value is a Python `float` that came from an f32 number.

### `air_state` and `AirState`

**In plain words:** Gives the whole state of the air in one call. You give the dry-bulb temperature, the pressure and exactly one of `rel_hum`, `t_dew_point` or `t_wet_bulb`. You get a frozen `AirState` with 13 fields: `t_dry_bulb`, `pressure`, `rel_hum`, `hum_ratio`, `specific_hum`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `vapor_pressure_deficit`, `enthalpy`, `volume`, `density` and `degree_of_saturation`.

**Inputs:** `t_dry_bulb` in degC; `pressure` in Pa (not kPa); `rel_hum` a fraction (0.5, not 50); `t_dew_point` and `t_wet_bulb` in degC. All are plain numbers: a caller with measured inputs uses the uncertain forms of `calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.

**Result:** `AirState`, SI units. Example: `air_state(25.0, rel_hum=0.5, pressure=101325.0).t_dew_point` is about 13.864 degC.

**It fails when:** an input is not finite or out of range (a `PsychroError` whose `input` names the argument), or when none or more than one of the three second values is given (`TypeError`).

**Method:** It calls the C function `rm_psychro_air_state_si`, which calls the Rust function `air_state`.

### `FunctionInfo`

**In plain words:** The description of one function: see [`names` and `functions`](#names-and-functions).

### `pyrmathpsychro.psychrolib`

**In plain words:** A module with the function names of [PsychroLib](https://github.com/psychrometrics/psychrolib). To move a program that uses PsychroLib, change the import line.

**Call:** `from pyrmathpsychro import psychrolib as psy`

**Example:**

```python
from pyrmathpsychro import psychrolib as psy

psy.SetUnitSystem(psy.SI)
print(psy.GetTDewPointFromRelHum(25.0, 0.5))
```

```text
13.86397326950961
```

`SetUnitSystem`, `GetUnitSystem`, `isIP`, `SI` and `IP` work as in PsychroLib. Arguments are positional-only. This package is not a part of the PsychroLib project.

**Method:** Each PsychroLib name calls the function of this package with the same meaning.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir`, with `name` set to `"calc_from_rel_hum"`. The variants are `"si"` and `"ip"`. `moist_air32` takes the same arguments with f32 (32-bit) numbers and gives a `MoistAir32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `rel_hum` holds your input. `moist_air` returns a `MoistAir` object (fields in [`MoistAir`](#moistair)). `call` gives a dictionary with the keys `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its range, or the dew point of the state is below -100. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

air = psy.moist_air(
    "calc_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(air)
```

```text
MoistAir(hum_ratio=0.009881043690749587, t_wet_bulb=17.889342251605253, t_dew_point=13.86397326950961, rel_hum=0.5, vap_pres=1584.6082350718082, moist_air_enthalpy=50321.95880218457, moist_air_volume=0.8580432638526019, degree_of_saturation=0.49205633641982044)
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir`, with `name` set to `"calc_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `moist_air32` takes the same arguments with f32 (32-bit) numbers and gives a `MoistAir32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_dew_point` holds your input. `moist_air` returns a `MoistAir` object (fields in [`MoistAir`](#moistair)). `call` gives a dictionary with the keys `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

air = psy.moist_air(
    "calc_from_t_dew_point", "si", {"t_dry_bulb": 25.0, "t_dew_point": 13.9, "pressure": 101325.0}
)
print(air)
```

```text
MoistAir(hum_ratio=0.009904567998624927, t_wet_bulb=17.908422418200157, t_dew_point=13.9, rel_hum=0.5011717159105903, vap_pres=1588.3216564339803, moist_air_enthalpy=50381.886976497, moist_air_volume=0.8580752107137449, degree_of_saturation=0.4932278001955336)
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `moist_air(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> MoistAir`, with `name` set to `"calc_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `moist_air32` takes the same arguments with f32 (32-bit) numbers and gives a `MoistAir32`.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** A `MoistAir` state with `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_wet_bulb` holds your input. `moist_air` returns a `MoistAir` object (fields in [`MoistAir`](#moistair)). `call` gives a dictionary with the keys `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

air = psy.moist_air(
    "calc_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
)
print(air)
```

```text
MoistAir(hum_ratio=0.010017730012246363, t_wet_bulb=18.0, t_dew_point=14.072239248051606, rel_hum=0.5068069530460323, vap_pres=1606.180942776788, moist_air_enthalpy=50670.167206197606, moist_air_volume=0.8582288888221503, degree_of_saturation=0.4988630435551578)
```

**Method:** It calls the single functions in order and collects the results in one state.

<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. Each function takes numbers and returns the value, or a result object for a process. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `pyrmathpsychro.comfort.heat_index_f` | t_f in degF, rel_hum a fraction; result degF. |
| `pyrmathpsychro.comfort.heat_index_c` | t_c in degC, rel_hum a fraction; result degC. |
| `pyrmathpsychro.comfort.heat_index_f_or_air` | as heat_index_f; the air temperature outside the fit. |
| `pyrmathpsychro.comfort.heat_index_c_or_air` | as heat_index_c; the air temperature outside the fit. |
| `pyrmathpsychro.comfort.wind_chill_f` | t_f in degF, v_mph in mph; result degF. |
| `pyrmathpsychro.comfort.wind_chill_c` | t_c in degC, v_kmh in km/h; result degC. |
| `pyrmathpsychro.comfort.wind_chill_f_or_air` | as wind_chill_f; the air temperature outside the range. |
| `pyrmathpsychro.comfort.wind_chill_c_or_air` | as wind_chill_c; the air temperature outside the range. |
| `pyrmathpsychro.comfort.humidex` | t_c and dew_point_c in degC; result humidex number. |
| `pyrmathpsychro.comfort.humidex_from_rh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `pyrmathpsychro.comfort.heat_index_in_fitted_range` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `pyrmathpsychro.comfort.humidex_band` | Humidex band code 0 to 4. |
| `pyrmathpsychro.comfort.heat_index_f_f32` | t_f in degF, rel_hum a fraction; result degF. |
| `pyrmathpsychro.comfort.heat_index_c_f32` | t_c in degC, rel_hum a fraction; result degC. |
| `pyrmathpsychro.comfort.heat_index_f_or_air_f32` | as heat_index_f; the air temperature outside the fit. |
| `pyrmathpsychro.comfort.heat_index_c_or_air_f32` | as heat_index_c; the air temperature outside the fit. |
| `pyrmathpsychro.comfort.wind_chill_f_f32` | t_f in degF, v_mph in mph; result degF. |
| `pyrmathpsychro.comfort.wind_chill_c_f32` | t_c in degC, v_kmh in km/h; result degC. |
| `pyrmathpsychro.comfort.wind_chill_f_or_air_f32` | as wind_chill_f; the air temperature outside the range. |
| `pyrmathpsychro.comfort.wind_chill_c_or_air_f32` | as wind_chill_c; the air temperature outside the range. |
| `pyrmathpsychro.comfort.humidex_f32` | t_c and dew_point_c in degC; result humidex number. |
| `pyrmathpsychro.comfort.humidex_from_rh_f32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `pyrmathpsychro.comfort.heat_index_in_fitted_range_f32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `pyrmathpsychro.comfort.humidex_band_f32` | Humidex band code 0 to 4. |
| `pyrmathpsychro.comfort.mix_streams_si` | Mix two streams; flows per dry air. |
| `pyrmathpsychro.comfort.mix_fraction_for_temperature_si` | Fraction of stream 1 for a target temperature. |
| `pyrmathpsychro.comfort.mix_fraction_for_humidity_si` | Fraction of stream 1 for a target humidity ratio. |
| `pyrmathpsychro.comfort.sensible_heat_si` | Sensible heat of a stream with no condensate. |
| `pyrmathpsychro.comfort.coil_loads_si` | Loads of a cooling and dehumidifying coil. |
| `pyrmathpsychro.comfort.humidify_steam_si` | Add steam to a stream. |
| `pyrmathpsychro.comfort.humidify_adiabatic_si` | Spray or pad humidifier. |
| `pyrmathpsychro.comfort.coil_bypass_si` | Coil with a bypass factor. |
| `pyrmathpsychro.comfort.bypass_factor_of_si` | Bypass factor from enthalpies. |
| `pyrmathpsychro.comfort.dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. |
| `pyrmathpsychro.comfort.mix_streams_ip` | Mix two streams; flows per dry air. |
| `pyrmathpsychro.comfort.mix_fraction_for_temperature_ip` | Fraction of stream 1 for a target temperature. |
| `pyrmathpsychro.comfort.mix_fraction_for_humidity_ip` | Fraction of stream 1 for a target humidity ratio. |
| `pyrmathpsychro.comfort.sensible_heat_ip` | Sensible heat of a stream with no condensate. |
| `pyrmathpsychro.comfort.coil_loads_ip` | Loads of a cooling and dehumidifying coil. |
| `pyrmathpsychro.comfort.humidify_steam_ip` | Add steam to a stream. |
| `pyrmathpsychro.comfort.humidify_adiabatic_ip` | Spray or pad humidifier. |
| `pyrmathpsychro.comfort.coil_bypass_ip` | Coil with a bypass factor. |
| `pyrmathpsychro.comfort.bypass_factor_of_ip` | Bypass factor from enthalpies. |
| `pyrmathpsychro.comfort.dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

### Comfort indices and air processes with an uncertainty

The module `pyrmathpsychro.comfort_u` has `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u`. Give each input as a `(value, std_dev)` pair. The six comfort functions also have an `_f32` form and take `fit_uncertainty` in the unit of the result. A function returns `Measured(value, std_dev, note)`, or a dict of `Measured` for a process. Invalid input raises the usual `ValueError`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"degree_of_saturation"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Degree of saturation, in 1. `call` gives a dictionary with the key `degree_of_saturation`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure at `t_dry_bulb` is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "degree_of_saturation", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'degree_of_saturation': 0.49798012418513304}
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_density"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Density of dry air, in kg/m3. `call` gives a dictionary with the key `dry_air_density`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_density", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'dry_air_density': 1.1839581498317484}
```

**Method:** It applies the ideal gas law to dry air.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Enthalpy of dry air, in J/kg. `call` gives a dictionary with the key `dry_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_enthalpy", "si", {"t_dry_bulb": 25.0})
print(result)
```

```text
{'dry_air_enthalpy': 25150.0}
```

**Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"dry_air_volume"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Volume of dry air, in m3/kg. `call` gives a dictionary with the key `dry_air_volume`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("dry_air_volume", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'dry_air_volume': 0.8446244490500862}
```

**Method:** It applies the ideal gas law to dry air.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_enthalpy_and_t_dry_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_enthalpy_and_t_dry_bulb", "si", {"enthalpy": 50000.0, "t_dry_bulb": 25.0}
)
print(result)
```

```text
{'hum_ratio': 0.009754661432777234}
```

**Method:** It solves the enthalpy equation for the humidity ratio.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(result)
```

```text
{'hum_ratio': 0.009881043690749587}
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_specific_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | `float` | kg/kg | specific humidity (kg of water per kg of moist air) | 0 or more and below 1. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `specific_hum` is below 0, or is 1 or above. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_specific_hum", "si", {"specific_hum": 0.01})
print(result)
```

```text
{'hum_ratio': 0.010101010101010102}
```

**Method:** It divides the specific humidity by one minus the specific humidity.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure at the dew point is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_t_dew_point", "si", {"t_dew_point": 13.9, "pressure": 101325.0})
print(result)
```

```text
{'hum_ratio': 0.009904567998624927}
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "hum_ratio_from_t_wet_bulb",
    "si",
    {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0},
)
print(result)
```

```text
{'hum_ratio': 0.010017730012246363}
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"hum_ratio_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio, in kg/kg. `call` gives a dictionary with the key `hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `vap_pres` is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("hum_ratio_from_vap_pres", "si", {"vap_pres": 1500.0, "pressure": 101325.0})
print(result)
```

```text
{'hum_ratio': 0.009345529676934635}
```

**Method:** It uses the ratio of the molar masses of water and dry air.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_density"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Density of moist air, in kg/m3. `call` gives a dictionary with the key `moist_air_density`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "moist_air_density", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'moist_air_density': 1.1768752484970857}
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Enthalpy of moist air per kg of dry air, in J/kg. `call` gives a dictionary with the key `moist_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("moist_air_enthalpy", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01})
print(result)
```

```text
{'moist_air_enthalpy': 50625.0}
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"moist_air_volume"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Volume of moist air per kg of dry air, in m3/kg. `call` gives a dictionary with the key `moist_air_volume`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "moist_air_volume", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'moist_air_volume': 0.8582048108240939}
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "rel_hum_from_hum_ratio", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'rel_hum': 0.5059241679834836}
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_dew_point` is above `t_dry_bulb`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("rel_hum_from_t_dew_point", "si", {"t_dry_bulb": 25.0, "t_dew_point": 13.9})
print(result)
```

```text
{'rel_hum': 0.5011717159105903}
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature is outside -100 to 200 or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "rel_hum_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
)
print(result)
```

```text
{'rel_hum': 0.5068069530460323}
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"rel_hum_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0 or more. |

**Result:** Relative humidity, as a fraction, in 1. `call` gives a dictionary with the key `rel_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("rel_hum_from_vap_pres", "si", {"t_dry_bulb": 25.0, "vap_pres": 1500.0})
print(result)
```

```text
{'rel_hum': 0.4733031063454072}
```

**Method:** It divides the vapour pressure by the saturation pressure.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_air_enthalpy"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Enthalpy of saturated air per kg of dry air, in J/kg. `call` gives a dictionary with the key `sat_air_enthalpy`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_air_enthalpy", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'sat_air_enthalpy': 76306.66020142043}
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Humidity ratio of saturated air, in kg/kg. `call` gives a dictionary with the key `sat_hum_ratio`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- An input is outside its allowed range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The saturation pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_hum_ratio", "si", {"t_dry_bulb": 25.0, "pressure": 101325.0})
print(result)
```

```text
{'sat_hum_ratio': 0.02008112274834953}
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sat_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |

**Result:** Saturation vapour pressure, in Pa. `call` gives a dictionary with the key `sat_vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})
print(result)
```

```text
{'sat_vap_pres': 3169.2164701436163}
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"sea_level_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | `float` | Pa | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000. |
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Pressure reduced to sea level, in Pa. `call` gives a dictionary with the key `sea_level_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "sea_level_pressure",
    "si",
    {"station_pressure": 100000.0, "altitude": 100.0, "t_dry_bulb": 25.0},
)
print(result)
```

```text
{'sea_level_pressure': 101151.20055471196}
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"specific_hum_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Specific humidity, in kg/kg. `call` gives a dictionary with the key `specific_hum`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("specific_hum_from_hum_ratio", "si", {"hum_ratio": 0.01})
print(result)
```

```text
{'specific_hum': 0.009900990099009901}
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"standard_atm_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |

**Result:** Pressure of the standard atmosphere, in Pa. `call` gives a dictionary with the key `standard_atm_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `altitude` is so high that the base of the formula is negative, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("standard_atm_pressure", "si", {"altitude": 100.0})
print(result)
```

```text
{'standard_atm_pressure': 100129.43294424526}
```

**Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"standard_atm_temperature"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |

**Result:** Temperature of the standard atmosphere, in degC. `call` gives a dictionary with the key `standard_atm_temperature`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("standard_atm_temperature", "si", {"altitude": 100.0})
print(result)
```

```text
{'standard_atm_temperature': 14.35}
```

**Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"station_pressure"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | `float` | Pa | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000. |
| `altitude` | `float` | m | height above sea level | no limit in the code; the tests cover -500 to 10000. |
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. |

**Result:** Pressure at the station, in Pa. `call` gives a dictionary with the key `station_pressure`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "station_pressure",
    "si",
    {"sea_level_pressure": 101325.0, "altitude": 100.0, "t_dry_bulb": 25.0},
)
print(result)
```

```text
{'station_pressure': 100171.8214359641}
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_celsius_from_t_kelvin"`. The variants are `"si"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | `float` | K | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15. |

**Result:** Temperature in degrees Celsius, in degC. `call` gives a dictionary with the key `t_celsius`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_celsius_from_t_kelvin", "si", {"t_kelvin": 298.15})
print(result)
```

```text
{'t_celsius': 25.0}
```

**Method:** It subtracts 273.15 from the input.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dew_point_from_hum_ratio",
    "si",
    {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dew_point': 14.04536872887272}
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(result)
```

```text
{'t_dew_point': 13.86397326950961}
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_t_wet_bulb"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_wet_bulb` | `float` | degC | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dew_point_from_t_wet_bulb",
    "si",
    {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dew_point': 14.072239248051606}
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dew_point_from_vap_pres"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `vap_pres` | `float` | Pa | partial pressure of the water vapour in the air | 0.0014051 to 1555074. |

**Result:** Dew-point temperature, in degC. `call` gives a dictionary with the key `t_dew_point`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `vap_pres` or `t_dry_bulb` is outside its range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_vap_pres", "si", {"t_dry_bulb": 25.0, "vap_pres": 1500.0})
print(result)
```

```text
{'t_dew_point': 13.022325591987656}
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dry_bulb_from_enthalpy_and_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | `float` | J/kg | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |

**Result:** Dry-bulb temperature, in degC. `call` gives a dictionary with the key `t_dry_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or the result is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dry_bulb_from_enthalpy_and_hum_ratio", "si", {"enthalpy": 50000.0, "hum_ratio": 0.01}
)
print(result)
```

```text
{'t_dry_bulb': 24.390005855943784}
```

**Method:** It solves the enthalpy equation for the temperature.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_dry_bulb_from_moist_air_volume_and_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | `float` | m3/kg | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Dry-bulb temperature, in degC. `call` gives a dictionary with the key `t_dry_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    "si",
    {"volume": 0.85, "hum_ratio": 0.01, "pressure": 101325.0},
)
print(result)
```

```text
{'t_dry_bulb': 22.14955647375757}
```

**Method:** It solves the ideal gas law for the temperature.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_fahrenheit_from_t_rankine"`. The variants are `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | `float` | degR | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67. |

**Result:** Temperature in degrees Fahrenheit, in degF. `call` gives a dictionary with the key `t_fahrenheit`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The shift gives a result that is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_fahrenheit_from_t_rankine", "ip", {"t_rankine": 536.67})
print(result)
```

```text
{'t_fahrenheit': 76.99999999999994}
```

**Method:** It subtracts 459.67 from the input.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_kelvin_from_t_celsius"`. The variants are `"si"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | `float` | degC | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200. |

**Result:** Temperature in kelvin, in K. `call` gives a dictionary with the key `t_kelvin`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_kelvin_from_t_celsius", "si", {"t_celsius": 25.0})
print(result)
```

```text
{'t_kelvin': 298.15}
```

**Method:** It adds 273.15 to the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_rankine_from_t_fahrenheit"`. The variants are `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | `float` | degF | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392. |

**Result:** Temperature in degrees Rankine, in degR. `call` gives a dictionary with the key `t_rankine`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- The shift gives a result that is not finite. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("t_rankine_from_t_fahrenheit", "ip", {"t_fahrenheit": 77.0})
print(result)
```

```text
{'t_rankine': 536.6700000000001}
```

**Method:** It adds 459.67 to the input.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_hum_ratio", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'t_wet_bulb': 17.98567430224702}
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- The vapour pressure is not below `pressure`. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
)
print(result)
```

```text
{'t_wet_bulb': 17.889342251605253}
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"t_wet_bulb_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Wet-bulb temperature, in degC. `call` gives a dictionary with the key `t_wet_bulb`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).
- `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. The error kind is `inconsistent_inputs`. Python raises `InconsistentInputsError` (also a `ValueError`).
- The search for the answer does not reach its aim. The error kind is `no_convergence`. The search always ends, so this error is very rare. Python raises `NoConvergenceError` (also an `ArithmeticError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "t_wet_bulb_from_t_dew_point",
    "si",
    {"t_dry_bulb": 25.0, "t_dew_point": 13.9, "pressure": 101325.0},
)
print(result)
```

```text
{'t_wet_bulb': 17.908422418200157}
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_hum_ratio"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `hum_ratio` is negative or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_hum_ratio", "si", {"hum_ratio": 0.01, "pressure": 101325.0})
print(result)
```

```text
{'vap_pres': 1603.383205816962}
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_rel_hum"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `rel_hum` | `float` | 1 | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` or `rel_hum` is outside its range. A common cause is 50 for 50 %. Pass 0.5.

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(result)
```

```text
{'vap_pres': 1584.6082350718082}
```

**Method:** It multiplies the saturation pressure by the relative humidity.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vap_pres_from_t_dew_point"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | `float` | degC | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. |

**Result:** Vapour pressure, in Pa. `call` gives a dictionary with the key `vap_pres`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dew_point` is outside -100 to 200. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 13.9})
print(result)
```

```text
{'vap_pres': 1588.3216564339803}
```

**Method:** It takes the saturation pressure at the dew point.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `call(name: str, variant: str, inputs: Mapping[str, SupportsFloat]) -> dict[str, float]`, with `name` set to `"vapor_pressure_deficit"`. The variants are `"si"` and `"ip"`. `call32` takes the same arguments with f32 (32-bit) numbers.

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | `float` | degC | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. |
| `hum_ratio` | `float` | kg/kg | humidity ratio (kg of water per kg of dry air) | 0 or more. |
| `pressure` | `float` | Pa | total air pressure | above 0; the tests cover 1000 to 1000000. |

**Result:** Vapour pressure deficit, in Pa. `call` gives a dictionary with the key `vapor_pressure_deficit`.

**Errors:**

- An input is NaN (not a number) or infinite. The error kind is `non_finite`. Python raises `NonFiniteError` (also a `ValueError`).
- `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. The error kind is `out_of_range`. Python raises `OutOfRangeError` (also a `ValueError`).

**Example:**

```python
import pyrmathpsychro as psy

result = psy.call(
    "vapor_pressure_deficit", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
)
print(result)
```

```text
{'vapor_pressure_deficit': 1565.8332643266544}
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

## Errors

A failed calculation raises a subclass of `PsychroError`. Each class also has a Python built-in base class, so a short `except` can catch it:

| Class | Built-in base | Cause |
|---|---|---|
| `OutOfRangeError` | `ValueError` | an input is outside its limits |
| `InconsistentInputsError` | `ValueError` | the inputs do not make one possible state |
| `NonFiniteError` | `ValueError` | an input is NaN (not a number) or infinite |
| `NoConvergenceError` | `ArithmeticError` | the search for the answer did not reach its aim (very rare) |
| `UnknownFunctionError` | `KeyError` | the function name does not exist |
| `UnknownVariantError` | `ValueError` | the function does not exist in that unit system |
| `LengthMismatchError` | `ValueError` | the buffers of a batch call have different lengths |

`LibraryNotFoundError` (also `OSError`) is raised at `import` time when the package cannot find its compiled code. It is not a `PsychroError`.

A missing or extra input name raises `TypeError`.

Each `PsychroError` has these attributes:

- `kind`: the error kind as text, for example `"out_of_range"`.
- `input`: the name of the input that caused the error, or an empty text.
- `function` and `variant`: the function and the unit system of the call.
- `code` and `status`: the numbers of the error, for programs that need them.

Catch a `PsychroError` and read the attributes:

```python
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except psy.PsychroError as error:
    print(type(error).__name__)
    print(error.kind, error.input, error.function, error.variant)
    print(error.status, error.code)
    print(isinstance(error, ValueError))
```

```text
OutOfRangeError
out_of_range rel_hum vap_pres_from_rel_hum si
513 1
True
```

Catch a built-in class when you do not need the details:

```python
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except ValueError as error:
    print("bad value:", error)
```

```text
bad value: vap_pres_from_rel_hum (si): out_of_range on input rel_hum
```

An unknown function name raises a `KeyError`:

```python
import pyrmathpsychro as psy

try:
    psy.call("no_such_function", "si", {})
except KeyError as error:
    print(error)
```

```text
no_such_function (si): unknown_function
```

## Number types

- `call`, `moist_air` and `call_batch` use f64 (64-bit) numbers.
- `call32`, `moist_air32` and `call32_batch` use f32 (32-bit) numbers.
- All forms give Python `float` values. An f32 value becomes a Python `float` with exactly the same value.
- An f32 result has about 7 correct digits. An f64 result has about 15.

The module `pyrmathpsychro.forms` has one name for each function, for example `sat_vap_pres_si`.
The name looks at the types of the numbers that you give it, and it keeps the same name for each form:

- All `float`: the plain form, with the same bits as `call`.
- An `int` or a `fractions.Fraction` in all places: the ratio form. An exact result is a `Fraction`.
- A `float` beside an `int` or a `Fraction`: the plain form. Each `int` must fit in a `float`; 2**53 + 1 is an error.
- `numpy.float32` in all places: the f32 form. The package does not import numpy for you.
- A `bool` is refused with `TypeError`.

```python
from fractions import Fraction

import numpy as np
from pyrmathpsychro import forms

print(forms.sat_vap_pres_si(20.0))
print(forms.sat_vap_pres_si(20))
print(forms.sat_vap_pres_si(Fraction(41, 2)))
print(forms.sat_vap_pres_si(np.float32(20.0)))
print(forms.mix_fraction_for_humidity_si(Fraction(1, 100), Fraction(1, 250), Fraction(1, 125)))
```

```text
2338.8037000739732
2338.8037000739732
2412.2307956853556
2338.8037
2/3
```

A function with a rounded result gives a `float` in the ratio form. `mix_fraction_for_humidity_si` and
`bypass_factor_of_si` give an exact `Fraction`. For an `int` above 2**53, a rounded ratio form raises `ValueError`.

Functions with no such form: `heat_index_in_fitted_range` and `humidex_band` have no f32 form (the result is not a
real number). `batch_kernel` and the batch functions take arrays, and the library does not copy an array to
convert it, so they keep only the f64 and f32 forms of `call_batch` and `call32_batch`.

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

## Accuracy

The results of the Python package are the results of the Rust core, bit for bit. The package tests replay 21,516 stored test rows, f64 and f32 together, and compare the bits with the Rust results.

The Rust core was compared with a calculation with 50 digits, with PsychroLib values, with table values and, for five functions, with CoolProp values. In the largest comparison, every result was inside its limit:

- The largest relative error of a result that is not near 0 was 5.2e-10 (the function `t_dew_point_from_hum_ratio`, SI).
- The largest absolute error was 8.8e-7 J/kg, on an enthalpy of about 50000 J/kg. The relative error there was 2e-14.
- The temperature conversions are exact up to 2.8e-14 degrees.

The equations are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1, as PsychroLib implements them. Nobody on the project has read the handbook. ASHRAE does not certify, approve or endorse this library. It does not replace a check of the result by a qualified person.

See the [measured accuracy](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md) for every function.

## Release notes

Newest first. This list shows what a Python user can see. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-psychro/blob/main/CHANGELOG.md) has all the notes, also for the other languages.

### 0.1.1 - 2026-12-13

First release of `pyrmathpsychro` on PyPI.

- All 45 functions, the moist-air states and the batch calls, in f64 and in f32 (32-bit) numbers.
- One wheel holds the compiled module and a layer that calls the C library, so you install one package.
- The module `pyrmathpsychro.psychrolib` offers the function names of PsychroLib, so code written for PsychroLib needs few changes.

Known limit: for a state whose wet bulb would be above the boiling point of the pressure (for example dry bulb 200 degC, humidity ratio 0.2, 101325 Pa), `t_wet_bulb_from_hum_ratio` and the functions that use it give the same result as PsychroLib 2.5.0 (199.99974 degC in that example). The result is not physical there.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
