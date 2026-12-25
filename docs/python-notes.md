# pyrmathpsychro: notes for Python users

## Function names and unit systems

One function, `call`, evaluates all 45 functions.
Give the function name, the unit system and a dictionary of the inputs.
The unit system is `"si"` (degC, Pa, J/kg, m³/kg) or `"ip"` (degF, psi, Btu/lb, ft³/lb).
There is no global unit setting.

```python
import pyrmathpsychro as psy

info = psy.functions["sat_vap_pres"]
print(info.inputs, info.outputs, info.variants)
print(psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0}))
print(psy.call("sat_vap_pres", "ip", {"t_dry_bulb": 77.0}))
```

Relative humidity is a fraction from 0 to 1.
The humidity ratio is kg/kg or lb/lb.
The four temperature conversions exist in one unit system only; `has(name, variant)` tells you which.

## Number types

You can give `float` or `int` values, or objects with a `__float__` method.
`call` calculates in f64.
`call32` rounds each input to f32, calculates, and rounds each output once to f32.
Both forms return Python `float` values.

```python
import pyrmathpsychro as psy

print(psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25})["sat_vap_pres"])
print(psy.call32("sat_vap_pres", "si", {"t_dry_bulb": 25})["sat_vap_pres"])
```

## States

`calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb` calculate a complete state.
`call` returns the eight properties as a dictionary.
`moist_air` returns them as an immutable `MoistAir` dataclass.
The property that you supply is also in the result.

```python
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
air = psy.moist_air("calc_from_t_wet_bulb", "si", inputs)
print(f"{air.rel_hum:.4f} {air.hum_ratio:.6f}")
```

## Buffers such as array and NumPy arrays

`call_batch` and `call32_batch` evaluate one function over many values.
Give one buffer for each input and each output, and one buffer of 32-bit integers for the status.
All buffers are C-contiguous and have the same length.
The item format is `d` for `call_batch` and `f` for `call32_batch`.
A status of 0 is a success.
A failed item has NaN outputs and the status of the error that `call` raises.

```python
from array import array

import pyrmathpsychro as psy

inputs = {"t_dry_bulb": array("d", [20.0, 25.0, 500.0])}
out = {"sat_vap_pres": array("d", [0.0] * 3)}
status = array("i", [0] * 3)
psy.call_batch("sat_vap_pres", "si", inputs, out, status)
print(list(out["sat_vap_pres"]), list(status))
```

A buffer with a wrong format raises `BufferError`.
Buffers with different lengths raise `LengthMismatchError`.
In both cases the function writes nothing.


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

## NaN and infinity

A NaN or infinite input raises `NonFiniteError`.

```python
import math

import pyrmathpsychro as psy

try:
    psy.call("sat_vap_pres", "si", {"t_dry_bulb": math.nan})
except psy.NonFiniteError as error:
    print(error.kind, error.input)
```

## Exceptions

A failed calculation raises a subclass of `PsychroError`.
The low byte of `error.status` is the code, which is also `error.code`.
The rest of the status is the position of the input, counted from 1, or 0.

| Code | `kind` | Python class | Also a subclass of |
|---|---|---|---|
| 1 | `out_of_range` | `OutOfRangeError` | `ValueError` |
| 2 | `inconsistent_inputs` | `InconsistentInputsError` | `ValueError` |
| 3 | `no_convergence` | `NoConvergenceError` | `ArithmeticError` |
| 4 | `non_finite` | `NonFiniteError` | `ValueError` |
| 100 | `unknown_function` | `UnknownFunctionError` | `KeyError` |
| 101 | `unknown_variant` | `UnknownVariantError` | `ValueError` |
| 102 | `length_mismatch` | `LengthMismatchError` | `ValueError` |

A missing or extra input name raises `TypeError`.

## Threads and the GIL

The library keeps no state between calls, so threads can call it at the same time.
`call_batch` and `call32_batch` release the GIL while the Rust code runs.
The scalar functions of the pyo3 module keep the GIL.
The `ctypes` layer releases the GIL during each C call.

## pyo3 module and ctypes layer

The package takes its functions from the compiled pyo3 module.
Without that module, for example in a source checkout, the `ctypes` layer gives the same functions.
Both layers return the same bits and raise the same exception classes.
The package always needs the C library at import time: a file in `_lib/`, or the pyo3 module file itself.
The source package has no built C library: the module keeps the exported C functions (`python/pyo3/src/keep.rs`, written by `tools/gen_keep.py`), and the `ctypes` layer loads the module file as its last choice.
The wheels for free-threaded Python (3.14t) use the cargo feature `free-threaded` and `--no-default-features`, because the abi3 wheels cannot run there.
The workflow `wheels.yml` builds the source package and these wheels as artifacts named `extra-...`, and the job `publish` does not take them.
This code shows which layer is in use:

```python
import inspect

import pyrmathpsychro as psy

print(inspect.isbuiltin(psy.call))  # True: pyo3 module
```

## Differences from the Rust API

- Rust has one function for each name in the modules `si`, `ip`, `si32` and `ip32`. Python has `call`.
- Errors are exceptions, not `Result` values.
- `__version__` gives the version of the Rust crate.
