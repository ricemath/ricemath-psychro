# pyrmathpsychro

`pyrmathpsychro` calculates the properties of moist air in Python.
It gives dew point, wet bulb, relative humidity, humidity ratio, vapour pressure, enthalpy, density and volume.
It has 45 functions, in SI units and in IP (inch-pound) units.
It is for engineers and scientists who work on HVAC, drying, buildings and weather.
Each function calls the Rust core, so Python gets the same bits as the Rust result.

## Install

```sh
pip install pyrmathpsychro
```

The package needs Python 3.11 or newer.
Each wheel uses the abi3 interface, so one wheel works on all Python versions from 3.11.
Wheels are built for these platforms:

- Linux x86_64 and aarch64 (manylinux)
- macOS x86_64 and arm64 (macOS 11.0 or newer)
- Windows AMD64

The wheel has no runtime dependency.

See the [install guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-psychro/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-psychro/blob/main/docs/python-notes.md).

## Example

Calculate the state of air at 25 degC, 50 % relative humidity and 101325 Pa:

```python
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0}
air = psy.moist_air("calc_from_rel_hum", "si", inputs)
print(f"dew point: {air.t_dew_point:.2f} degC")
print(f"wet bulb: {air.t_wet_bulb:.2f} degC")
print(f"enthalpy: {air.moist_air_enthalpy:.0f} J/kg")
```

Output:

```text
dew point: 13.86 degC
wet bulb: 17.89 degC
enthalpy: 50322 J/kg
```

Relative humidity is a fraction from 0 to 1, not a percentage.

## What you can calculate

`call(name, variant, inputs)` evaluates one function.
`name` is a function name, `variant` is `"si"` or `"ip"`, and `inputs` is a dictionary of named values.
`names` lists all functions. `functions[name]` gives the input names, output names and unit systems.

- Complete states: `calc_from_rel_hum`, `calc_from_t_dew_point` and `calc_from_t_wet_bulb`.
- Humidity conversions between relative humidity, humidity ratio, specific humidity, vapour pressure, dew point and wet bulb.
- Moist air: enthalpy, density, volume, degree of saturation and vapour pressure deficit.
- Dry air and saturated air: enthalpy, density, volume, saturation pressure and saturation humidity ratio.
- Atmosphere: standard pressure and temperature, station pressure and sea-level pressure.
- Temperature conversions.

`moist_air` returns a state as a `MoistAir` record with eight fields.
`call_batch` evaluates one function over many values in buffers, for example `array.array` or NumPy arrays.

## PsychroLib names

`pyrmathpsychro.psychrolib` has the function names of [PsychroLib](https://github.com/psychrometrics/psychrolib).
To move a program, change the import line:

```python
from pyrmathpsychro import psychrolib as psy

psy.SetUnitSystem(psy.SI)
dew_point = psy.GetTDewPointFromRelHum(25.0, 0.5)
```

`SetUnitSystem`, `GetUnitSystem`, `isIP`, `SI` and `IP` work as in PsychroLib.
Arguments are positional-only.
This package is not a part of the PsychroLib project.

## Errors and number types

A failed calculation raises a subclass of `PsychroError`:

- `OutOfRangeError` (also `ValueError`)
- `InconsistentInputsError` (also `ValueError`)
- `NonFiniteError` (also `ValueError`)
- `NoConvergenceError` (also `ArithmeticError`)
- `UnknownFunctionError` (also `KeyError`)
- `UnknownVariantError` (also `ValueError`)
- `LengthMismatchError` (also `ValueError`), for batch buffers

Each error has the fields `kind`, `input`, `function`, `variant`, `code` and `status`.
A missing or extra input name raises `TypeError`.

`call`, `moist_air` and `call_batch` use f64 values.
`call32`, `moist_air32` and `call32_batch` use f32 inputs and outputs.
Both forms return Python floats; an f32 value becomes a Python float exactly.

## Accuracy

The tests replay 21,516 fixture rows, f64 and f32 together, and compare the bits with the Rust core results.
The fixtures of the Rust core come from a 50-digit calculation, PsychroLib values, table values and CoolProp values.
The equations are those of the ASHRAE Handbook - Fundamentals (2017), chapter 1, as PsychroLib implements them.
See the [measured accuracy](https://github.com/ricemath/ricemath-psychro/blob/main/docs/accuracy-measured.md) and the [Python guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [`ricemath-psychro`](https://crates.io/crates/ricemath-psychro).
The source is at <https://github.com/ricemath/ricemath-psychro>.

## Licence

`MIT OR Apache-2.0`

The file `NOTICE` in the wheel has the notice of PsychroLib (MIT licence), the source of the function names, constants and test values.
