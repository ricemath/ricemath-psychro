# Psychrometrics: first steps

Air always holds some water. This notebook shows how to use `pyrmathpsychro`, the Python package of the ricemath-psychro library, to work out the water in air. You need no knowledge of Rust. Each step is short. Read a cell, run it, and check the printed result.

## What the library does

The library does the sums about moist air. You give it a few facts, such as the dry-bulb temperature in degrees Celsius (degC) and the relative humidity as a fraction. It gives you other facts, such as the dew point. The package has 45 functions. Each one has an SI form (degC, pascal, joule) and an IP form (degF, psi, Btu). Relative humidity is always a fraction from 0 to 1. So 50 % is 0.5.

## Install the package

This line installs the package into the notebook. Run it once.

```python
%pip install -q pyrmathpsychro==0.1.2
```

## Import it

The package is imported under the short name `psy`. The count below shows that all 45 functions are there.

```python
import pyrmathpsychro as psy

print(len(psy.names), "functions")
```

## Task 1: dew point from relative humidity

The dew point is the temperature at which water starts to drop out of air. Here the dry-bulb temperature is 25 degC and the relative humidity is 0.5. The function is `t_dew_point_from_rel_hum`. The result is in degC.

```python
result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print("Dew point:", round(result["t_dew_point"], 2), "degC")
result["t_dew_point"]
```

## Task 2: the complete state of moist air

A complete state gives every property at once. The inputs are the dry-bulb temperature (degC), the relative humidity (fraction) and the total pressure (Pa). Sea-level pressure is 101325 Pa. The result has the wet-bulb temperature (degC) and the enthalpy (J/kg of dry air).

```python
air = psy.moist_air("calc_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0})
print("Dew point:", round(air.t_dew_point, 2), "degC")
print("Wet bulb:", round(air.t_wet_bulb, 2), "degC")
print("Enthalpy:", round(air.moist_air_enthalpy), "J/kg dry air")
```

## Task 3: standard atmosphere and station pressure

At 500 m above sea level, the standard atmosphere gives a pressure in pascal (Pa) and a temperature in degC. A station pressure of 90000 Pa is reduced to sea level with the air temperature of 20 degC. The reduction then runs back to the station.

```python
p_std = psy.call("standard_atm_pressure", "si", {"altitude": 500.0})["standard_atm_pressure"]
t_std = psy.call("standard_atm_temperature", "si", {"altitude": 500.0})["standard_atm_temperature"]
print("Standard pressure at 500 m:", round(p_std, 1), "Pa")
print("Standard temperature at 500 m:", t_std, "degC")
sea = psy.call("sea_level_pressure", "si", {"station_pressure": 90000.0, "altitude": 500.0, "t_dry_bulb": 20.0})
print("Sea-level pressure:", round(sea["sea_level_pressure"], 1), "Pa")
```

## An error, and how to read it

A relative humidity of 50 is wrong. It should be 0.5, because the limit is 1. The package stops with an error. The error names the input that is out of range, so you know what to change.

```python
try:
    psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 50.0})
except psy.OutOfRangeError as error:
    print("Error:", error)
    print("Bad input:", error.input)
```

## A table made with a loop

This loop makes a table of dew points. The dry-bulb temperature goes from 0 degC to 30 degC in steps of 10 degC. The relative humidity is 0.5 for every row.

```python
print("Dry bulb (degC)   Dew point (degC)")
for t in (0.0, 10.0, 20.0, 30.0):
    value = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": t, "rel_hum": 0.5})["t_dew_point"]
    print(f"{t:15.1f}   {value:16.4f}")
```

## Exercise

Exercise: the air is at 25 degC and the relative humidity is 0.8. Find the dew point in degC. Is it above or below 20 degC? Write your answer before you run the next cell.

## Answer to the exercise

The answer is in the next cell. The dew point at 0.8 is above 20 degC, because the air is close to saturation.

```python
dew = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.8})["t_dew_point"]
print("Dew point at 25 degC and 0.8:", round(dew, 2), "degC")
print("Above 20 degC:", dew > 20.0)
```

## Links

The function page for the dew point is in the [Python guide](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md#t_dew_point_from_rel_hum). The source of the call function is [_call.py](https://github.com/ricemath/ricemath-psychro/blob/main/python/pyrmathpsychro/_call.py). The guides for these tasks are the [dew point guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/dew-point-from-relative-humidity.md), the [moist-air guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/moist-air-state.md) and the [atmosphere guide](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/standard-atmosphere-and-station-pressure.md).
