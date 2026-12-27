# ricemath psychro for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which water starts to drop out of the air. People who design heating and cooling systems use it, and so do people who work on weather, greenhouses and drying rooms. For example, a room is at 25 degrees Celsius with 50 % relative humidity. Water starts to drop on any surface in that room that is colder than 13.9 degrees Celsius, so you know if a cold pipe will get wet.

These functions call the C library of `ricemath-psychro`. MATLAB and Octave do no arithmetic of their own.

## Install

This package is not on a package index or on File Exchange. Build it from a copy of the source. You need Rust, Python 3 and a C compiler.

### Build with Octave

You need Octave 8.0.0 or later with `mkoctfile`. Run these commands in the top folder of the source:

```sh
cargo build --release -p ricemath-psychro-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/generated -Imatlab/src \
  -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_psychro_capi.a \
  -ldl -lpthread -lm -o target/matlab/ricemath_psychro_mex.mex
```

Then start Octave in the same folder. Make the package, install it and load it:

```matlab
addpath('matlab/pkg');
archive = build_pkg(tempname(), 'target/matlab/ricemath_psychro_mex.mex');
pkg('install', archive);
pkg('load', 'ricemath-psychro');
```

To use the functions without the package, add the folders to the path:

```matlab
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

### Build with MATLAB

Build the C library with the `cargo` command above. Then run this `mex` line in MATLAB on Linux:

```matlab
mex -Icapi/generated -Imatlab/src -Imatlab/generated matlab/src/mex_core.c ...
    target/release/libricemath_psychro_capi.a -ldl -lpthread -lm ...
    -output target/matlab/ricemath_psychro_mex
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

We test these functions with Octave only. We did not test them with MATLAB, because we have no MATLAB licence. If you use MATLAB, run `checkcode` on the files first.

## Quick start

A call that succeeds:

```matlab
t_dew = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 0.5);
printf('dew point: %.12g degC\n', t_dew);
```

```text
dew point: 13.8639732695 degC
```

A call with a bad input. The relative humidity is a fraction, so 50 is too large:

```matlab
[t_dew, err] = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 50);
printf('%s: %s\n', err.kind_name, err.message);
```

```text
out_of_range: input `rel_hum` is out of range
```

## Example

This is the script `matlab/examples/example.m` and its output.

```matlab
% Example calls of the ricemath psychro functions.
% Copyright (c) 2026 Kevin J. Rice

% SI, double: dew point from dry-bulb temperature and relative humidity.
t_dew = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 0.5);
fprintf('dew point: %.12g degC\n', t_dew);

% IP, double: wet bulb from dry bulb, relative humidity and pressure.
t_wet = ricemath.psychro.t_wet_bulb_from_rel_hum_ip(77, 0.5, 14.696);
fprintf('wet bulb: %.12g degF\n', t_wet);

% An array input gives an array result.
p_sat = ricemath.psychro.sat_vap_pres_si([10 20 30]);
fprintf('saturation pressure: %.12g Pa\n', p_sat);

% A complete state is a struct.
state = ricemath.psychro.calc_from_rel_hum_si(25, 0.5, 101325);
fprintf('humidity ratio: %.12g kg/kg\n', state.hum_ratio);
fprintf('enthalpy: %.12g J/kg\n', state.moist_air_enthalpy);

% single: the f32 form takes and gives single values.
p_atm = ricemath.psychro.standard_atm_pressure_si_f32(single(1000));
fprintf('pressure at 1000 m: %.12g Pa (%s)\n', p_atm, class(p_atm));

% Two outputs: a bad input does not throw.
[result, err] = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 50);
fprintf('result is empty: %d\n', isempty(result));
fprintf('error: %s: %s\n', err.kind_name, err.message);
```

<!-- expected output of matlab/examples/example.m -->
```text
dew point: 13.8639732695 degC
wet bulb: 64.1960550313 degF
saturation pressure: 1227.99527544 Pa
saturation pressure: 2338.80370007 Pa
saturation pressure: 4246.03024359 Pa
humidity ratio: 0.00988104369075 kg/kg
enthalpy: 50321.9588022 J/kg
pressure at 1000 m: 89874.515625 Pa (single)
result is empty: 1
error: out_of_range: input `rel_hum` is out of range
```

## Functions

Each function has an SI form (`_si`) and an IP form (`_ip`), and each form has a `single` form (`_f32`). The four temperature-scale functions exist in one unit system each. SI units are degrees Celsius, pascals, kilograms and metres. IP units are degrees Fahrenheit, psi, pounds and feet.

The table gives each C export, its MATLAB call, its arguments and its results with units. A function with more than one result gives a struct with these field names.

| C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|
| `rm_psychro_calc_from_rel_hum_si` | `result = ricemath.psychro.calc_from_rel_hum_si(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (kg/kg), `t_wet_bulb` (degC), `t_dew_point` (degC), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_rel_hum_si_f32` | `result = ricemath.psychro.calc_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (kg/kg), `t_wet_bulb` (degC), `t_dew_point` (degC), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_rel_hum_ip` | `result = ricemath.psychro.calc_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (lb/lb), `t_wet_bulb` (degF), `t_dew_point` (degF), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_rel_hum_ip_f32` | `result = ricemath.psychro.calc_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (lb/lb), `t_wet_bulb` (degF), `t_dew_point` (degF), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_dew_point_si` | `result = ricemath.psychro.calc_from_t_dew_point_si(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `hum_ratio` (kg/kg), `t_wet_bulb` (degC), `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_dew_point_si_f32` | `result = ricemath.psychro.calc_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `hum_ratio` (kg/kg), `t_wet_bulb` (degC), `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_dew_point_ip` | `result = ricemath.psychro.calc_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `hum_ratio` (lb/lb), `t_wet_bulb` (degF), `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_dew_point_ip_f32` | `result = ricemath.psychro.calc_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `hum_ratio` (lb/lb), `t_wet_bulb` (degF), `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_wet_bulb_si` | `result = ricemath.psychro.calc_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (kg/kg), `t_dew_point` (degC), `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_wet_bulb_si_f32` | `result = ricemath.psychro.calc_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (kg/kg), `t_dew_point` (degC), `rel_hum` (1), `vap_pres` (Pa), `moist_air_enthalpy` (J/kg), `moist_air_volume` (m3/kg), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_wet_bulb_ip` | `result = ricemath.psychro.calc_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (lb/lb), `t_dew_point` (degF), `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_calc_from_t_wet_bulb_ip_f32` | `result = ricemath.psychro.calc_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (lb/lb), `t_dew_point` (degF), `rel_hum` (1), `vap_pres` (psi), `moist_air_enthalpy` (Btu/lb), `moist_air_volume` (ft3/lb), `degree_of_saturation` (1) |
| `rm_psychro_degree_of_saturation_si` | `degree_of_saturation = ricemath.psychro.degree_of_saturation_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `degree_of_saturation` (1) |
| `rm_psychro_degree_of_saturation_si_f32` | `degree_of_saturation = ricemath.psychro.degree_of_saturation_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `degree_of_saturation` (1) |
| `rm_psychro_degree_of_saturation_ip` | `degree_of_saturation = ricemath.psychro.degree_of_saturation_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `degree_of_saturation` (1) |
| `rm_psychro_degree_of_saturation_ip_f32` | `degree_of_saturation = ricemath.psychro.degree_of_saturation_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `degree_of_saturation` (1) |
| `rm_psychro_dry_air_density_si` | `dry_air_density = ricemath.psychro.dry_air_density_si(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_density` (kg/m3) |
| `rm_psychro_dry_air_density_si_f32` | `dry_air_density = ricemath.psychro.dry_air_density_si_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_density` (kg/m3) |
| `rm_psychro_dry_air_density_ip` | `dry_air_density = ricemath.psychro.dry_air_density_ip(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_density` (lb/ft3) |
| `rm_psychro_dry_air_density_ip_f32` | `dry_air_density = ricemath.psychro.dry_air_density_ip_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_density` (lb/ft3) |
| `rm_psychro_dry_air_enthalpy_si` | `dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_si(t_dry_bulb)` | `t_dry_bulb` | `dry_air_enthalpy` (J/kg) |
| `rm_psychro_dry_air_enthalpy_si_f32` | `dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_si_f32(t_dry_bulb)` | `t_dry_bulb` | `dry_air_enthalpy` (J/kg) |
| `rm_psychro_dry_air_enthalpy_ip` | `dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_ip(t_dry_bulb)` | `t_dry_bulb` | `dry_air_enthalpy` (Btu/lb) |
| `rm_psychro_dry_air_enthalpy_ip_f32` | `dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_ip_f32(t_dry_bulb)` | `t_dry_bulb` | `dry_air_enthalpy` (Btu/lb) |
| `rm_psychro_dry_air_volume_si` | `dry_air_volume = ricemath.psychro.dry_air_volume_si(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_volume` (m3/kg) |
| `rm_psychro_dry_air_volume_si_f32` | `dry_air_volume = ricemath.psychro.dry_air_volume_si_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_volume` (m3/kg) |
| `rm_psychro_dry_air_volume_ip` | `dry_air_volume = ricemath.psychro.dry_air_volume_ip(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_volume` (ft3/lb) |
| `rm_psychro_dry_air_volume_ip_f32` | `dry_air_volume = ricemath.psychro.dry_air_volume_ip_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `dry_air_volume` (ft3/lb) |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si(enthalpy, t_dry_bulb)` | `enthalpy`, `t_dry_bulb` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32(enthalpy, t_dry_bulb)` | `enthalpy`, `t_dry_bulb` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip(enthalpy, t_dry_bulb)` | `enthalpy`, `t_dry_bulb` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dry_bulb)` | `enthalpy`, `t_dry_bulb` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_rel_hum_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_si(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_rel_hum_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_rel_hum_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_rel_hum_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_specific_hum_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si(specific_hum)` | `specific_hum` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_specific_hum_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si_f32(specific_hum)` | `specific_hum` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_specific_hum_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_ip(specific_hum)` | `specific_hum` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_specific_hum_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_ip_f32(specific_hum)` | `specific_hum` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_t_dew_point_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_si(t_dew_point, pressure)` | `t_dew_point`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_t_dew_point_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_si_f32(t_dew_point, pressure)` | `t_dew_point`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_t_dew_point_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_ip(t_dew_point, pressure)` | `t_dew_point`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_t_dew_point_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32(t_dew_point, pressure)` | `t_dew_point`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_t_wet_bulb_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_t_wet_bulb_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_vap_pres_si` | `hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_si(vap_pres, pressure)` | `vap_pres`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_vap_pres_si_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_si_f32(vap_pres, pressure)` | `vap_pres`, `pressure` | `hum_ratio` (kg/kg) |
| `rm_psychro_hum_ratio_from_vap_pres_ip` | `hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_ip(vap_pres, pressure)` | `vap_pres`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_hum_ratio_from_vap_pres_ip_f32` | `hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_ip_f32(vap_pres, pressure)` | `vap_pres`, `pressure` | `hum_ratio` (lb/lb) |
| `rm_psychro_moist_air_density_si` | `moist_air_density = ricemath.psychro.moist_air_density_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_density` (kg/m3) |
| `rm_psychro_moist_air_density_si_f32` | `moist_air_density = ricemath.psychro.moist_air_density_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_density` (kg/m3) |
| `rm_psychro_moist_air_density_ip` | `moist_air_density = ricemath.psychro.moist_air_density_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_density` (lb/ft3) |
| `rm_psychro_moist_air_density_ip_f32` | `moist_air_density = ricemath.psychro.moist_air_density_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_density` (lb/ft3) |
| `rm_psychro_moist_air_enthalpy_si` | `moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_si(t_dry_bulb, hum_ratio)` | `t_dry_bulb`, `hum_ratio` | `moist_air_enthalpy` (J/kg) |
| `rm_psychro_moist_air_enthalpy_si_f32` | `moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_si_f32(t_dry_bulb, hum_ratio)` | `t_dry_bulb`, `hum_ratio` | `moist_air_enthalpy` (J/kg) |
| `rm_psychro_moist_air_enthalpy_ip` | `moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip(t_dry_bulb, hum_ratio)` | `t_dry_bulb`, `hum_ratio` | `moist_air_enthalpy` (Btu/lb) |
| `rm_psychro_moist_air_enthalpy_ip_f32` | `moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip_f32(t_dry_bulb, hum_ratio)` | `t_dry_bulb`, `hum_ratio` | `moist_air_enthalpy` (Btu/lb) |
| `rm_psychro_moist_air_volume_si` | `moist_air_volume = ricemath.psychro.moist_air_volume_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_volume` (m3/kg) |
| `rm_psychro_moist_air_volume_si_f32` | `moist_air_volume = ricemath.psychro.moist_air_volume_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_volume` (m3/kg) |
| `rm_psychro_moist_air_volume_ip` | `moist_air_volume = ricemath.psychro.moist_air_volume_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_volume` (ft3/lb) |
| `rm_psychro_moist_air_volume_ip_f32` | `moist_air_volume = ricemath.psychro.moist_air_volume_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `moist_air_volume` (ft3/lb) |
| `rm_psychro_rel_hum_from_hum_ratio_si` | `rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_hum_ratio_si_f32` | `rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_hum_ratio_ip` | `rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_hum_ratio_ip_f32` | `rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_dew_point_si` | `rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si(t_dry_bulb, t_dew_point)` | `t_dry_bulb`, `t_dew_point` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_dew_point_si_f32` | `rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point)` | `t_dry_bulb`, `t_dew_point` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_dew_point_ip` | `rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_ip(t_dry_bulb, t_dew_point)` | `t_dry_bulb`, `t_dew_point` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_dew_point_ip_f32` | `rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point)` | `t_dry_bulb`, `t_dew_point` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_wet_bulb_si` | `rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_wet_bulb_si_f32` | `rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_wet_bulb_ip` | `rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32` | `rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_vap_pres_si` | `rel_hum = ricemath.psychro.rel_hum_from_vap_pres_si(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_vap_pres_si_f32` | `rel_hum = ricemath.psychro.rel_hum_from_vap_pres_si_f32(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_vap_pres_ip` | `rel_hum = ricemath.psychro.rel_hum_from_vap_pres_ip(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `rel_hum` (1) |
| `rm_psychro_rel_hum_from_vap_pres_ip_f32` | `rel_hum = ricemath.psychro.rel_hum_from_vap_pres_ip_f32(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `rel_hum` (1) |
| `rm_psychro_sat_air_enthalpy_si` | `sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_si(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_air_enthalpy` (J/kg) |
| `rm_psychro_sat_air_enthalpy_si_f32` | `sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_si_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_air_enthalpy` (J/kg) |
| `rm_psychro_sat_air_enthalpy_ip` | `sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_air_enthalpy` (Btu/lb) |
| `rm_psychro_sat_air_enthalpy_ip_f32` | `sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_air_enthalpy` (Btu/lb) |
| `rm_psychro_sat_hum_ratio_si` | `sat_hum_ratio = ricemath.psychro.sat_hum_ratio_si(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_hum_ratio` (kg/kg) |
| `rm_psychro_sat_hum_ratio_si_f32` | `sat_hum_ratio = ricemath.psychro.sat_hum_ratio_si_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_hum_ratio` (kg/kg) |
| `rm_psychro_sat_hum_ratio_ip` | `sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_hum_ratio` (lb/lb) |
| `rm_psychro_sat_hum_ratio_ip_f32` | `sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip_f32(t_dry_bulb, pressure)` | `t_dry_bulb`, `pressure` | `sat_hum_ratio` (lb/lb) |
| `rm_psychro_sat_vap_pres_si` | `sat_vap_pres = ricemath.psychro.sat_vap_pres_si(t_dry_bulb)` | `t_dry_bulb` | `sat_vap_pres` (Pa) |
| `rm_psychro_sat_vap_pres_si_f32` | `sat_vap_pres = ricemath.psychro.sat_vap_pres_si_f32(t_dry_bulb)` | `t_dry_bulb` | `sat_vap_pres` (Pa) |
| `rm_psychro_sat_vap_pres_ip` | `sat_vap_pres = ricemath.psychro.sat_vap_pres_ip(t_dry_bulb)` | `t_dry_bulb` | `sat_vap_pres` (psi) |
| `rm_psychro_sat_vap_pres_ip_f32` | `sat_vap_pres = ricemath.psychro.sat_vap_pres_ip_f32(t_dry_bulb)` | `t_dry_bulb` | `sat_vap_pres` (psi) |
| `rm_psychro_sea_level_pressure_si` | `sea_level_pressure = ricemath.psychro.sea_level_pressure_si(station_pressure, altitude, t_dry_bulb)` | `station_pressure`, `altitude`, `t_dry_bulb` | `sea_level_pressure` (Pa) |
| `rm_psychro_sea_level_pressure_si_f32` | `sea_level_pressure = ricemath.psychro.sea_level_pressure_si_f32(station_pressure, altitude, t_dry_bulb)` | `station_pressure`, `altitude`, `t_dry_bulb` | `sea_level_pressure` (Pa) |
| `rm_psychro_sea_level_pressure_ip` | `sea_level_pressure = ricemath.psychro.sea_level_pressure_ip(station_pressure, altitude, t_dry_bulb)` | `station_pressure`, `altitude`, `t_dry_bulb` | `sea_level_pressure` (psi) |
| `rm_psychro_sea_level_pressure_ip_f32` | `sea_level_pressure = ricemath.psychro.sea_level_pressure_ip_f32(station_pressure, altitude, t_dry_bulb)` | `station_pressure`, `altitude`, `t_dry_bulb` | `sea_level_pressure` (psi) |
| `rm_psychro_specific_hum_from_hum_ratio_si` | `specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si(hum_ratio)` | `hum_ratio` | `specific_hum` (kg/kg) |
| `rm_psychro_specific_hum_from_hum_ratio_si_f32` | `specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si_f32(hum_ratio)` | `hum_ratio` | `specific_hum` (kg/kg) |
| `rm_psychro_specific_hum_from_hum_ratio_ip` | `specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_ip(hum_ratio)` | `hum_ratio` | `specific_hum` (lb/lb) |
| `rm_psychro_specific_hum_from_hum_ratio_ip_f32` | `specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_ip_f32(hum_ratio)` | `hum_ratio` | `specific_hum` (lb/lb) |
| `rm_psychro_standard_atm_pressure_si` | `standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si(altitude)` | `altitude` | `standard_atm_pressure` (Pa) |
| `rm_psychro_standard_atm_pressure_si_f32` | `standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si_f32(altitude)` | `altitude` | `standard_atm_pressure` (Pa) |
| `rm_psychro_standard_atm_pressure_ip` | `standard_atm_pressure = ricemath.psychro.standard_atm_pressure_ip(altitude)` | `altitude` | `standard_atm_pressure` (psi) |
| `rm_psychro_standard_atm_pressure_ip_f32` | `standard_atm_pressure = ricemath.psychro.standard_atm_pressure_ip_f32(altitude)` | `altitude` | `standard_atm_pressure` (psi) |
| `rm_psychro_standard_atm_temperature_si` | `standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si(altitude)` | `altitude` | `standard_atm_temperature` (degC) |
| `rm_psychro_standard_atm_temperature_si_f32` | `standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si_f32(altitude)` | `altitude` | `standard_atm_temperature` (degC) |
| `rm_psychro_standard_atm_temperature_ip` | `standard_atm_temperature = ricemath.psychro.standard_atm_temperature_ip(altitude)` | `altitude` | `standard_atm_temperature` (degF) |
| `rm_psychro_standard_atm_temperature_ip_f32` | `standard_atm_temperature = ricemath.psychro.standard_atm_temperature_ip_f32(altitude)` | `altitude` | `standard_atm_temperature` (degF) |
| `rm_psychro_station_pressure_si` | `station_pressure = ricemath.psychro.station_pressure_si(sea_level_pressure, altitude, t_dry_bulb)` | `sea_level_pressure`, `altitude`, `t_dry_bulb` | `station_pressure` (Pa) |
| `rm_psychro_station_pressure_si_f32` | `station_pressure = ricemath.psychro.station_pressure_si_f32(sea_level_pressure, altitude, t_dry_bulb)` | `sea_level_pressure`, `altitude`, `t_dry_bulb` | `station_pressure` (Pa) |
| `rm_psychro_station_pressure_ip` | `station_pressure = ricemath.psychro.station_pressure_ip(sea_level_pressure, altitude, t_dry_bulb)` | `sea_level_pressure`, `altitude`, `t_dry_bulb` | `station_pressure` (psi) |
| `rm_psychro_station_pressure_ip_f32` | `station_pressure = ricemath.psychro.station_pressure_ip_f32(sea_level_pressure, altitude, t_dry_bulb)` | `sea_level_pressure`, `altitude`, `t_dry_bulb` | `station_pressure` (psi) |
| `rm_psychro_t_celsius_from_t_kelvin_si` | `t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si(t_kelvin)` | `t_kelvin` | `t_celsius` (degC) |
| `rm_psychro_t_celsius_from_t_kelvin_si_f32` | `t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si_f32(t_kelvin)` | `t_kelvin` | `t_celsius` (degC) |
| `rm_psychro_t_dew_point_from_hum_ratio_si` | `t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_hum_ratio_si_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_hum_ratio_ip` | `t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_hum_ratio_ip_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_rel_hum_si` | `t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_rel_hum_si_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si_f32(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_rel_hum_ip` | `t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_ip(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_rel_hum_ip_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_ip_f32(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_t_wet_bulb_si` | `t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_t_wet_bulb_ip` | `t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure)` | `t_dry_bulb`, `t_wet_bulb`, `pressure` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_vap_pres_si` | `t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_vap_pres_si_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si_f32(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `t_dew_point` (degC) |
| `rm_psychro_t_dew_point_from_vap_pres_ip` | `t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_ip(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `t_dew_point` (degF) |
| `rm_psychro_t_dew_point_from_vap_pres_ip_f32` | `t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_ip_f32(t_dry_bulb, vap_pres)` | `t_dry_bulb`, `vap_pres` | `t_dew_point` (degF) |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si(enthalpy, hum_ratio)` | `enthalpy`, `hum_ratio` | `t_dry_bulb` (degC) |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32(enthalpy, hum_ratio)` | `enthalpy`, `hum_ratio` | `t_dry_bulb` (degC) |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip(enthalpy, hum_ratio)` | `enthalpy`, `hum_ratio` | `t_dry_bulb` (degF) |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(enthalpy, hum_ratio)` | `enthalpy`, `hum_ratio` | `t_dry_bulb` (degF) |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(volume, hum_ratio, pressure)` | `volume`, `hum_ratio`, `pressure` | `t_dry_bulb` (degC) |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(volume, hum_ratio, pressure)` | `volume`, `hum_ratio`, `pressure` | `t_dry_bulb` (degC) |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(volume, hum_ratio, pressure)` | `volume`, `hum_ratio`, `pressure` | `t_dry_bulb` (degF) |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32` | `t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32(volume, hum_ratio, pressure)` | `volume`, `hum_ratio`, `pressure` | `t_dry_bulb` (degF) |
| `rm_psychro_t_fahrenheit_from_t_rankine_ip` | `t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(t_rankine)` | `t_rankine` | `t_fahrenheit` (degF) |
| `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32` | `t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_f32(t_rankine)` | `t_rankine` | `t_fahrenheit` (degF) |
| `rm_psychro_t_kelvin_from_t_celsius_si` | `t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si(t_celsius)` | `t_celsius` | `t_kelvin` (K) |
| `rm_psychro_t_kelvin_from_t_celsius_si_f32` | `t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si_f32(t_celsius)` | `t_celsius` | `t_kelvin` (K) |
| `rm_psychro_t_rankine_from_t_fahrenheit_ip` | `t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip(t_fahrenheit)` | `t_fahrenheit` | `t_rankine` (degR) |
| `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32` | `t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32(t_fahrenheit)` | `t_fahrenheit` | `t_rankine` (degR) |
| `rm_psychro_t_wet_bulb_from_hum_ratio_si` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_hum_ratio_ip` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_t_wet_bulb_from_rel_hum_si` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_si(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_rel_hum_si_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_rel_hum_ip` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure)` | `t_dry_bulb`, `rel_hum`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_t_wet_bulb_from_t_dew_point_si` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `t_wet_bulb` (degC) |
| `rm_psychro_t_wet_bulb_from_t_dew_point_ip` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32` | `t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure)` | `t_dry_bulb`, `t_dew_point`, `pressure` | `t_wet_bulb` (degF) |
| `rm_psychro_vap_pres_from_hum_ratio_si` | `vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_si(hum_ratio, pressure)` | `hum_ratio`, `pressure` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_hum_ratio_si_f32` | `vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_si_f32(hum_ratio, pressure)` | `hum_ratio`, `pressure` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_hum_ratio_ip` | `vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_ip(hum_ratio, pressure)` | `hum_ratio`, `pressure` | `vap_pres` (psi) |
| `rm_psychro_vap_pres_from_hum_ratio_ip_f32` | `vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_ip_f32(hum_ratio, pressure)` | `hum_ratio`, `pressure` | `vap_pres` (psi) |
| `rm_psychro_vap_pres_from_rel_hum_si` | `vap_pres = ricemath.psychro.vap_pres_from_rel_hum_si(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_rel_hum_si_f32` | `vap_pres = ricemath.psychro.vap_pres_from_rel_hum_si_f32(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_rel_hum_ip` | `vap_pres = ricemath.psychro.vap_pres_from_rel_hum_ip(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `vap_pres` (psi) |
| `rm_psychro_vap_pres_from_rel_hum_ip_f32` | `vap_pres = ricemath.psychro.vap_pres_from_rel_hum_ip_f32(t_dry_bulb, rel_hum)` | `t_dry_bulb`, `rel_hum` | `vap_pres` (psi) |
| `rm_psychro_vap_pres_from_t_dew_point_si` | `vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_si(t_dew_point)` | `t_dew_point` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_t_dew_point_si_f32` | `vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_si_f32(t_dew_point)` | `t_dew_point` | `vap_pres` (Pa) |
| `rm_psychro_vap_pres_from_t_dew_point_ip` | `vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip(t_dew_point)` | `t_dew_point` | `vap_pres` (psi) |
| `rm_psychro_vap_pres_from_t_dew_point_ip_f32` | `vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32(t_dew_point)` | `t_dew_point` | `vap_pres` (psi) |
| `rm_psychro_vapor_pressure_deficit_si` | `vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `vapor_pressure_deficit` (Pa) |
| `rm_psychro_vapor_pressure_deficit_si_f32` | `vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `vapor_pressure_deficit` (Pa) |
| `rm_psychro_vapor_pressure_deficit_ip` | `vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_ip(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `vapor_pressure_deficit` (psi) |
| `rm_psychro_vapor_pressure_deficit_ip_f32` | `vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_ip_f32(t_dry_bulb, hum_ratio, pressure)` | `t_dry_bulb`, `hum_ratio`, `pressure` | `vapor_pressure_deficit` (psi) |

The function `ricemath.psychro.version()` gives the version text of the C library.

The sections below describe each function. The units and limits are those of the SI form. The examples use the SI form.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:**

```matlab
t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si(t_celsius);
t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si_f32(t_celsius);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_celsius` | double | degC (IP form: see the index) | temperature in degrees Celsius | no limit in the code; the tests cover -100 to 200. (SI) |

**Result:** Temperature in kelvin, in K.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |

**Example:**

```matlab
t_kelvin = ricemath.psychro.t_kelvin_from_t_celsius_si(25);
printf('%.12g\n', t_kelvin);
```

```text
298.15
```

**Method:** It adds 273.15 to the input.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:**

```matlab
t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si(t_kelvin);
t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si_f32(t_kelvin);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_kelvin` | double | K (IP form: see the index) | temperature in kelvin | no limit in the code; the tests cover 173.15 to 473.15. (SI) |

**Result:** Temperature in degrees Celsius, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |

**Example:**

```matlab
t_celsius = ricemath.psychro.t_celsius_from_t_kelvin_si(298.15);
printf('%.12g\n', t_celsius);
```

```text
25
```

**Method:** It subtracts 273.15 from the input.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:**

```matlab
t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip(t_fahrenheit);
t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32(t_fahrenheit);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_fahrenheit` | double | degF (IP form: see the index) | temperature in degrees Fahrenheit | no limit in the code; the tests cover -148 to 392. (SI) |

**Result:** Temperature in degrees Rankine, in degR.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | The shift gives a result that is not finite. | Give a value in the allowed range. |

**Example:**

```matlab
t_rankine = ricemath.psychro.t_rankine_from_t_fahrenheit_ip(77);
printf('%.12g\n', t_rankine);
```

```text
536.67
```

**Method:** It adds 459.67 to the input.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:**

```matlab
t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(t_rankine);
t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_f32(t_rankine);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_rankine` | double | degR (IP form: see the index) | temperature in degrees Rankine | no limit in the code; the tests cover 311.67 to 851.67. (SI) |

**Result:** Temperature in degrees Fahrenheit, in degF.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | The shift gives a result that is not finite. | Give a value in the allowed range. |

**Example:**

```matlab
t_fahrenheit = ricemath.psychro.t_fahrenheit_from_t_rankine_ip(536.67);
printf('%.12g\n', t_fahrenheit);
```

```text
77
```

**Method:** It subtracts 459.67 from the input.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:**

```matlab
sat_vap_pres = ricemath.psychro.sat_vap_pres_si(t_dry_bulb);
sat_vap_pres = ricemath.psychro.sat_vap_pres_ip(t_dry_bulb);
sat_vap_pres = ricemath.psychro.sat_vap_pres_si_f32(t_dry_bulb);
sat_vap_pres = ricemath.psychro.sat_vap_pres_ip_f32(t_dry_bulb);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |

**Result:** Saturation vapour pressure, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` is outside -100 to 200. | Give a value in the allowed range. |

**Example:**

```matlab
sat_vap_pres = ricemath.psychro.sat_vap_pres_si(25);
printf('%.12g\n', sat_vap_pres);
```

```text
3169.21647014
```

**Method:** It evaluates the published saturation-pressure formulas, one for ice and one for liquid water.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_rel_hum_si(t_dry_bulb, rel_hum);
vap_pres = ricemath.psychro.vap_pres_from_rel_hum_ip(t_dry_bulb, rel_hum);
vap_pres = ricemath.psychro.vap_pres_from_rel_hum_si_f32(t_dry_bulb, rel_hum);
vap_pres = ricemath.psychro.vap_pres_from_rel_hum_ip_f32(t_dry_bulb, rel_hum);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `rel_hum` | double | 1 (IP form: see the index) | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. (SI) |

**Result:** Vapour pressure, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` or `rel_hum` is outside its range. | A common cause is 50 for 50 %. Pass 0.5. |

**Example:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_rel_hum_si(25, 0.5);
printf('%.12g\n', vap_pres);
```

```text
1584.60823507
```

**Method:** It multiplies the saturation pressure by the relative humidity.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_vap_pres_si(t_dry_bulb, vap_pres);
rel_hum = ricemath.psychro.rel_hum_from_vap_pres_ip(t_dry_bulb, vap_pres);
rel_hum = ricemath.psychro.rel_hum_from_vap_pres_si_f32(t_dry_bulb, vap_pres);
rel_hum = ricemath.psychro.rel_hum_from_vap_pres_ip_f32(t_dry_bulb, vap_pres);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `vap_pres` | double | Pa (IP form: see the index) | partial pressure of the water vapour in the air | 0 or more. (SI) |

**Result:** Relative humidity, as a fraction, in 1.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `vap_pres` is negative, `t_dry_bulb` is outside -100 to 200, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_vap_pres_si(25, 1500);
printf('%.12g\n', rel_hum);
```

```text
0.473303106345
```

**Method:** It divides the vapour pressure by the saturation pressure.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_si(t_dew_point);
vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip(t_dew_point);
vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_si_f32(t_dew_point);
vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32(t_dew_point);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | double | degC (IP form: see the index) | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. (SI) |

**Result:** Vapour pressure, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dew_point` is outside -100 to 200. | Give a value in the allowed range. |

**Example:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_t_dew_point_si(10);
printf('%.12g\n', vap_pres);
```

```text
1227.99527544
```

**Method:** It takes the saturation pressure at the dew point.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_si(hum_ratio, pressure);
vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_ip(hum_ratio, pressure);
vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_si_f32(hum_ratio, pressure);
vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_ip_f32(hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Vapour pressure, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative or `pressure` is 0 or below. | Give a value in the allowed range. |

**Example:**

```matlab
vap_pres = ricemath.psychro.vap_pres_from_hum_ratio_si(0.01, 101325);
printf('%.12g\n', vap_pres);
```

```text
1603.38320582
```

**Method:** It splits the total pressure in proportion to the amounts of water and dry air.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:**

```matlab
vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si(t_dry_bulb, hum_ratio, pressure);
vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_ip(t_dry_bulb, hum_ratio, pressure);
vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si_f32(t_dry_bulb, hum_ratio, pressure);
vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Vapour pressure deficit, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` is outside its range, `hum_ratio` is negative, or `pressure` is 0 or below. | Give a value in the allowed range. |

**Example:**

```matlab
vapor_pressure_deficit = ricemath.psychro.vapor_pressure_deficit_si(25, 0.01, 101325);
printf('%.12g\n', vapor_pressure_deficit);
```

```text
1565.83326433
```

**Method:** It subtracts the actual vapour pressure from the saturation pressure.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_si(vap_pres, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_ip(vap_pres, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_si_f32(vap_pres, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_ip_f32(vap_pres, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `vap_pres` | double | Pa (IP form: see the index) | partial pressure of the water vapour in the air | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `vap_pres` is negative, `pressure` is 0 or below, or the result overflows. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `vap_pres` is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_vap_pres_si(1500, 101325);
printf('%.12g\n', hum_ratio);
```

```text
0.00934552967693
```

**Method:** It uses the ratio of the molar masses of water and dry air.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_si(t_dry_bulb, rel_hum, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `rel_hum` | double | 1 (IP form: see the index) | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | An input is outside its allowed range. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The vapour pressure is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_rel_hum_si(25, 0.5, 101325);
printf('%.12g\n', hum_ratio);
```

```text
0.00988104369075
```

**Method:** It finds the vapour pressure from the relative humidity, then converts it to a humidity ratio.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure);
rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure);
rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure);
rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Relative humidity, as a fraction, in 1.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_hum_ratio_si(25, 0.01, 101325);
printf('%.12g\n', rel_hum);
```

```text
0.505924167983
```

**Method:** It converts the humidity ratio to a vapour pressure, then divides by the saturation pressure.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_si(t_dew_point, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_ip(t_dew_point, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_si_f32(t_dew_point, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32(t_dew_point, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dew_point` | double | degC (IP form: see the index) | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dew_point` is outside -100 to 200 or `pressure` is 0 or below. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The saturation pressure at the dew point is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_t_dew_point_si(10, 101325);
printf('%.12g\n', hum_ratio);
```

```text
0.00763005370326
```

**Method:** It takes the saturation pressure at the dew point, then converts it to a humidity ratio.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure);
hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `t_wet_bulb` | double | degC (IP form: see the index) | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_wet_bulb` is outside -100 to 200, `pressure` is 0 or below, or an extreme `t_dry_bulb` makes the equation undefined. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_t_wet_bulb_si(25, 18, 101325);
printf('%.12g\n', hum_ratio);
```

```text
0.0100177300122
```

**Method:** It applies the published wet-bulb equation to the saturated humidity ratio at the wet bulb.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:**

```matlab
specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si(hum_ratio);
specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_ip(hum_ratio);
specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si_f32(hum_ratio);
specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_ip_f32(hum_ratio);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |

**Result:** Specific humidity, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative. | Give a value in the allowed range. |

**Example:**

```matlab
specific_hum = ricemath.psychro.specific_hum_from_hum_ratio_si(0.01);
printf('%.12g\n', specific_hum);
```

```text
0.00990099009901
```

**Method:** It divides the humidity ratio by one plus the humidity ratio.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si(specific_hum);
hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_ip(specific_hum);
hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si_f32(specific_hum);
hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_ip_f32(specific_hum);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `specific_hum` | double | kg/kg (IP form: see the index) | specific humidity (kg of water per kg of moist air) | 0 or more and below 1. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `specific_hum` is below 0, or is 1 or above. | Give a value in the allowed range. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_specific_hum_si(0.0099);
printf('%.12g\n', hum_ratio);
```

```text
0.00999899000101
```

**Method:** It divides the specific humidity by one minus the specific humidity.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:**

```matlab
sat_hum_ratio = ricemath.psychro.sat_hum_ratio_si(t_dry_bulb, pressure);
sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip(t_dry_bulb, pressure);
sat_hum_ratio = ricemath.psychro.sat_hum_ratio_si_f32(t_dry_bulb, pressure);
sat_hum_ratio = ricemath.psychro.sat_hum_ratio_ip_f32(t_dry_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Humidity ratio of saturated air, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | An input is outside its allowed range. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The saturation pressure is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
sat_hum_ratio = ricemath.psychro.sat_hum_ratio_si(25, 101325);
printf('%.12g\n', sat_hum_ratio);
```

```text
0.0200811227483
```

**Method:** It converts the saturation vapour pressure to a humidity ratio.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:**

```matlab
degree_of_saturation = ricemath.psychro.degree_of_saturation_si(t_dry_bulb, hum_ratio, pressure);
degree_of_saturation = ricemath.psychro.degree_of_saturation_ip(t_dry_bulb, hum_ratio, pressure);
degree_of_saturation = ricemath.psychro.degree_of_saturation_si_f32(t_dry_bulb, hum_ratio, pressure);
degree_of_saturation = ricemath.psychro.degree_of_saturation_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Degree of saturation, in 1.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` is outside -100 to 200, `hum_ratio` is negative, `pressure` is 0 or below, or the result overflows. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The saturation pressure at `t_dry_bulb` is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
degree_of_saturation = ricemath.psychro.degree_of_saturation_si(25, 0.01, 101325);
printf('%.12g\n', degree_of_saturation);
```

```text
0.497980124185
```

**Method:** It divides the humidity ratio by the saturated humidity ratio.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si(t_dry_bulb, rel_hum);
t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_ip(t_dry_bulb, rel_hum);
t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si_f32(t_dry_bulb, rel_hum);
t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_ip_f32(t_dry_bulb, rel_hum);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `rel_hum` | double | 1 (IP form: see the index) | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. (SI) |

**Result:** Dew-point temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` or `rel_hum` is outside its range, or `rel_hum` gives a vapour pressure below saturation at -100 degC. | Give a value in the allowed range. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_rel_hum_si(25, 0.5);
printf('%.12g\n', t_dew_point);
```

```text
13.8639732695
```

**Method:** It finds the vapour pressure, then searches by bisection for the temperature where that pressure is the saturation pressure.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si(t_dry_bulb, vap_pres);
t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_ip(t_dry_bulb, vap_pres);
t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si_f32(t_dry_bulb, vap_pres);
t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_ip_f32(t_dry_bulb, vap_pres);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `vap_pres` | double | Pa (IP form: see the index) | partial pressure of the water vapour in the air | 0.0014051 to 1555074. (SI) |

**Result:** Dew-point temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `vap_pres` or `t_dry_bulb` is outside its range. | Give a value in the allowed range. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_vap_pres_si(25, 1500);
printf('%.12g\n', t_dew_point);
```

```text
13.022325592
```

**Method:** It searches by bisection for the temperature where the saturation pressure equals the vapour pressure.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Dew-point temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is outside -100 to 200, or the vapour pressure has no dew point in -100 to 200. | Give a value in the allowed range. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_hum_ratio_si(25, 0.01, 101325);
printf('%.12g\n', t_dew_point);
```

```text
14.0453687289
```

**Method:** It converts the humidity ratio to a vapour pressure, then searches by bisection for the dew point.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure);
t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_wet_bulb` | double | degC (IP form: see the index) | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Dew-point temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_wet_bulb` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_dew_point = ricemath.psychro.t_dew_point_from_t_wet_bulb_si(25, 18, 101325);
printf('%.12g\n', t_dew_point);
```

```text
14.0722392481
```

**Method:** It finds the humidity ratio from the wet bulb, then the dew point from that ratio.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_si(t_dry_bulb, rel_hum, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `rel_hum` | double | 1 (IP form: see the index) | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Wet-bulb temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` or `rel_hum` is outside its range, `pressure` is 0 or below, or the solver needs a temperature outside -100 to 200 degC. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The vapour pressure is not below `pressure`. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_rel_hum_si(25, 0.5, 101325);
printf('%.12g\n', t_wet_bulb);
```

```text
17.8893422516
```

**Method:** It finds the humidity ratio, then searches by bisection for the wet bulb that gives that ratio.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si(t_dry_bulb, hum_ratio, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip(t_dry_bulb, hum_ratio, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si_f32(t_dry_bulb, hum_ratio, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Wet-bulb temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, a temperature that the solver needs is outside -100 to 200 degC, or the vapour pressure has no dew point in that range. | Give a value in the allowed range. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_hum_ratio_si(25, 0.01, 101325);
printf('%.12g\n', t_wet_bulb);
```

```text
17.9856743022
```

**Method:** It searches by bisection for the wet bulb whose humidity ratio equals the input.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si(t_dry_bulb, t_dew_point, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point, pressure);
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_dew_point` | double | degC (IP form: see the index) | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Wet-bulb temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature that the calculation needs is outside -100 to 200 degC, or `pressure` is 0 or below. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_dew_point` is above `t_dry_bulb`, or `pressure` is not above the saturation pressure that the calculation needs. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
t_wet_bulb = ricemath.psychro.t_wet_bulb_from_t_dew_point_si(25, 10, 101325);
printf('%.12g\n', t_wet_bulb);
```

```text
15.9921330441
```

**Method:** It finds the humidity ratio from the dew point, then the wet bulb from that ratio.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si(t_dry_bulb, t_dew_point);
rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_ip(t_dry_bulb, t_dew_point);
rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point);
rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_dew_point` | double | degC (IP form: see the index) | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. (SI) |

**Result:** Relative humidity, as a fraction, in 1.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature is outside -100 to 200. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_dew_point` is above `t_dry_bulb`. | Make the inputs agree with each other. |

**Example:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_t_dew_point_si(25, 10);
printf('%.12g\n', rel_hum);
```

```text
0.387475985629
```

**Method:** It divides the saturation pressure at the dew point by the saturation pressure at the dry bulb.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure);
rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure);
rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure);
rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_wet_bulb` | double | degC (IP form: see the index) | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Relative humidity, as a fraction, in 1.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature is outside -100 to 200 or `pressure` is 0 or below. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_wet_bulb` is above `t_dry_bulb`, or the saturation pressure at the wet bulb is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
rel_hum = ricemath.psychro.rel_hum_from_t_wet_bulb_si(25, 18, 101325);
printf('%.12g\n', rel_hum);
```

```text
0.506806953046
```

**Method:** It finds the humidity ratio from the wet bulb, then the relative humidity from that ratio.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:**

```matlab
dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_si(t_dry_bulb);
dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_ip(t_dry_bulb);
dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_si_f32(t_dry_bulb);
dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_ip_f32(t_dry_bulb);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |

**Result:** Enthalpy of dry air, in J/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | The result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
dry_air_enthalpy = ricemath.psychro.dry_air_enthalpy_si(25);
printf('%.12g\n', dry_air_enthalpy);
```

```text
25150
```

**Method:** It multiplies the specific heat of dry air by the temperature.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:**

```matlab
dry_air_volume = ricemath.psychro.dry_air_volume_si(t_dry_bulb, pressure);
dry_air_volume = ricemath.psychro.dry_air_volume_ip(t_dry_bulb, pressure);
dry_air_volume = ricemath.psychro.dry_air_volume_si_f32(t_dry_bulb, pressure);
dry_air_volume = ricemath.psychro.dry_air_volume_ip_f32(t_dry_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Volume of dry air, in m3/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
dry_air_volume = ricemath.psychro.dry_air_volume_si(25, 101325);
printf('%.12g\n', dry_air_volume);
```

```text
0.84462444905
```

**Method:** It applies the ideal gas law to dry air.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:**

```matlab
dry_air_density = ricemath.psychro.dry_air_density_si(t_dry_bulb, pressure);
dry_air_density = ricemath.psychro.dry_air_density_ip(t_dry_bulb, pressure);
dry_air_density = ricemath.psychro.dry_air_density_si_f32(t_dry_bulb, pressure);
dry_air_density = ricemath.psychro.dry_air_density_ip_f32(t_dry_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Density of dry air, in kg/m3.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
dry_air_density = ricemath.psychro.dry_air_density_si(25, 101325);
printf('%.12g\n', dry_air_density);
```

```text
1.18395814983
```

**Method:** It applies the ideal gas law to dry air.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:**

```matlab
moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_si(t_dry_bulb, hum_ratio);
moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip(t_dry_bulb, hum_ratio);
moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_si_f32(t_dry_bulb, hum_ratio);
moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_ip_f32(t_dry_bulb, hum_ratio);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |

**Result:** Enthalpy of moist air per kg of dry air, in J/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
moist_air_enthalpy = ricemath.psychro.moist_air_enthalpy_si(25, 0.01);
printf('%.12g\n', moist_air_enthalpy);
```

```text
50625
```

**Method:** It adds the heat of the dry air and the heat of the water vapour.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:**

```matlab
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si(enthalpy, hum_ratio);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip(enthalpy, hum_ratio);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32(enthalpy, hum_ratio);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32(enthalpy, hum_ratio);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | double | J/kg (IP form: see the index) | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |

**Result:** Dry-bulb temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative or the result is not finite. | Give a value in the allowed range. |

**Example:**

```matlab
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si(50000, 0.01);
printf('%.12g\n', t_dry_bulb);
```

```text
24.3900058559
```

**Method:** It solves the enthalpy equation for the temperature.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si(enthalpy, t_dry_bulb);
hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip(enthalpy, t_dry_bulb);
hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32(enthalpy, t_dry_bulb);
hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32(enthalpy, t_dry_bulb);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `enthalpy` | double | J/kg (IP form: see the index) | enthalpy of the moist air (heat content) per kg of dry air | no limit in the code; the tests cover -60000 to 2400000. (SI) |
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |

**Result:** Humidity ratio, in kg/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `t_dry_bulb` is so low (below about -1344) that the latent term is not positive, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
hum_ratio = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si(50000, 25);
printf('%.12g\n', hum_ratio);
```

```text
0.00975466143278
```

**Method:** It solves the enthalpy equation for the humidity ratio.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:**

```matlab
moist_air_volume = ricemath.psychro.moist_air_volume_si(t_dry_bulb, hum_ratio, pressure);
moist_air_volume = ricemath.psychro.moist_air_volume_ip(t_dry_bulb, hum_ratio, pressure);
moist_air_volume = ricemath.psychro.moist_air_volume_si_f32(t_dry_bulb, hum_ratio, pressure);
moist_air_volume = ricemath.psychro.moist_air_volume_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Volume of moist air per kg of dry air, in m3/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below absolute zero, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
moist_air_volume = ricemath.psychro.moist_air_volume_si(25, 0.01, 101325);
printf('%.12g\n', moist_air_volume);
```

```text
0.858204810824
```

**Method:** It applies the ideal gas law to the mix of dry air and water vapour.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:**

```matlab
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(volume, hum_ratio, pressure);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip(volume, hum_ratio, pressure);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(volume, hum_ratio, pressure);
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32(volume, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `volume` | double | m3/kg (IP form: see the index) | volume of the moist air per kg of dry air | no limit in the code; the tests cover 0.5 to 1.5. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Dry-bulb temperature, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, or the result is not finite. | Give a value in the allowed range. |

**Example:**

```matlab
t_dry_bulb = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 101325);
printf('%.12g\n', t_dry_bulb);
```

```text
25.6236689029
```

**Method:** It solves the ideal gas law for the temperature.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:**

```matlab
moist_air_density = ricemath.psychro.moist_air_density_si(t_dry_bulb, hum_ratio, pressure);
moist_air_density = ricemath.psychro.moist_air_density_ip(t_dry_bulb, hum_ratio, pressure);
moist_air_density = ricemath.psychro.moist_air_density_si_f32(t_dry_bulb, hum_ratio, pressure);
moist_air_density = ricemath.psychro.moist_air_density_ip_f32(t_dry_bulb, hum_ratio, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |
| `hum_ratio` | double | kg/kg (IP form: see the index) | humidity ratio (kg of water per kg of dry air) | 0 or more. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Density of moist air, in kg/m3.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `hum_ratio` is negative, `pressure` is 0 or below, `t_dry_bulb` is at or below -273.15, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
moist_air_density = ricemath.psychro.moist_air_density_si(25, 0.01, 101325);
printf('%.12g\n', moist_air_density);
```

```text
1.1768752485
```

**Method:** It divides the mass of dry air plus water by the volume of the moist air.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:**

```matlab
sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_si(t_dry_bulb, pressure);
sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip(t_dry_bulb, pressure);
sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_si_f32(t_dry_bulb, pressure);
sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_ip_f32(t_dry_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** Enthalpy of saturated air per kg of dry air, in J/kg.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | An input is outside its allowed range. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The saturation pressure is not below `pressure`. | Make the inputs agree with each other. |

**Example:**

```matlab
sat_air_enthalpy = ricemath.psychro.sat_air_enthalpy_si(25, 101325);
printf('%.12g\n', sat_air_enthalpy);
```

```text
76306.6602014
```

**Method:** It finds the saturated humidity ratio, then the moist-air enthalpy at that ratio.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:**

```matlab
standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si(altitude);
standard_atm_pressure = ricemath.psychro.standard_atm_pressure_ip(altitude);
standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si_f32(altitude);
standard_atm_pressure = ricemath.psychro.standard_atm_pressure_ip_f32(altitude);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | double | m (IP form: see the index) | height above sea level | no limit in the code; the tests cover -500 to 10000. (SI) |

**Result:** Pressure of the standard atmosphere, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | `altitude` is so high that the base of the formula is negative, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
standard_atm_pressure = ricemath.psychro.standard_atm_pressure_si(1000);
printf('%.12g\n', standard_atm_pressure);
```

```text
89874.5194158
```

**Method:** It applies the published standard-atmosphere formula for pressure.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:**

```matlab
standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si(altitude);
standard_atm_temperature = ricemath.psychro.standard_atm_temperature_ip(altitude);
standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si_f32(altitude);
standard_atm_temperature = ricemath.psychro.standard_atm_temperature_ip_f32(altitude);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `altitude` | double | m (IP form: see the index) | height above sea level | no limit in the code; the tests cover -500 to 10000. (SI) |

**Result:** Temperature of the standard atmosphere, in degC.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |

**Example:**

```matlab
standard_atm_temperature = ricemath.psychro.standard_atm_temperature_si(1000);
printf('%.12g\n', standard_atm_temperature);
```

```text
8.5
```

**Method:** It applies the published standard-atmosphere formula for temperature.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:**

```matlab
station_pressure = ricemath.psychro.station_pressure_si(sea_level_pressure, altitude, t_dry_bulb);
station_pressure = ricemath.psychro.station_pressure_ip(sea_level_pressure, altitude, t_dry_bulb);
station_pressure = ricemath.psychro.station_pressure_si_f32(sea_level_pressure, altitude, t_dry_bulb);
station_pressure = ricemath.psychro.station_pressure_ip_f32(sea_level_pressure, altitude, t_dry_bulb);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sea_level_pressure` | double | Pa (IP form: see the index) | pressure reduced to sea level | no limit in the code; the tests cover 30000 to 110000. (SI) |
| `altitude` | double | m (IP form: see the index) | height above sea level | no limit in the code; the tests cover -500 to 10000. (SI) |
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |

**Result:** Pressure at the station, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
station_pressure = ricemath.psychro.station_pressure_si(101325, 1000, 25);
printf('%.12g\n', station_pressure);
```

```text
90466.673261
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:**

```matlab
sea_level_pressure = ricemath.psychro.sea_level_pressure_si(station_pressure, altitude, t_dry_bulb);
sea_level_pressure = ricemath.psychro.sea_level_pressure_ip(station_pressure, altitude, t_dry_bulb);
sea_level_pressure = ricemath.psychro.sea_level_pressure_si_f32(station_pressure, altitude, t_dry_bulb);
sea_level_pressure = ricemath.psychro.sea_level_pressure_ip_f32(station_pressure, altitude, t_dry_bulb);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `station_pressure` | double | Pa (IP form: see the index) | pressure that a barometer shows at the station | no limit in the code; the tests cover 30000 to 110000. (SI) |
| `altitude` | double | m (IP form: see the index) | height above sea level | no limit in the code; the tests cover -500 to 10000. (SI) |
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | no limit in the code; the tests cover -100 to 200. (SI) |

**Result:** Pressure reduced to sea level, in Pa.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | The mean temperature of the air column, found from `t_dry_bulb` and `altitude`, is at or below absolute zero, or the result overflows. | Give a value in the allowed range. |

**Example:**

```matlab
sea_level_pressure = ricemath.psychro.sea_level_pressure_si(90000, 1000, 25);
printf('%.12g\n', sea_level_pressure);
```

```text
100802.313949
```

**Method:** It applies the hypsometric formula with the mean temperature of the air column.

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:**

```matlab
result = ricemath.psychro.calc_from_rel_hum_si(t_dry_bulb, rel_hum, pressure);
result = ricemath.psychro.calc_from_rel_hum_ip(t_dry_bulb, rel_hum, pressure);
result = ricemath.psychro.calc_from_rel_hum_si_f32(t_dry_bulb, rel_hum, pressure);
result = ricemath.psychro.calc_from_rel_hum_ip_f32(t_dry_bulb, rel_hum, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `rel_hum` | double | 1 (IP form: see the index) | relative humidity, as a fraction (0.5 means 50 %) | 0 to 1. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `rel_hum` holds your input.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | An input is outside its range, or the dew point of the state is below -100. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | The vapour pressure is not below `pressure`. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
result = ricemath.psychro.calc_from_rel_hum_si(25, 0.5, 101325);
printf('hum_ratio: %.12g\n', result.hum_ratio);
printf('t_wet_bulb: %.12g\n', result.t_wet_bulb);
printf('t_dew_point: %.12g\n', result.t_dew_point);
printf('vap_pres: %.12g\n', result.vap_pres);
printf('moist_air_enthalpy: %.12g\n', result.moist_air_enthalpy);
printf('moist_air_volume: %.12g\n', result.moist_air_volume);
printf('degree_of_saturation: %.12g\n', result.degree_of_saturation);
```

```text
hum_ratio: 0.00988104369075
t_wet_bulb: 17.8893422516
t_dew_point: 13.8639732695
vap_pres: 1584.60823507
moist_air_enthalpy: 50321.9588022
moist_air_volume: 0.858043263853
degree_of_saturation: 0.49205633642
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:**

```matlab
result = ricemath.psychro.calc_from_t_dew_point_si(t_dry_bulb, t_dew_point, pressure);
result = ricemath.psychro.calc_from_t_dew_point_ip(t_dry_bulb, t_dew_point, pressure);
result = ricemath.psychro.calc_from_t_dew_point_si_f32(t_dry_bulb, t_dew_point, pressure);
result = ricemath.psychro.calc_from_t_dew_point_ip_f32(t_dry_bulb, t_dew_point, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_dew_point` | double | degC (IP form: see the index) | dew-point temperature (the temperature at which the air starts to drop water) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** A `MoistAir` state with `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_dew_point` holds your input.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature is outside -100 to 200, or `pressure` is 0 or below. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_dew_point` is above `t_dry_bulb`, or the saturation pressure at the dew point is not below `pressure`. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
result = ricemath.psychro.calc_from_t_dew_point_si(25, 10, 101325);
printf('hum_ratio: %.12g\n', result.hum_ratio);
printf('t_wet_bulb: %.12g\n', result.t_wet_bulb);
printf('rel_hum: %.12g\n', result.rel_hum);
printf('vap_pres: %.12g\n', result.vap_pres);
printf('moist_air_enthalpy: %.12g\n', result.moist_air_enthalpy);
printf('moist_air_volume: %.12g\n', result.moist_air_volume);
printf('degree_of_saturation: %.12g\n', result.degree_of_saturation);
```

```text
hum_ratio: 0.00763005370326
t_wet_bulb: 15.9921330441
rel_hum: 0.387475985629
vap_pres: 1227.99527544
moist_air_enthalpy: 44587.5618091
moist_air_volume: 0.854986338015
degree_of_saturation: 0.379961509069
```

**Method:** It calls the single functions in order and collects the results in one state.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:**

```matlab
result = ricemath.psychro.calc_from_t_wet_bulb_si(t_dry_bulb, t_wet_bulb, pressure);
result = ricemath.psychro.calc_from_t_wet_bulb_ip(t_dry_bulb, t_wet_bulb, pressure);
result = ricemath.psychro.calc_from_t_wet_bulb_si_f32(t_dry_bulb, t_wet_bulb, pressure);
result = ricemath.psychro.calc_from_t_wet_bulb_ip_f32(t_dry_bulb, t_wet_bulb, pressure);
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_dry_bulb` | double | degC (IP form: see the index) | dry-bulb temperature (the air temperature that an ordinary thermometer shows) | -100 to 200. (SI) |
| `t_wet_bulb` | double | degC (IP form: see the index) | wet-bulb temperature (what a thermometer with a wet cloth on its tip shows) | -100 to 200, and not above the dry-bulb temperature. (SI) |
| `pressure` | double | Pa (IP form: see the index) | total air pressure | above 0; the tests cover 1000 to 1000000. (SI) |

**Result:** A `MoistAir` state with `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume` and `degree_of_saturation`. The field `t_wet_bulb` holds your input.

**Errors:**

| Exception | Cause | Fix |
|---|---|---|
| `ricemath:psychro:non_finite` | An input is NaN (not a number) or infinite. | Give finite numbers. |
| `ricemath:psychro:out_of_range` | A temperature is outside -100 to 200, `pressure` is 0 or below, or the dew point of the state is below -100. | Give a value in the allowed range. |
| `ricemath:psychro:inconsistent_inputs` | `t_wet_bulb` is above `t_dry_bulb`, or a saturation or vapour pressure is not below `pressure`. | Make the inputs agree with each other. |
| `ricemath:psychro:no_convergence` | The search for the answer does not reach its aim. | The search always ends, so this error is very rare. |

**Example:**

```matlab
result = ricemath.psychro.calc_from_t_wet_bulb_si(25, 18, 101325);
printf('hum_ratio: %.12g\n', result.hum_ratio);
printf('t_dew_point: %.12g\n', result.t_dew_point);
printf('rel_hum: %.12g\n', result.rel_hum);
printf('vap_pres: %.12g\n', result.vap_pres);
printf('moist_air_enthalpy: %.12g\n', result.moist_air_enthalpy);
printf('moist_air_volume: %.12g\n', result.moist_air_volume);
printf('degree_of_saturation: %.12g\n', result.degree_of_saturation);
```

```text
hum_ratio: 0.0100177300122
t_dew_point: 14.0722392481
rel_hum: 0.506806953046
vap_pres: 1606.18094278
moist_air_enthalpy: 50670.1672062
moist_air_volume: 0.858228888822
degree_of_saturation: 0.498863043555
```

**Method:** It calls the single functions in order and collects the results in one state.

## Errors

You can call each function in two forms.

With one output, a bad input stops the call with an error:

```matlab
result = ricemath.psychro.sat_vap_pres_si(-500);
```

With two outputs, the call does not stop. The result is `[]` and `err` is a struct:

```matlab
[result, err] = ricemath.psychro.sat_vap_pres_si(-500);
```

On success, `err` is `[]`. The struct has these fields:

| Field | Meaning |
|---|---|
| `status` | the status number of the C library |
| `kind_name` | the name of the error kind |
| `message` | the error text |
| `input` | the name of the bad input, if known |
| `input_index` | the position of the bad input, from 0 |
| `element` | the position of the bad element in the array, from 1 |

The identifiers are:

| Identifier | Cause | Fix |
|---|---|---|
| `ricemath:psychro:out_of_range` | An input is outside its limits. | Give a value in the limits. |
| `ricemath:psychro:inconsistent_inputs` | The inputs do not agree. | Make the inputs agree. |
| `ricemath:psychro:no_convergence` | The search found no answer. | Check the inputs. |
| `ricemath:psychro:non_finite` | An input is NaN or infinite. | Give finite numbers. |
| `ricemath:psychro:argument` | Wrong type, size or number of inputs. | Give real arrays of one size, or scalars. |
| `ricemath:psychro:usage` | The gateway got an unknown call. | Use the functions in `ricemath.psychro`. |

The `argument` and `usage` errors always stop the call, also with two outputs.

## Number types

The functions without `_f32` take and give `double`. The `_f32` functions take and give `single`. You can give scalars or real arrays. A scalar applies to each element of the arrays. All arrays must have the same size.

## Comfort and air process functions

These functions are in the C library. Each has the same two-output error form as the others; the units are in the help text of each function (`help ricemath.psychro.<name>`).

| C export | MATLAB call | Arguments |
|---|---|---|
| `rm_psychro_heat_index_f` | `result = ricemath.psychro.heat_index_f(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_heat_index_c` | `result = ricemath.psychro.heat_index_c(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_heat_index_f_or_air` | `result = ricemath.psychro.heat_index_f_or_air(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_heat_index_c_or_air` | `result = ricemath.psychro.heat_index_c_or_air(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_wind_chill_f` | `result = ricemath.psychro.wind_chill_f(t_f, v_mph)` | `t_f`, `v_mph` |
| `rm_psychro_wind_chill_c` | `result = ricemath.psychro.wind_chill_c(t_c, v_kmh)` | `t_c`, `v_kmh` |
| `rm_psychro_wind_chill_f_or_air` | `result = ricemath.psychro.wind_chill_f_or_air(t_f, v_mph)` | `t_f`, `v_mph` |
| `rm_psychro_wind_chill_c_or_air` | `result = ricemath.psychro.wind_chill_c_or_air(t_c, v_kmh)` | `t_c`, `v_kmh` |
| `rm_psychro_humidex` | `result = ricemath.psychro.humidex(t_c, dew_point_c)` | `t_c`, `dew_point_c` |
| `rm_psychro_humidex_from_rh` | `result = ricemath.psychro.humidex_from_rh(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_heat_index_in_fitted_range` | `result = ricemath.psychro.heat_index_in_fitted_range(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_humidex_band` | `result = ricemath.psychro.humidex_band(h)` | `h` |
| `rm_psychro_heat_index_f_f32` | `result = ricemath.psychro.heat_index_f_f32(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_heat_index_c_f32` | `result = ricemath.psychro.heat_index_c_f32(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_heat_index_f_or_air_f32` | `result = ricemath.psychro.heat_index_f_or_air_f32(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_heat_index_c_or_air_f32` | `result = ricemath.psychro.heat_index_c_or_air_f32(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_wind_chill_f_f32` | `result = ricemath.psychro.wind_chill_f_f32(t_f, v_mph)` | `t_f`, `v_mph` |
| `rm_psychro_wind_chill_c_f32` | `result = ricemath.psychro.wind_chill_c_f32(t_c, v_kmh)` | `t_c`, `v_kmh` |
| `rm_psychro_wind_chill_f_or_air_f32` | `result = ricemath.psychro.wind_chill_f_or_air_f32(t_f, v_mph)` | `t_f`, `v_mph` |
| `rm_psychro_wind_chill_c_or_air_f32` | `result = ricemath.psychro.wind_chill_c_or_air_f32(t_c, v_kmh)` | `t_c`, `v_kmh` |
| `rm_psychro_humidex_f32` | `result = ricemath.psychro.humidex_f32(t_c, dew_point_c)` | `t_c`, `dew_point_c` |
| `rm_psychro_humidex_from_rh_f32` | `result = ricemath.psychro.humidex_from_rh_f32(t_c, rel_hum)` | `t_c`, `rel_hum` |
| `rm_psychro_heat_index_in_fitted_range_f32` | `result = ricemath.psychro.heat_index_in_fitted_range_f32(t_f, rel_hum)` | `t_f`, `rel_hum` |
| `rm_psychro_humidex_band_f32` | `result = ricemath.psychro.humidex_band_f32(h)` | `h` |
| `rm_psychro_mix_streams_si` | `result = ricemath.psychro.mix_streams_si(m1, t1, w1, m2, t2, w2, pressure)` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` |
| `rm_psychro_mix_fraction_for_temperature_si` | `result = ricemath.psychro.mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target, pressure)` | `t1`, `w1`, `t2`, `w2`, `t_target`, `pressure` |
| `rm_psychro_mix_fraction_for_humidity_si` | `result = ricemath.psychro.mix_fraction_for_humidity_si(w1, w2, w_target)` | `w1`, `w2`, `w_target` |
| `rm_psychro_sensible_heat_si` | `result = ricemath.psychro.sensible_heat_si(m, t_in, t_out, w, pressure)` | `m`, `t_in`, `t_out`, `w`, `pressure` |
| `rm_psychro_coil_loads_si` | `result = ricemath.psychro.coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate)` | `m`, `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` |
| `rm_psychro_humidify_steam_si` | `result = ricemath.psychro.humidify_steam_si(m, t_in, w_in, steam_flow, steam_enthalpy, pressure)` | `m`, `t_in`, `w_in`, `steam_flow`, `steam_enthalpy`, `pressure` |
| `rm_psychro_humidify_adiabatic_si` | `result = ricemath.psychro.humidify_adiabatic_si(t_in, w_in, effectiveness, pressure)` | `t_in`, `w_in`, `effectiveness`, `pressure` |
| `rm_psychro_coil_bypass_si` | `result = ricemath.psychro.coil_bypass_si(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure)` | `t_in`, `w_in`, `t_apparatus_dew_point`, `bypass_factor`, `pressure` |
| `rm_psychro_bypass_factor_of_si` | `result = ricemath.psychro.bypass_factor_of_si(h_in, h_out, h_adp)` | `h_in`, `h_out`, `h_adp` |
| `rm_psychro_dry_air_mass_flow_si` | `result = ricemath.psychro.dry_air_mass_flow_si(volume_flow, t, w, pressure)` | `volume_flow`, `t`, `w`, `pressure` |
| `rm_psychro_mix_streams_ip` | `result = ricemath.psychro.mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure)` | `m1`, `t1`, `w1`, `m2`, `t2`, `w2`, `pressure` |
| `rm_psychro_mix_fraction_for_temperature_ip` | `result = ricemath.psychro.mix_fraction_for_temperature_ip(t1, w1, t2, w2, t_target, pressure)` | `t1`, `w1`, `t2`, `w2`, `t_target`, `pressure` |
| `rm_psychro_mix_fraction_for_humidity_ip` | `result = ricemath.psychro.mix_fraction_for_humidity_ip(w1, w2, w_target)` | `w1`, `w2`, `w_target` |
| `rm_psychro_sensible_heat_ip` | `result = ricemath.psychro.sensible_heat_ip(m, t_in, t_out, w, pressure)` | `m`, `t_in`, `t_out`, `w`, `pressure` |
| `rm_psychro_coil_loads_ip` | `result = ricemath.psychro.coil_loads_ip(m, t_in, w_in, t_out, w_out, t_condensate)` | `m`, `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` |
| `rm_psychro_humidify_steam_ip` | `result = ricemath.psychro.humidify_steam_ip(m, t_in, w_in, steam_flow, steam_enthalpy, pressure)` | `m`, `t_in`, `w_in`, `steam_flow`, `steam_enthalpy`, `pressure` |
| `rm_psychro_humidify_adiabatic_ip` | `result = ricemath.psychro.humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure)` | `t_in`, `w_in`, `effectiveness`, `pressure` |
| `rm_psychro_coil_bypass_ip` | `result = ricemath.psychro.coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure)` | `t_in`, `w_in`, `t_apparatus_dew_point`, `bypass_factor`, `pressure` |
| `rm_psychro_bypass_factor_of_ip` | `result = ricemath.psychro.bypass_factor_of_ip(h_in, h_out, h_adp)` | `h_in`, `h_out`, `h_adp` |
| `rm_psychro_dry_air_mass_flow_ip` | `result = ricemath.psychro.dry_air_mass_flow_ip(volume_flow, t, w, pressure)` | `volume_flow`, `t`, `w`, `pressure` |

### Forms with an uncertainty

Each function of the C header `ricemath_psychro_uncertain.h` has a form with the suffix `_u` (`_f32_u` for `single`). Each input is a value followed by its standard deviation, in the unit of the value, for example `ricemath.psychro.sat_vap_pres_si_u(t_dry_bulb, t_dry_bulb_std_dev)`. The inputs are independent. The result is a struct with the fields `value`, `std_dev` and `note`. A function with more than one output gives one such struct for each output, in a field with the name of the output. A `note` of 0 means no warning. Other values are `kind + 256 * (input position + 1)`: kind 1 is `near_limit` and kind 2 is `unavailable`. An invalid input gives the same error as the plain function. A standard deviation that is not valid gives `ricemath:psychro:bad_std_dev`. The `_propagate` form for correlated inputs is not in MATLAB or Octave: use the C library for it.

| C export | MATLAB call | Arguments | Result fields |
|---|---|---|---|
| `rm_psychro_calc_from_rel_hum_si_u` | `result = ricemath.psychro.calc_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_rel_hum_si_f32_u` | `result = ricemath.psychro.calc_from_rel_hum_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_rel_hum_ip_u` | `result = ricemath.psychro.calc_from_rel_hum_ip_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_rel_hum_ip_f32_u` | `result = ricemath.psychro.calc_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `t_dew_point`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_dew_point_si_u` | `result = ricemath.psychro.calc_from_t_dew_point_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_dew_point_si_f32_u` | `result = ricemath.psychro.calc_from_t_dew_point_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_dew_point_ip_u` | `result = ricemath.psychro.calc_from_t_dew_point_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_dew_point_ip_f32_u` | `result = ricemath.psychro.calc_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_wet_bulb`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_wet_bulb_si_u` | `result = ricemath.psychro.calc_from_t_wet_bulb_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_wet_bulb_si_f32_u` | `result = ricemath.psychro.calc_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_wet_bulb_ip_u` | `result = ricemath.psychro.calc_from_t_wet_bulb_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_calc_from_t_wet_bulb_ip_f32_u` | `result = ricemath.psychro.calc_from_t_wet_bulb_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `hum_ratio`, `t_dew_point`, `rel_hum`, `vap_pres`, `moist_air_enthalpy`, `moist_air_volume`, `degree_of_saturation` |
| `rm_psychro_degree_of_saturation_si_u` | `result = ricemath.psychro.degree_of_saturation_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_degree_of_saturation_si_f32_u` | `result = ricemath.psychro.degree_of_saturation_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_degree_of_saturation_ip_u` | `result = ricemath.psychro.degree_of_saturation_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_degree_of_saturation_ip_f32_u` | `result = ricemath.psychro.degree_of_saturation_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_density_si_u` | `result = ricemath.psychro.dry_air_density_si_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_density_si_f32_u` | `result = ricemath.psychro.dry_air_density_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_density_ip_u` | `result = ricemath.psychro.dry_air_density_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_density_ip_f32_u` | `result = ricemath.psychro.dry_air_density_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_enthalpy_si_u` | `result = ricemath.psychro.dry_air_enthalpy_si_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_enthalpy_si_f32_u` | `result = ricemath.psychro.dry_air_enthalpy_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_enthalpy_ip_u` | `result = ricemath.psychro.dry_air_enthalpy_ip_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_enthalpy_ip_f32_u` | `result = ricemath.psychro.dry_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_volume_si_u` | `result = ricemath.psychro.dry_air_volume_si_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_volume_si_f32_u` | `result = ricemath.psychro.dry_air_volume_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_volume_ip_u` | `result = ricemath.psychro.dry_air_volume_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_dry_air_volume_ip_f32_u` | `result = ricemath.psychro.dry_air_volume_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_u` | `result = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_u(enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32_u(enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u` | `result = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_u(enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_u(enthalpy, enthalpy_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_rel_hum_si_u` | `result = ricemath.psychro.hum_ratio_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_rel_hum_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_rel_hum_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_rel_hum_ip_u` | `result = ricemath.psychro.hum_ratio_from_rel_hum_ip_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_rel_hum_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_specific_hum_si_u` | `result = ricemath.psychro.hum_ratio_from_specific_hum_si_u(specific_hum, specific_hum_std_dev)` | `specific_hum`, `specific_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_specific_hum_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_specific_hum_si_f32_u(specific_hum, specific_hum_std_dev)` | `specific_hum`, `specific_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_specific_hum_ip_u` | `result = ricemath.psychro.hum_ratio_from_specific_hum_ip_u(specific_hum, specific_hum_std_dev)` | `specific_hum`, `specific_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_specific_hum_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_specific_hum_ip_f32_u(specific_hum, specific_hum_std_dev)` | `specific_hum`, `specific_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_dew_point_si_u` | `result = ricemath.psychro.hum_ratio_from_t_dew_point_si_u(t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_dew_point_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_t_dew_point_si_f32_u(t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_dew_point_ip_u` | `result = ricemath.psychro.hum_ratio_from_t_dew_point_ip_u(t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_dew_point_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_t_dew_point_ip_f32_u(t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_wet_bulb_si_u` | `result = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_wet_bulb_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_wet_bulb_ip_u` | `result = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_t_wet_bulb_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_vap_pres_si_u` | `result = ricemath.psychro.hum_ratio_from_vap_pres_si_u(vap_pres, vap_pres_std_dev, pressure, pressure_std_dev)` | `vap_pres`, `vap_pres_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_vap_pres_si_f32_u` | `result = ricemath.psychro.hum_ratio_from_vap_pres_si_f32_u(vap_pres, vap_pres_std_dev, pressure, pressure_std_dev)` | `vap_pres`, `vap_pres_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_vap_pres_ip_u` | `result = ricemath.psychro.hum_ratio_from_vap_pres_ip_u(vap_pres, vap_pres_std_dev, pressure, pressure_std_dev)` | `vap_pres`, `vap_pres_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_hum_ratio_from_vap_pres_ip_f32_u` | `result = ricemath.psychro.hum_ratio_from_vap_pres_ip_f32_u(vap_pres, vap_pres_std_dev, pressure, pressure_std_dev)` | `vap_pres`, `vap_pres_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_density_si_u` | `result = ricemath.psychro.moist_air_density_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_density_si_f32_u` | `result = ricemath.psychro.moist_air_density_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_density_ip_u` | `result = ricemath.psychro.moist_air_density_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_density_ip_f32_u` | `result = ricemath.psychro.moist_air_density_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_enthalpy_si_u` | `result = ricemath.psychro.moist_air_enthalpy_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_enthalpy_si_f32_u` | `result = ricemath.psychro.moist_air_enthalpy_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_enthalpy_ip_u` | `result = ricemath.psychro.moist_air_enthalpy_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_enthalpy_ip_f32_u` | `result = ricemath.psychro.moist_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_volume_si_u` | `result = ricemath.psychro.moist_air_volume_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_volume_si_f32_u` | `result = ricemath.psychro.moist_air_volume_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_volume_ip_u` | `result = ricemath.psychro.moist_air_volume_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_moist_air_volume_ip_f32_u` | `result = ricemath.psychro.moist_air_volume_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_hum_ratio_si_u` | `result = ricemath.psychro.rel_hum_from_hum_ratio_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_hum_ratio_si_f32_u` | `result = ricemath.psychro.rel_hum_from_hum_ratio_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_hum_ratio_ip_u` | `result = ricemath.psychro.rel_hum_from_hum_ratio_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_hum_ratio_ip_f32_u` | `result = ricemath.psychro.rel_hum_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_dew_point_si_u` | `result = ricemath.psychro.rel_hum_from_t_dew_point_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_dew_point_si_f32_u` | `result = ricemath.psychro.rel_hum_from_t_dew_point_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_dew_point_ip_u` | `result = ricemath.psychro.rel_hum_from_t_dew_point_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_dew_point_ip_f32_u` | `result = ricemath.psychro.rel_hum_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_wet_bulb_si_u` | `result = ricemath.psychro.rel_hum_from_t_wet_bulb_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_wet_bulb_si_f32_u` | `result = ricemath.psychro.rel_hum_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_wet_bulb_ip_u` | `result = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_u` | `result = ricemath.psychro.rel_hum_from_t_wet_bulb_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_vap_pres_si_u` | `result = ricemath.psychro.rel_hum_from_vap_pres_si_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_vap_pres_si_f32_u` | `result = ricemath.psychro.rel_hum_from_vap_pres_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_vap_pres_ip_u` | `result = ricemath.psychro.rel_hum_from_vap_pres_ip_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_rel_hum_from_vap_pres_ip_f32_u` | `result = ricemath.psychro.rel_hum_from_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_air_enthalpy_si_u` | `result = ricemath.psychro.sat_air_enthalpy_si_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_air_enthalpy_si_f32_u` | `result = ricemath.psychro.sat_air_enthalpy_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_air_enthalpy_ip_u` | `result = ricemath.psychro.sat_air_enthalpy_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_air_enthalpy_ip_f32_u` | `result = ricemath.psychro.sat_air_enthalpy_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_hum_ratio_si_u` | `result = ricemath.psychro.sat_hum_ratio_si_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_hum_ratio_si_f32_u` | `result = ricemath.psychro.sat_hum_ratio_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_hum_ratio_ip_u` | `result = ricemath.psychro.sat_hum_ratio_ip_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_hum_ratio_ip_f32_u` | `result = ricemath.psychro.sat_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_vap_pres_si_u` | `result = ricemath.psychro.sat_vap_pres_si_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_vap_pres_si_f32_u` | `result = ricemath.psychro.sat_vap_pres_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_vap_pres_ip_u` | `result = ricemath.psychro.sat_vap_pres_ip_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sat_vap_pres_ip_f32_u` | `result = ricemath.psychro.sat_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sea_level_pressure_si_u` | `result = ricemath.psychro.sea_level_pressure_si_u(station_pressure, station_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `station_pressure`, `station_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sea_level_pressure_si_f32_u` | `result = ricemath.psychro.sea_level_pressure_si_f32_u(station_pressure, station_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `station_pressure`, `station_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sea_level_pressure_ip_u` | `result = ricemath.psychro.sea_level_pressure_ip_u(station_pressure, station_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `station_pressure`, `station_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_sea_level_pressure_ip_f32_u` | `result = ricemath.psychro.sea_level_pressure_ip_f32_u(station_pressure, station_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `station_pressure`, `station_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_specific_hum_from_hum_ratio_si_u` | `result = ricemath.psychro.specific_hum_from_hum_ratio_si_u(hum_ratio, hum_ratio_std_dev)` | `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_specific_hum_from_hum_ratio_si_f32_u` | `result = ricemath.psychro.specific_hum_from_hum_ratio_si_f32_u(hum_ratio, hum_ratio_std_dev)` | `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_specific_hum_from_hum_ratio_ip_u` | `result = ricemath.psychro.specific_hum_from_hum_ratio_ip_u(hum_ratio, hum_ratio_std_dev)` | `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_specific_hum_from_hum_ratio_ip_f32_u` | `result = ricemath.psychro.specific_hum_from_hum_ratio_ip_f32_u(hum_ratio, hum_ratio_std_dev)` | `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_pressure_si_u` | `result = ricemath.psychro.standard_atm_pressure_si_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_pressure_si_f32_u` | `result = ricemath.psychro.standard_atm_pressure_si_f32_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_pressure_ip_u` | `result = ricemath.psychro.standard_atm_pressure_ip_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_pressure_ip_f32_u` | `result = ricemath.psychro.standard_atm_pressure_ip_f32_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_temperature_si_u` | `result = ricemath.psychro.standard_atm_temperature_si_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_temperature_si_f32_u` | `result = ricemath.psychro.standard_atm_temperature_si_f32_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_temperature_ip_u` | `result = ricemath.psychro.standard_atm_temperature_ip_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_standard_atm_temperature_ip_f32_u` | `result = ricemath.psychro.standard_atm_temperature_ip_f32_u(altitude, altitude_std_dev)` | `altitude`, `altitude_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_station_pressure_si_u` | `result = ricemath.psychro.station_pressure_si_u(sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `sea_level_pressure`, `sea_level_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_station_pressure_si_f32_u` | `result = ricemath.psychro.station_pressure_si_f32_u(sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `sea_level_pressure`, `sea_level_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_station_pressure_ip_u` | `result = ricemath.psychro.station_pressure_ip_u(sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `sea_level_pressure`, `sea_level_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_station_pressure_ip_f32_u` | `result = ricemath.psychro.station_pressure_ip_f32_u(sea_level_pressure, sea_level_pressure_std_dev, altitude, altitude_std_dev, t_dry_bulb, t_dry_bulb_std_dev)` | `sea_level_pressure`, `sea_level_pressure_std_dev`, `altitude`, `altitude_std_dev`, `t_dry_bulb`, `t_dry_bulb_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_celsius_from_t_kelvin_si_u` | `result = ricemath.psychro.t_celsius_from_t_kelvin_si_u(t_kelvin, t_kelvin_std_dev)` | `t_kelvin`, `t_kelvin_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_celsius_from_t_kelvin_si_f32_u` | `result = ricemath.psychro.t_celsius_from_t_kelvin_si_f32_u(t_kelvin, t_kelvin_std_dev)` | `t_kelvin`, `t_kelvin_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_hum_ratio_si_u` | `result = ricemath.psychro.t_dew_point_from_hum_ratio_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_hum_ratio_si_f32_u` | `result = ricemath.psychro.t_dew_point_from_hum_ratio_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_hum_ratio_ip_u` | `result = ricemath.psychro.t_dew_point_from_hum_ratio_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_hum_ratio_ip_f32_u` | `result = ricemath.psychro.t_dew_point_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_rel_hum_si_u` | `result = ricemath.psychro.t_dew_point_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_rel_hum_si_f32_u` | `result = ricemath.psychro.t_dew_point_from_rel_hum_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_rel_hum_ip_u` | `result = ricemath.psychro.t_dew_point_from_rel_hum_ip_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_rel_hum_ip_f32_u` | `result = ricemath.psychro.t_dew_point_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_t_wet_bulb_si_u` | `result = ricemath.psychro.t_dew_point_from_t_wet_bulb_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_t_wet_bulb_si_f32_u` | `result = ricemath.psychro.t_dew_point_from_t_wet_bulb_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_t_wet_bulb_ip_u` | `result = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_u` | `result = ricemath.psychro.t_dew_point_from_t_wet_bulb_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_wet_bulb, t_wet_bulb_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_wet_bulb`, `t_wet_bulb_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_vap_pres_si_u` | `result = ricemath.psychro.t_dew_point_from_vap_pres_si_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_vap_pres_si_f32_u` | `result = ricemath.psychro.t_dew_point_from_vap_pres_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_vap_pres_ip_u` | `result = ricemath.psychro.t_dew_point_from_vap_pres_ip_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dew_point_from_vap_pres_ip_f32_u` | `result = ricemath.psychro.t_dew_point_from_vap_pres_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, vap_pres, vap_pres_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `vap_pres`, `vap_pres_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_u` | `result = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si_u(enthalpy, enthalpy_std_dev, hum_ratio, hum_ratio_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u` | `result = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_u(enthalpy, enthalpy_std_dev, hum_ratio, hum_ratio_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u` | `result = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_u(enthalpy, enthalpy_std_dev, hum_ratio, hum_ratio_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u` | `result = ricemath.psychro.t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_u(enthalpy, enthalpy_std_dev, hum_ratio, hum_ratio_std_dev)` | `enthalpy`, `enthalpy_std_dev`, `hum_ratio`, `hum_ratio_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u` | `result = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_u(volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `volume`, `volume_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u` | `result = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32_u(volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `volume`, `volume_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u` | `result = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_u(volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `volume`, `volume_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u` | `result = ricemath.psychro.t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_u(volume, volume_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `volume`, `volume_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_fahrenheit_from_t_rankine_ip_u` | `result = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_u(t_rankine, t_rankine_std_dev)` | `t_rankine`, `t_rankine_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_u` | `result = ricemath.psychro.t_fahrenheit_from_t_rankine_ip_f32_u(t_rankine, t_rankine_std_dev)` | `t_rankine`, `t_rankine_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_kelvin_from_t_celsius_si_u` | `result = ricemath.psychro.t_kelvin_from_t_celsius_si_u(t_celsius, t_celsius_std_dev)` | `t_celsius`, `t_celsius_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_kelvin_from_t_celsius_si_f32_u` | `result = ricemath.psychro.t_kelvin_from_t_celsius_si_f32_u(t_celsius, t_celsius_std_dev)` | `t_celsius`, `t_celsius_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_rankine_from_t_fahrenheit_ip_u` | `result = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_u(t_fahrenheit, t_fahrenheit_std_dev)` | `t_fahrenheit`, `t_fahrenheit_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_u` | `result = ricemath.psychro.t_rankine_from_t_fahrenheit_ip_f32_u(t_fahrenheit, t_fahrenheit_std_dev)` | `t_fahrenheit`, `t_fahrenheit_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_hum_ratio_si_u` | `result = ricemath.psychro.t_wet_bulb_from_hum_ratio_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_hum_ratio_si_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_hum_ratio_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_hum_ratio_ip_u` | `result = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_hum_ratio_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_rel_hum_si_u` | `result = ricemath.psychro.t_wet_bulb_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_rel_hum_si_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_rel_hum_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_rel_hum_ip_u` | `result = ricemath.psychro.t_wet_bulb_from_rel_hum_ip_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_t_dew_point_si_u` | `result = ricemath.psychro.t_wet_bulb_from_t_dew_point_si_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_t_dew_point_si_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_t_dew_point_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_t_dew_point_ip_u` | `result = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_u` | `result = ricemath.psychro.t_wet_bulb_from_t_dew_point_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, t_dew_point, t_dew_point_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `t_dew_point`, `t_dew_point_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_hum_ratio_si_u` | `result = ricemath.psychro.vap_pres_from_hum_ratio_si_u(hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_hum_ratio_si_f32_u` | `result = ricemath.psychro.vap_pres_from_hum_ratio_si_f32_u(hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_hum_ratio_ip_u` | `result = ricemath.psychro.vap_pres_from_hum_ratio_ip_u(hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_hum_ratio_ip_f32_u` | `result = ricemath.psychro.vap_pres_from_hum_ratio_ip_f32_u(hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_rel_hum_si_u` | `result = ricemath.psychro.vap_pres_from_rel_hum_si_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_rel_hum_si_f32_u` | `result = ricemath.psychro.vap_pres_from_rel_hum_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_rel_hum_ip_u` | `result = ricemath.psychro.vap_pres_from_rel_hum_ip_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_rel_hum_ip_f32_u` | `result = ricemath.psychro.vap_pres_from_rel_hum_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, rel_hum, rel_hum_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `rel_hum`, `rel_hum_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_t_dew_point_si_u` | `result = ricemath.psychro.vap_pres_from_t_dew_point_si_u(t_dew_point, t_dew_point_std_dev)` | `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_t_dew_point_si_f32_u` | `result = ricemath.psychro.vap_pres_from_t_dew_point_si_f32_u(t_dew_point, t_dew_point_std_dev)` | `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_t_dew_point_ip_u` | `result = ricemath.psychro.vap_pres_from_t_dew_point_ip_u(t_dew_point, t_dew_point_std_dev)` | `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vap_pres_from_t_dew_point_ip_f32_u` | `result = ricemath.psychro.vap_pres_from_t_dew_point_ip_f32_u(t_dew_point, t_dew_point_std_dev)` | `t_dew_point`, `t_dew_point_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vapor_pressure_deficit_si_u` | `result = ricemath.psychro.vapor_pressure_deficit_si_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vapor_pressure_deficit_si_f32_u` | `result = ricemath.psychro.vapor_pressure_deficit_si_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vapor_pressure_deficit_ip_u` | `result = ricemath.psychro.vapor_pressure_deficit_ip_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |
| `rm_psychro_vapor_pressure_deficit_ip_f32_u` | `result = ricemath.psychro.vapor_pressure_deficit_ip_f32_u(t_dry_bulb, t_dry_bulb_std_dev, hum_ratio, hum_ratio_std_dev, pressure, pressure_std_dev)` | `t_dry_bulb`, `t_dry_bulb_std_dev`, `hum_ratio`, `hum_ratio_std_dev`, `pressure`, `pressure_std_dev` | `value`, `std_dev`, `note` |

## Accuracy

The C library uses the equations of PsychroLib. A `double` result has the same bits as the result of the Rust library for the same input. A `single` result is the `double` calculation, rounded once to `single`.

### Numbers with an uncertainty

These functions currently take plain numbers only. Measured-input forms come later.
Their measured inputs are intended to count as independent.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the available language interfaces.

## Comfort and air process functions in detail

Each section below has the plain words, the call, the inputs, the result and the errors of one function. The order is the order of the functions page.

### `heat_index_f`

**In plain words:** Tells you how hot the air feels when it is warm and humid. Use it for a weather station or a work-safety log.

**Call:**
```matlab
result = ricemath.psychro.heat_index_f(t_f, rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 80 or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degF.

**Errors:**
- `t_f` is below 80 or `rel_hum` is below 0.4 (the fitted range). The error kind is `out_of_range`.
- `rel_hum` is above 1 or below 0. The error kind is `out_of_range`.

### `heat_index_c`

**In plain words:** The same 'feels like' heat value, with the temperature in degC.

**Call:**
```matlab
result = ricemath.psychro.heat_index_c(t_c, rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 26.67 (80 degF) or more.
- `rel_hum`: relative humidity as a fraction. Allowed: 0.4 to 1.

**Result:** Heat index, in degC.

**Errors:**
- `t_c` is below 26.67 or `rel_hum` is below 0.4. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `heat_index_f_or_air`

**In plain words:** Gives the heat index in degF, or the air temperature when the heat index does not apply.

**Call:**
```matlab
result = ricemath.psychro.heat_index_f_or_air(t_f, rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_f` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `heat_index_c_or_air`

**In plain words:** Gives the heat index in degC, or the air temperature when the heat index does not apply.

**Call:**
```matlab
result = ricemath.psychro.heat_index_c_or_air(t_c, rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Heat index, or `t_c` outside the fitted range.

**Errors:**
- An input is NaN or infinite, or `rel_hum` is outside 0 to 1.

### `heat_index_in_fitted_range`

**In plain words:** Tells you whether the heat index formula applies to a temperature and humidity.

**Call:**
```matlab
result = ricemath.psychro.heat_index_in_fitted_range(t_f, rel_hum)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `rel_hum`: relative humidity as a fraction.

**Result:** `true` when `t_f` is 80 or more and `rel_hum` is 0.4 or more.

**Errors:**
- It does not fail. A NaN gives `false`.

### `wind_chill_f`

**In plain words:** Tells you how cold the air feels with the wind. Use it for cold-weather displays.

**Call:**
```matlab
result = ricemath.psychro.wind_chill_f(t_f, v_mph)
```
**Inputs:**
- `t_f`: air temperature, in degF. Allowed: 50 or less.
- `v_mph`: wind speed, in miles per hour. Allowed: more than 3.

**Result:** Wind chill, in degF.

**Errors:**
- `t_f` is above 50 or `v_mph` is 3 or less. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `wind_chill_f_or_air`

**In plain words:** Gives the wind chill in degF, or the air temperature when the wind chill does not apply.

**Call:**
```matlab
result = ricemath.psychro.wind_chill_f_or_air(t_f, v_mph)
```
**Inputs:**
- `t_f`: air temperature, in degF.
- `v_mph`: wind speed, in miles per hour.

**Result:** Wind chill, or `t_f` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `wind_chill_c`

**In plain words:** The same wind chill, with the temperature in degC and the wind in km/h.

**Call:**
```matlab
result = ricemath.psychro.wind_chill_c(t_c, v_kmh)
```
**Inputs:**
- `t_c`: air temperature, in degC. Allowed: 10 or less.
- `v_kmh`: wind speed, in km/h. Allowed: more than 4.828032.

**Result:** Wind chill, in degC.

**Errors:**
- `t_c` is above 10 or `v_kmh` is too low. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `wind_chill_c_or_air`

**In plain words:** Gives the wind chill in degC, or the air temperature when the wind chill does not apply.

**Call:**
```matlab
result = ricemath.psychro.wind_chill_c_or_air(t_c, v_kmh)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `v_kmh`: wind speed, in km/h.

**Result:** Wind chill, or `t_c` outside the valid range.

**Errors:**
- An input is NaN or infinite.

### `humidex`

**In plain words:** Tells you how hot and humid the air feels in the Canadian humidex scale.

**Call:**
```matlab
result = ricemath.psychro.humidex(t_c, dew_point_c)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `dew_point_c`: dew point, in degC. Allowed: above -273.15 and not above `t_c`.

**Result:** Humidex (a number on a degC-like scale).

**Errors:**
- `dew_point_c` is above `t_c`. The error kind is `inconsistent_inputs`.
- `dew_point_c` is at or below -273.15. The error kind is `out_of_range`.
- An input is NaN or infinite. The error kind is `non_finite`.

### `humidex_from_rh`

**In plain words:** The humidex from a temperature and a relative humidity.

**Call:**
```matlab
result = ricemath.psychro.humidex_from_rh(t_c, rel_hum)
```
**Inputs:**
- `t_c`: air temperature, in degC.
- `rel_hum`: relative humidity as a fraction, 0 to 1.

**Result:** Humidex.

**Errors:**
- The errors of the dew-point function and of humidex. A relative humidity outside 0 to 1 is `out_of_range`.

### `humidex_band`

**In plain words:** Puts a humidex value into one of five ranges.

**Call:**
```matlab
result = ricemath.psychro.humidex_band(h)
```
**Inputs:**
- `h`: a humidex value.

**Result:** One of `Under20`, `From20To29`, `From30To39`, `From40To45`, `Over45`.

**Errors:**
- It does not fail. A NaN gives `Under20`.

### `mix_streams`

**In plain words:** Mixes two air streams and gives the state of the mixture. Use it for return air and outside air.

**Call:**
```matlab
result = ricemath.psychro.mix_streams_si(m1, t1, w1, m2, t2, w2, pressure)
result = ricemath.psychro.mix_streams_ip(m1, t1, w1, m2, t2, w2, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m1`, `m2` (dry-air flows, kg/s, above 0); `t1`, `t2` (degC); `w1`, `w2` (humidity ratios, kg/kg, 0 or more); `pressure` (Pa, above 0).

**Result:** A `MixResult` with the dry-air flow, the dry-bulb temperature, the humidity ratio, the enthalpy, the relative humidity and `fog`. When `fog` is true, liquid water forms; the state shown is the formal one and the true final state is not computed.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, the pressure is 0 or below, or a number is not finite.

### `mix_fraction_for_temperature`

**In plain words:** Finds the share of stream 1 in the mixture that gives a wanted temperature.

**Call:**
```matlab
result = ricemath.psychro.mix_fraction_for_temperature_si(t1, w1, t2, w2, t_target, pressure)
result = ricemath.psychro.mix_fraction_for_temperature_ip(t1, w1, t2, w2, t_target, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t1`, `w1`, `t2`, `w2`, `t_target` (degC) and `pressure` (Pa).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `t_target` is outside the two stream temperatures, or `t1` equals `t2`.

### `mix_fraction_for_humidity`

**In plain words:** Finds the share of stream 1 that gives a wanted humidity ratio: `(w_target - w2) / (w1 - w2)`.

**Call:**
```matlab
result = ricemath.psychro.mix_fraction_for_humidity_si(w1, w2, w_target)
result = ricemath.psychro.mix_fraction_for_humidity_ip(w1, w2, w_target)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `w1`, `w2`, `w_target` (kg/kg).

**Result:** The dry-air mass fraction of stream 1, from 0 to 1.

**Errors:** `w_target` is outside the two streams, or `w1` equals `w2`.

### `sensible_heat`

**In plain words:** The heat to warm or cool air when its humidity ratio does not change, in W for a flow in kg/s.

**Call:**
```matlab
result = ricemath.psychro.sensible_heat_si(m, t_in, t_out, w, pressure)
result = ricemath.psychro.sensible_heat_ip(m, t_in, t_out, w, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `t_out` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** `m (h(t_out, w) - h(t_in, w))`; positive for heating.

**Errors:** `w` is below 0 or the pressure is 0 or below.

### `coil_loads`

**In plain words:** The condensate and the heat taken out by a cooling coil that also dries the air, split into a sensible and a latent part.

**Call:**
```matlab
result = ricemath.psychro.coil_loads_si(m, t_in, w_in, t_out, w_out, t_condensate)
result = ricemath.psychro.coil_loads_ip(m, t_in, w_in, t_out, w_out, t_condensate)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m` (kg/s), `t_in`, `w_in`, `t_out`, `w_out`, `t_condensate` (degC).

**Result:** `CoilLoads`: condensate flow, total, sensible, latent and sensible heat ratio. The split is a convention: the sensible part is the cooling at the outlet humidity ratio. The condensate enthalpy uses 4186 J/(kg K), a round value that is not from a read source.

**Errors:** a flow is 0 or below, a humidity ratio is below 0, or `w_out` is above `w_in`.

### `humidify_steam`

**In plain words:** The state of the air after steam is added. You give the specific enthalpy of the steam in the reference state of the crate (liquid water at 0 degC is 0); the crate has no steam table.

**Call:**
```matlab
result = ricemath.psychro.humidify_steam_si(m, t_in, w_in, steam_flow, steam_enthalpy, pressure)
result = ricemath.psychro.humidify_steam_ip(m, t_in, w_in, steam_flow, steam_enthalpy, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `m`, `steam_flow` (kg/s), `t_in` (degC), `w_in` (kg/kg), `steam_enthalpy` (J/kg), `pressure` (Pa).

**Result:** A `ProcessState` with temperature, humidity ratio, enthalpy and relative humidity.

**Errors:** `m` is 0 or below, the steam flow or humidity ratio is below 0, or a number is not finite.

### `humidify_adiabatic`

**In plain words:** The state after a spray or pad humidifier or a direct evaporative cooler. The wet-bulb temperature stays constant.

**Call:**
```matlab
result = ricemath.psychro.humidify_adiabatic_si(t_in, w_in, effectiveness, pressure)
result = ricemath.psychro.humidify_adiabatic_ip(t_in, w_in, effectiveness, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `effectiveness` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`; `t_out = t_in - effectiveness (t_in - t_wb)`.

**Errors:** the effectiveness is outside 0 to 1, or the humidity ratio is below 0.

### `coil_bypass`

**In plain words:** The air state after a coil with a bypass factor: a share of the air passes the coil unchanged, the rest leaves saturated at the apparatus dew point. Textbooks often define the factor with temperatures, and then the values differ a little.

**Call:**
```matlab
result = ricemath.psychro.coil_bypass_si(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure)
result = ricemath.psychro.coil_bypass_ip(t_in, w_in, t_apparatus_dew_point, bypass_factor, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `t_in` (degC), `w_in` (kg/kg), `t_apparatus_dew_point` (degC), `bypass_factor` (0 to 1), `pressure` (Pa).

**Result:** A `ProcessState`. Factor 1 gives the inlet air; factor 0 gives the saturated air.

**Errors:** the bypass factor is outside 0 to 1, or the humidity ratio is below 0.

### `bypass_factor_of`

**In plain words:** The bypass factor from enthalpies: `(h_out - h_adp) / (h_in - h_adp)`.

**Call:**
```matlab
result = ricemath.psychro.bypass_factor_of_si(h_in, h_out, h_adp)
result = ricemath.psychro.bypass_factor_of_ip(h_in, h_out, h_adp)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `h_in`, `h_out`, `h_adp` (J/kg of dry air).

**Result:** The factor, without a unit.

**Errors:** `h_in` equals `h_adp`.

### `dry_air_mass_flow`

**In plain words:** Turns a volume flow of moist air into a flow of dry air: `volume_flow / v`.

**Call:**
```matlab
result = ricemath.psychro.dry_air_mass_flow_si(volume_flow, t, w, pressure)
result = ricemath.psychro.dry_air_mass_flow_ip(volume_flow, t, w, pressure)
```

The name ends with `Si` or `_si` for SI units, and with `Ip` or `_ip` for IP units.

**Inputs:** `volume_flow` (m3/s, above 0), `t` (degC), `w` (kg/kg), `pressure` (Pa).

**Result:** The dry-air flow, in kg/s.

**Errors:** the volume flow is 0 or below, the humidity ratio is below 0, or the pressure is 0 or below.


## Release notes

- 0.1.1: first MATLAB and Octave functions and Octave package.

## Help

Report a problem at <https://github.com/ricemath/ricemath-psychro/issues>. Give the call, the inputs and the output.

## Comfort and air process functions with an uncertainty

The package `ricemath.psychro` has `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u`. The first six also have an `_f32` form. Each measured input is two arguments: the value and `NAME_std_dev`. The inputs are independent. `fit_uncertainty` is in the unit of the result. The result is a struct. Each output has the fields `OUTPUT_value`, `OUTPUT_std_dev` and `OUTPUT_note`. `mix_streams_u` also has the field `fog`. A bad standard deviation throws `ricemath:psychro:bad_std_dev`. The files are written by `python3 -I tools/matlab/gen_mex_u.py`.

## Technical notes

### Bits

The MEX gateway copies each value to and from the C library without a change. The `_f32` forms change the input to `single` before the call and give the `single` result of the C library.

### Bulk calls with statistics

`ricemath_psychro_bulk(name, in1, in2, ..., 'Summary', true, 'Limits', [..], 'Histogram', [low high bins], 'Groups', ids, 'FirstRow', k, 'Values', false)` calculates a whole row vector with one of six functions (SI units). With no option you get the columns only. The result is a struct with the fields `code`, `values`, `status` and `stats`. The C library calculates the statistics. A failed row has NaN and a status that is not zero, and it is left out. `ricemath_psychro_bulk_merge(a, b)` joins two parts. A call that the C library rejects throws `ricemath:psychro:<kind name>` with its status code.

### Lint and tests

The script `tools/gate.sh` runs these MATLAB steps:

- the check that `matlab/generated/` agrees with the C header (`tools/matlab/gen_mex.py --check`);
- the miss_hit tools `mh_style`, `mh_lint` and `mh_metric --ci`;
- the C lint of the MEX gateway (`gcc`, `clang-tidy`, `cppcheck`);
- the MEX build and the Octave tests in `matlab/tests/`, which include a replay of the fixture rows with the same bits, status codes and error fields.

Write a lint exception only as `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->