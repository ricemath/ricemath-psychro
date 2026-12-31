# Worked examples

These examples calculate common air properties from measurements.

## Find the dew point for a room

The room air is 25 degC and relative humidity is 0.5 (50 %). The dew point tells when water can condense on a cool surface.

```rust
use ricemath_psychro::si;
let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
println!("Dew point: {dew_point:.2} degC");
```

```python
import pyrmathpsychro as psy
result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5})
print(f"Dew point: {result['t_dew_point']:.2f} degC")
```

Printed result:

```text
Dew point: 13.86 degC
```

A surface cooler than this value can collect condensation.

## Estimate water in outdoor air

Outdoor air is 25 degC, 50 % relative humidity, and 101325 Pa. Humidity ratio gives water mass for each kilogram of dry air.

```rust
use ricemath_psychro::si;
let ratio = si::hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)?;
println!("Humidity ratio: {ratio:.6} kg/kg dry air");
```

```python
import pyrmathpsychro as psy
result = psy.call("hum_ratio_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0})
print(f"Humidity ratio: {result['hum_ratio']:.6f} kg/kg dry air")
```

Printed result:

```text
Humidity ratio: 0.009881 kg/kg dry air
```

This value helps compare moisture loads between air samples.

## Check pressure at a station

A weather station is 500 m above sea level. Its measured pressure is 95461 Pa and air temperature is 20 degC.

```rust
use ricemath_psychro::si;
let sea_level = si::sea_level_pressure(95_461.0, 500.0, 20.0)?;
println!("Sea-level pressure: {sea_level:.0} Pa");
```

```python
import pyrmathpsychro as psy
result = psy.call("sea_level_pressure", "si", {"station_pressure": 95461.0, "altitude": 500.0, "t_dry_bulb": 20.0})
print(f"Sea-level pressure: {result['sea_level_pressure']:.0f} Pa")
```

Printed result:

```text
Sea-level pressure: 101156 Pa
```

The adjusted value lets weather reports compare pressure across elevations.
