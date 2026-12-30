# psychro, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-psychro/blob/main/csharp/README.md) | [Perl](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-psychro/blob/main/java/README.md) | [Fortran](https://github.com/ricemath/ricemath-psychro/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-psychro/blob/main/docs/matlab.md) | [Kotlin](https://github.com/ricemath/ricemath-psychro/blob/main/kotlin/README.md) | [PHP](https://github.com/ricemath/ricemath-psychro/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-psychro/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-psychro/blob/main/vb/README.md)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which the air starts to drop water.

This page is for programs written in COBOL. They call the C library of `ricemath-psychro` with `CALL`. The library has 43 functions for moist air, in SI and IP units, in double and single precision. The code is for GnuCOBOL 3 or newer.

## Missing bulk statistics

Bulk summary, limits, histogram, group statistics and statistics merge are not offered yet for
`moist_air_enthalpy`, `t_dry_bulb_from_enthalpy_and_hum_ratio`, `moist_air_volume`,
`moist_air_density`, `dry_air_density` and `hum_ratio_from_vap_pres`.
See [bulk data](../docs/guide/bulk-data.md) for the six function names and available bindings.

## Install

You need the GnuCOBOL compiler `cobc` (version 3 or newer) and the C library of `ricemath-psychro`. Build the C library from a checkout, then compile your program with it:

```sh
git clone https://github.com/ricemath/ricemath-psychro
cd ricemath-psychro
cargo build --release -p ricemath-psychro-capi
cobc -x -free -fstatic-call -o myprogram myprogram.cob \
  target/release/libricemath_psychro_capi.a -ldl -lpthread -lm
```

- The folder `cobol/copy/` has the copybook `RMPSYST.cpy`. It has the status codes and the constants of the library. Add `-I cobol/copy` to `cobc` and write `COPY RMPSYST.` in your program.
- Pass a number of type `double` as `COMP-2` and a number of type `float` as `COMP-1`. Pass an integer of 32 bits as `PIC S9(9) COMP-5`.
- Pass an input `BY VALUE`. Pass an output `BY REFERENCE`. Take the status with `RETURNING`.
- To use the shared library `libricemath_psychro_capi.so` instead, leave out `-fstatic-call` and the `.a` file, and add `-L target/release -lricemath_psychro_capi`.

## Quick start

This program gets a result. It finds the humidity ratio, wet-bulb temperature, dew point, enthalpy and volume of air at 25 degC, 50 % relative humidity and 101325 Pa:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. QUICKSTART.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  W-T COMP-2 VALUE 25.
01  W-RH COMP-2 VALUE 0.5.
01  W-P COMP-2 VALUE 101325.
01  W-OUT COMP-2 OCCURS 7 TIMES.
01  W-CODE PIC S9(9) COMP-5.
01  W-SHOW PIC -9.999999999.
01  W-SHOW2 PIC -(5)9.999.
PROCEDURE DIVISION.
MAIN.
    CALL "rm_psychro_calc_from_rel_hum_si"
        USING BY VALUE W-T BY VALUE W-RH BY VALUE W-P
              BY REFERENCE W-OUT (1) BY REFERENCE W-OUT (2)
              BY REFERENCE W-OUT (3) BY REFERENCE W-OUT (4)
              BY REFERENCE W-OUT (5) BY REFERENCE W-OUT (6)
              BY REFERENCE W-OUT (7)
        RETURNING W-CODE
    IF W-CODE NOT = 0
        DISPLAY "status " W-CODE
        STOP RUN
    END-IF
    COMPUTE W-SHOW ROUNDED = W-OUT (1)
    DISPLAY "humidity ratio " W-SHOW " kg/kg"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (2)
    DISPLAY "wet bulb " FUNCTION TRIM(W-SHOW2) " degC"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (3)
    DISPLAY "dew point " FUNCTION TRIM(W-SHOW2) " degC"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (5)
    DISPLAY "enthalpy " FUNCTION TRIM(W-SHOW2) " J/kg"
    COMPUTE W-SHOW ROUNDED = W-OUT (6)
    DISPLAY "volume " W-SHOW " m3/kg"
    STOP RUN.
END PROGRAM QUICKSTART.
```

Output:

```text
humidity ratio  0.009881044 kg/kg
wet bulb 17.889 degC
dew point 13.864 degC
enthalpy 50321.959 J/kg
volume  0.858043264 m3/kg
```

## How to read an error

Each function gives a status number. 0 means success. When the status is not 0, the function writes no output, and your program goes on. It does not stop.

- 5: an output address was null.
- Any other status is the kind of error plus 256 times the place of the input that caused it (1 for the first input). When no input is named, the status is the kind alone.
- Kinds: 1 `out_of_range` (an input is outside the limits), 2 `inconsistent_inputs` (the inputs do not fit together), 3 `no_convergence` (the search for an answer did not finish), 4 `non_finite` (an input is NaN or infinite).

For example, the status 513 is kind 1 for the second input: the relative humidity was out of range. The copybook `RMPSYST.cpy` names these numbers. To get the name of a kind, call `rm_psychro_error_kind` with the status (`BY VALUE`, `RETURNING` a `PIC S9(9) COMP-5`), then `rm_psychro_error_kind_name` with the kind (`RETURNING` a `POINTER`). The text ends with a null byte. Do not free it. `rm_psychro_version` gives the version in the same way.

## Functions

Each function has four forms: `rm_psychro_<name>_si`, `rm_psychro_<name>_ip`, and the same two with `_f32` at the end. The `_f32` forms take and give `COMP-1` items. The others take and give `COMP-2` items.

The C header has no struct and no callback, so no function takes a `PROCEDURE-POINTER`. Every function of the header can be called from COBOL.

## Numbers with uncertainty

Plain calls do not change. A plain call passes each input number by value:

```cobol
CALL "rm_psychro_sat_vap_pres_si"
    USING BY VALUE W-T BY REFERENCE W-PW RETURNING W-CODE
```

For a call with uncertainty, add `COPY RMPSYU` in working storage and
`COPY RMPSYUC` after your main procedure's `STOP RUN`. Each paragraph name ends
in `-U`. Supply nominal inputs and standard deviations in the same input order:

```cobol
MOVE 25 TO RM-INPUT-U(1)
MOVE 0.1 TO RM-STD-DEV-U(1)
PERFORM SAT-VAP-PRES-SI-U
IF RM-STATUS-U = 0
    MOVE 1 TO RM-NOTE-INDEX-U
    PERFORM NOTE-TEXT-U
    DISPLAY RM-NOTE-TEXT-U
    IF FUNCTION MOD(RM-NOTE-U(1), 256) NOT = 2
        DISPLAY RM-OUTPUT-U(1) " +/- " RM-OUTPUT-STD-U(1)
    END-IF
END-IF
```

Always read the note of each output after success. `near_limit` names the
input; the result is complete and status is zero. `unavailable` explains a jump;
that output contains NaN, while the other outputs remain available. A jump in a
single-output function gives error kind 8. Error kind 6 means `bad_std_dev` and
kind 7 means `bad_correlation`. The kind is `FUNCTION MOD(RM-STATUS-U, 256)`;
`FUNCTION INTEGER(RM-STATUS-U / 256)` gives the input position for input errors.
Use `PERFORM ERROR-TEXT-U` and read `RM-ERROR-TEXT-U` for the reason and input name.
Errors leave output arrays unchanged. Negative or nonfinite deviations are errors.

`RM-GRADIENT-U((output - 1) * input_count + input)` holds a partial derivative.
An exact input has zero standard deviation and zero gradient. A temperature
standard deviation is a temperature difference. Inputs are independent when
`RM-CORRELATION-U` is NULL. To link inputs, fill the square, row-major matrix in
`RM-CORR-U`, then set `RM-CORRELATION-U` to the address of `RM-CORRELATIONS-U`.
The paragraphs call the C `_propagate` functions with arrays by reference.
The `-F32-U` paragraphs round inputs to single precision and return their
results in the same working-storage output fields.
See `cobol/examples/uncertain.cob` for a program that also checks a warning.

<!-- functions-begin -->

### `calc_from_rel_hum`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the relative humidity and the pressure. Use it when you need many properties at once.

**Call:** `CALL "rm_psychro_calc_from_rel_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_calc_from_rel_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_calc_from_rel_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_calc_from_rel_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `out_t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `COMP-2` | 1 | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `calc_from_t_dew_point`

**In plain words:** Gives you the whole moist-air state in one call, when you know the temperature, the dew point and the pressure. Use it when you need many properties at once.

**Call:** `CALL "rm_psychro_calc_from_t_dew_point_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_calc_from_t_dew_point_ip"` (IP, COMP-2); `CALL "rm_psychro_calc_from_t_dew_point_si_f32"` (SI, COMP-1); `CALL "rm_psychro_calc_from_t_dew_point_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `out_t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `COMP-2` | 1 | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `calc_from_t_wet_bulb`

**In plain words:** Gives you the whole moist-air state in one call, when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you need many properties at once.

**Call:** `CALL "rm_psychro_calc_from_t_wet_bulb_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_calc_from_t_wet_bulb_ip"` (IP, COMP-2); `CALL "rm_psychro_calc_from_t_wet_bulb_si_f32"` (SI, COMP-1); `CALL "rm_psychro_calc_from_t_wet_bulb_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |
| `out_moist_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |
| `out_moist_air_volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of moist air per mass of dry air |
| `out_degree_of_saturation` | `COMP-2` | 1 | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `degree_of_saturation`

**In plain words:** Tells you how full of water the air is, compared with full air at the same temperature and pressure. The answer is 0 for dry air and 1 for full air.

**Call:** `CALL "rm_psychro_degree_of_saturation_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_degree_of_saturation_ip"` (IP, COMP-2); `CALL "rm_psychro_degree_of_saturation_si_f32"` (SI, COMP-1); `CALL "rm_psychro_degree_of_saturation_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_degree_of_saturation` | `COMP-2` | 1 | 1 | Degree of saturation, humidity ratio over saturated humidity ratio |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `dry_air_density`

**In plain words:** Tells you the mass of 1 m3 of dry air, at a temperature and a pressure. Use it to turn an air flow in volume into a flow in mass.

**Call:** `CALL "rm_psychro_dry_air_density_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_dry_air_density_ip"` (IP, COMP-2); `CALL "rm_psychro_dry_air_density_si_f32"` (SI, COMP-1); `CALL "rm_psychro_dry_air_density_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_dry_air_density` | `COMP-2` | kg/m3 | lb/ft3 | Density of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `dry_air_enthalpy`

**In plain words:** Tells you the heat content of 1 kg of dry air at a temperature. Use it to size heating or cooling.

**Call:** `CALL "rm_psychro_dry_air_enthalpy_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_dry_air_enthalpy_ip"` (IP, COMP-2); `CALL "rm_psychro_dry_air_enthalpy_si_f32"` (SI, COMP-1); `CALL "rm_psychro_dry_air_enthalpy_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_dry_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `dry_air_volume`

**In plain words:** Tells you how much space 1 kg of dry air takes, at a temperature and a pressure. Use it to size fans and ducts.

**Call:** `CALL "rm_psychro_dry_air_volume_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_dry_air_volume_ip"` (IP, COMP-2); `CALL "rm_psychro_dry_air_volume_si_f32"` (SI, COMP-1); `CALL "rm_psychro_dry_air_volume_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_dry_air_volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_enthalpy_and_t_dry_bulb`

**In plain words:** Tells you the humidity ratio when you know the heat content and the air temperature. Use it to undo a moist-air enthalpy calculation.

**Call:** `CALL "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_rel_hum`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the temperature, the relative humidity and the pressure. Use it when a sensor gives relative humidity.

**Call:** `CALL "rm_psychro_hum_ratio_from_rel_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_rel_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_rel_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_rel_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_specific_hum`

**In plain words:** Changes a specific humidity into a humidity ratio. Use it when your data counts water per kg of moist air.

**Call:** `CALL "rm_psychro_hum_ratio_from_specific_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_specific_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_specific_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_specific_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `specific_hum` | `COMP-2` | kg/kg | lb/lb | Specific humidity, mass of water per mass of moist air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_t_dew_point`

**In plain words:** Tells you the humidity ratio of the air when you know its dew point and the pressure. Use it when a dew-point sensor is your source.

**Call:** `CALL "rm_psychro_hum_ratio_from_t_dew_point_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_t_dew_point_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_t_dew_point_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_t_dew_point_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_t_wet_bulb`

**In plain words:** Tells you the humidity ratio when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `CALL "rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_t_wet_bulb_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_t_wet_bulb_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_t_wet_bulb_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `hum_ratio_from_vap_pres`

**In plain words:** Tells you how many kg of water the air holds for each kg of dry air, when you know the vapour pressure. Use it to move from a pressure view to a mass view.

**Call:** `CALL "rm_psychro_hum_ratio_from_vap_pres_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_hum_ratio_from_vap_pres_ip"` (IP, COMP-2); `CALL "rm_psychro_hum_ratio_from_vap_pres_si_f32"` (SI, COMP-1); `CALL "rm_psychro_hum_ratio_from_vap_pres_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `moist_air_density`

**In plain words:** Tells you the mass of 1 m3 of moist air, water included. Use it to turn an air flow in volume into a flow in mass.

**Call:** `CALL "rm_psychro_moist_air_density_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_moist_air_density_ip"` (IP, COMP-2); `CALL "rm_psychro_moist_air_density_si_f32"` (SI, COMP-1); `CALL "rm_psychro_moist_air_density_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_moist_air_density` | `COMP-2` | kg/m3 | lb/ft3 | Density of moist air (mass of dry air plus water per volume) |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `moist_air_enthalpy`

**In plain words:** Tells you the heat content of moist air, for each kg of dry air in it. Use it to size heating, cooling and drying.

**Call:** `CALL "rm_psychro_moist_air_enthalpy_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_moist_air_enthalpy_ip"` (IP, COMP-2); `CALL "rm_psychro_moist_air_enthalpy_si_f32"` (SI, COMP-1); `CALL "rm_psychro_moist_air_enthalpy_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_moist_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `moist_air_volume`

**In plain words:** Tells you how much space moist air takes, for each kg of dry air in it. Use it to size fans and ducts.

**Call:** `CALL "rm_psychro_moist_air_volume_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_moist_air_volume_ip"` (IP, COMP-2); `CALL "rm_psychro_moist_air_volume_si_f32"` (SI, COMP-1); `CALL "rm_psychro_moist_air_volume_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_moist_air_volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of moist air per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `rel_hum_from_hum_ratio`

**In plain words:** Tells you the relative humidity when you know how much water the air holds by mass. Use it to show a humidity that people know.

**Call:** `CALL "rm_psychro_rel_hum_from_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_rel_hum_from_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_rel_hum_from_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_rel_hum_from_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `rel_hum_from_t_dew_point`

**In plain words:** Tells you the relative humidity when you know the air temperature and the dew point. Use it to turn a dew-point reading into a humidity that people know.

**Call:** `CALL "rm_psychro_rel_hum_from_t_dew_point_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_rel_hum_from_t_dew_point_ip"` (IP, COMP-2); `CALL "rm_psychro_rel_hum_from_t_dew_point_si_f32"` (SI, COMP-1); `CALL "rm_psychro_rel_hum_from_t_dew_point_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `rel_hum_from_t_wet_bulb`

**In plain words:** Tells you the relative humidity when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it with a wet-bulb thermometer.

**Call:** `CALL "rm_psychro_rel_hum_from_t_wet_bulb_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_rel_hum_from_t_wet_bulb_ip"` (IP, COMP-2); `CALL "rm_psychro_rel_hum_from_t_wet_bulb_si_f32"` (SI, COMP-1); `CALL "rm_psychro_rel_hum_from_t_wet_bulb_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `rel_hum_from_vap_pres`

**In plain words:** Tells you how full of water the air is, as a fraction, when you know the vapour pressure. Use it to show a humidity that people know.

**Call:** `CALL "rm_psychro_rel_hum_from_vap_pres_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_rel_hum_from_vap_pres_ip"` (IP, COMP-2); `CALL "rm_psychro_rel_hum_from_vap_pres_si_f32"` (SI, COMP-1); `CALL "rm_psychro_rel_hum_from_vap_pres_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `sat_air_enthalpy`

**In plain words:** Tells you the heat content of air that is full of water, at a given temperature and pressure. Use it for cooling-coil and drying work.

**Call:** `CALL "rm_psychro_sat_air_enthalpy_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_sat_air_enthalpy_ip"` (IP, COMP-2); `CALL "rm_psychro_sat_air_enthalpy_si_f32"` (SI, COMP-1); `CALL "rm_psychro_sat_air_enthalpy_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_sat_air_enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of saturated air per mass of dry air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `sat_hum_ratio`

**In plain words:** Tells you the most water that air can carry, in kg per kg of dry air, at a given temperature and pressure. Use it to know when air is full.

**Call:** `CALL "rm_psychro_sat_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_sat_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_sat_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_sat_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_sat_hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio of saturated air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `sat_vap_pres`

**In plain words:** Tells you the most water vapour that air can hold at a given temperature, written as a pressure. Use it as the base of most humidity work.

**Call:** `CALL "rm_psychro_sat_vap_pres_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_sat_vap_pres_ip"` (IP, COMP-2); `CALL "rm_psychro_sat_vap_pres_si_f32"` (SI, COMP-1); `CALL "rm_psychro_sat_vap_pres_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_sat_vap_pres` | `COMP-2` | Pa | psi | Saturation vapour pressure |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `sea_level_pressure`

**In plain words:** Tells you what the pressure would be at sea level, when you know the pressure at your height. Use it to compare readings from places at different heights.

**Call:** `CALL "rm_psychro_sea_level_pressure_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_sea_level_pressure_ip"` (IP, COMP-2); `CALL "rm_psychro_sea_level_pressure_si_f32"` (SI, COMP-1); `CALL "rm_psychro_sea_level_pressure_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `station_pressure` | `COMP-2` | Pa | psi | Observed pressure at the station altitude |
| `altitude` | `COMP-2` | m | ft | Altitude above sea level |
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_sea_level_pressure` | `COMP-2` | Pa | psi | Pressure reduced to sea level |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `specific_hum_from_hum_ratio`

**In plain words:** Changes a humidity ratio into a specific humidity. The first counts water per kg of dry air. The second counts water per kg of moist air.

**Call:** `CALL "rm_psychro_specific_hum_from_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_specific_hum_from_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_specific_hum_from_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_specific_hum_from_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_specific_hum` | `COMP-2` | kg/kg | lb/lb | Specific humidity, mass of water per mass of moist air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `standard_atm_pressure`

**In plain words:** Tells you the air pressure of a standard atmosphere at a height above sea level. Use it when you have no barometer reading.

**Call:** `CALL "rm_psychro_standard_atm_pressure_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_standard_atm_pressure_ip"` (IP, COMP-2); `CALL "rm_psychro_standard_atm_pressure_si_f32"` (SI, COMP-1); `CALL "rm_psychro_standard_atm_pressure_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `altitude` | `COMP-2` | m | ft | Altitude above sea level |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_standard_atm_pressure` | `COMP-2` | Pa | psi | Pressure of the standard atmosphere at the altitude |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `standard_atm_temperature`

**In plain words:** Tells you the air temperature of a standard atmosphere at a height above sea level. Use it as a default when you have no measured temperature.

**Call:** `CALL "rm_psychro_standard_atm_temperature_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_standard_atm_temperature_ip"` (IP, COMP-2); `CALL "rm_psychro_standard_atm_temperature_si_f32"` (SI, COMP-1); `CALL "rm_psychro_standard_atm_temperature_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `altitude` | `COMP-2` | m | ft | Altitude above sea level |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_standard_atm_temperature` | `COMP-2` | degC | degF | Temperature of the standard atmosphere at the altitude |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `station_pressure`

**In plain words:** Tells you the pressure that a barometer shows at your height, when you know the sea-level pressure of a weather report. It is the reverse of `sea_level_pressure`.

**Call:** `CALL "rm_psychro_station_pressure_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_station_pressure_ip"` (IP, COMP-2); `CALL "rm_psychro_station_pressure_si_f32"` (SI, COMP-1); `CALL "rm_psychro_station_pressure_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `sea_level_pressure` | `COMP-2` | Pa | psi | Pressure reduced to sea level |
| `altitude` | `COMP-2` | m | ft | Altitude above sea level |
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_station_pressure` | `COMP-2` | Pa | psi | Observed pressure at the station altitude |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_celsius_from_t_kelvin`

**In plain words:** Changes a temperature from kelvin to degrees Celsius. Use it to show an absolute temperature in a common scale.

**Call:** `CALL "rm_psychro_t_celsius_from_t_kelvin_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_celsius_from_t_kelvin_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_kelvin` | `COMP-2` | K | -- | Temperature in kelvin |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_celsius` | `COMP-2` | degC | -- | Temperature in degrees Celsius |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dew_point_from_hum_ratio`

**In plain words:** Tells you the dew point when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `CALL "rm_psychro_t_dew_point_from_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dew_point_from_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dew_point_from_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dew_point_from_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dew_point_from_rel_hum`

**In plain words:** Tells you the temperature at which the air starts to drop water, when you know the temperature and the relative humidity. Use it to check if a wall or a pipe will get wet.

**Call:** `CALL "rm_psychro_t_dew_point_from_rel_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dew_point_from_rel_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dew_point_from_rel_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dew_point_from_rel_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dew_point_from_t_wet_bulb`

**In plain words:** Tells you the dew point when you know the dry-bulb and wet-bulb temperatures and the pressure. Use it when you have a wet-bulb thermometer.

**Call:** `CALL "rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dew_point_from_t_wet_bulb_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dew_point_from_t_wet_bulb_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dew_point_from_t_wet_bulb_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dew_point_from_vap_pres`

**In plain words:** Tells you the dew point when you know the vapour pressure. Use it when your data is a pressure of water vapour.

**Call:** `CALL "rm_psychro_t_dew_point_from_vap_pres_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dew_point_from_vap_pres_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dew_point_from_vap_pres_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dew_point_from_vap_pres_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dry_bulb_from_enthalpy_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the heat content and the humidity ratio. Use it to undo a moist-air enthalpy calculation.

**Call:** `CALL "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `enthalpy` | `COMP-2` | J/kg | Btu/lb | Enthalpy of moist air per mass of dry air |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_dry_bulb_from_moist_air_volume_and_hum_ratio`

**In plain words:** Tells you the air temperature when you know the volume of the air and the humidity ratio. Use it to undo a moist-air volume calculation.

**Call:** `CALL "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `volume` | `COMP-2` | m3/kg | ft3/lb | Specific volume of moist air per mass of dry air |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_fahrenheit_from_t_rankine`

**In plain words:** Changes a temperature from degrees Rankine to degrees Fahrenheit. Use it to show an absolute IP temperature in a common scale.

**Call:** `CALL "rm_psychro_t_fahrenheit_from_t_rankine_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_fahrenheit_from_t_rankine_ip"` (IP, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_rankine` | `COMP-2` | -- | degR | Temperature in degrees Rankine |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_fahrenheit` | `COMP-2` | -- | degF | Temperature in degrees Fahrenheit |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_kelvin_from_t_celsius`

**In plain words:** Changes a temperature from degrees Celsius to kelvin. Use it when a formula needs absolute temperature.

**Call:** `CALL "rm_psychro_t_kelvin_from_t_celsius_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_kelvin_from_t_celsius_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_celsius` | `COMP-2` | degC | -- | Temperature in degrees Celsius |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_kelvin` | `COMP-2` | K | -- | Temperature in kelvin |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_rankine_from_t_fahrenheit`

**In plain words:** Changes a temperature from degrees Fahrenheit to degrees Rankine. Use it for work in inch-pound (IP) units.

**Call:** `CALL "rm_psychro_t_rankine_from_t_fahrenheit_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_rankine_from_t_fahrenheit_ip"` (IP, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_fahrenheit` | `COMP-2` | -- | degF | Temperature in degrees Fahrenheit |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_rankine` | `COMP-2` | -- | degR | Temperature in degrees Rankine |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_wet_bulb_from_hum_ratio`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know how much water the air holds by mass. Use it when your data is a humidity ratio.

**Call:** `CALL "rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_t_wet_bulb_from_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_wet_bulb_from_rel_hum`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the temperature, the relative humidity and the pressure. Use it for cooling and heat-stress work.

**Call:** `CALL "rm_psychro_t_wet_bulb_from_rel_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_rel_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_t_wet_bulb_from_rel_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_rel_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `t_wet_bulb_from_t_dew_point`

**In plain words:** Tells you what a wet-bulb thermometer would show, when you know the dew point. Use it when a dew-point sensor is your source.

**Call:** `CALL "rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_t_dew_point_ip"` (IP, COMP-2); `CALL "rm_psychro_t_wet_bulb_from_t_dew_point_si_f32"` (SI, COMP-1); `CALL "rm_psychro_t_wet_bulb_from_t_dew_point_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_t_wet_bulb` | `COMP-2` | degC | degF | Wet-bulb temperature |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `vap_pres_from_hum_ratio`

**In plain words:** Tells you the vapour pressure of the air when you know the humidity ratio and the air pressure. Use it to move from a mass view to a pressure view of the water.

**Call:** `CALL "rm_psychro_vap_pres_from_hum_ratio_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_vap_pres_from_hum_ratio_ip"` (IP, COMP-2); `CALL "rm_psychro_vap_pres_from_hum_ratio_si_f32"` (SI, COMP-1); `CALL "rm_psychro_vap_pres_from_hum_ratio_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `vap_pres_from_rel_hum`

**In plain words:** Tells you how much water vapour the air holds, as a pressure, when you know the temperature and the relative humidity. Use it when a sensor gives relative humidity.

**Call:** `CALL "rm_psychro_vap_pres_from_rel_hum_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_vap_pres_from_rel_hum_ip"` (IP, COMP-2); `CALL "rm_psychro_vap_pres_from_rel_hum_si_f32"` (SI, COMP-1); `CALL "rm_psychro_vap_pres_from_rel_hum_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `rel_hum` | `COMP-2` | 1 | 1 | Relative humidity, fraction |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `vap_pres_from_t_dew_point`

**In plain words:** Tells you how much water vapour the air holds when you know its dew point. Use it when a dew-point sensor is your source.

**Call:** `CALL "rm_psychro_vap_pres_from_t_dew_point_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_vap_pres_from_t_dew_point_ip"` (IP, COMP-2); `CALL "rm_psychro_vap_pres_from_t_dew_point_si_f32"` (SI, COMP-1); `CALL "rm_psychro_vap_pres_from_t_dew_point_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dew_point` | `COMP-2` | degC | degF | Dew-point temperature |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_vap_pres` | `COMP-2` | Pa | psi | Partial pressure of water vapour in moist air |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

### `vapor_pressure_deficit`

**In plain words:** Tells you how much more water vapour the air could still take. Use it for plants, drying and other work where dryness of the air matters.

**Call:** `CALL "rm_psychro_vapor_pressure_deficit_ip_f32"` (IP, COMP-1); `CALL "rm_psychro_vapor_pressure_deficit_ip"` (IP, COMP-2); `CALL "rm_psychro_vapor_pressure_deficit_si_f32"` (SI, COMP-1); `CALL "rm_psychro_vapor_pressure_deficit_si"` (SI, COMP-2).

**Inputs** (each `BY VALUE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `t_dry_bulb` | `COMP-2` | degC | degF | Dry-bulb temperature |
| `hum_ratio` | `COMP-2` | kg/kg | lb/lb | Humidity ratio, mass of water per mass of dry air |
| `pressure` | `COMP-2` | Pa | psi | Total (atmospheric) pressure |

**Outputs** (each `BY REFERENCE`):

| Name | Type | SI unit | IP unit | Meaning |
|---|---|---|---|---|
| `out_vapor_pressure_deficit` | `COMP-2` | Pa | psi | Vapour pressure deficit |

**Result:** a `PIC S9(9) COMP-5` status (`RETURNING`). 0 is success. On any other status no output item is changed.

<!-- functions-end -->

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.

## Release notes

- Version 0.1.1: the first COBOL release. All 43 functions of the C library can be called. It has the copybook `RMPSYST.cpy` and one example.

Limits that you must know:

- This is an alpha release. ASHRAE does not certify, approve or endorse it. It does not replace a check of the result by a qualified person.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

The source folder of this page: https://github.com/ricemath/ricemath-psychro/tree/main/cobol

## Technical notes

For maintainers.

- `cobol/tools/gen_cobol.py` writes `cobol/copy/RMPSYTAB.cpy`, `cobol/test/callentry.cob` and the function sections of this page from the C header. `cobol/tools/test.sh` builds and runs the tests with `cobc`.
- The replay test `cobol/test/replay.cob` checks the value rows, the error rows and the round-trip rows of the replay table of the C library. It does not replay the unit rows.

<!-- comfort-functions:begin (python3 -I tools/gen_comfort_pages.py) -->

## Comfort and air process functions

This language has the 44 comfort and air process functions of the C library. A CALL with the function name runs the C function. The result is in the output items. A name with `_f32` takes 32-bit numbers. A name with `_si` or `_ip` is a process in SI or IP units.

| Function | What it does |
|---|---|
| `heat_index_f` | t_f in degF, rel_hum a fraction; result degF. |
| `heat_index_c` | t_c in degC, rel_hum a fraction; result degC. |
| `heat_index_f_or_air` | as heat_index_f; the air temperature outside the fit. |
| `heat_index_c_or_air` | as heat_index_c; the air temperature outside the fit. |
| `wind_chill_f` | t_f in degF, v_mph in mph; result degF. |
| `wind_chill_c` | t_c in degC, v_kmh in km/h; result degC. |
| `wind_chill_f_or_air` | as wind_chill_f; the air temperature outside the range. |
| `wind_chill_c_or_air` | as wind_chill_c; the air temperature outside the range. |
| `humidex` | t_c and dew_point_c in degC; result humidex number. |
| `humidex_from_rh` | t_c in degC, rel_hum a fraction; result humidex number. |
| `heat_index_in_fitted_range` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `humidex_band` | Humidex band code 0 to 4. |
| `heat_index_f_f32` | t_f in degF, rel_hum a fraction; result degF. |
| `heat_index_c_f32` | t_c in degC, rel_hum a fraction; result degC. |
| `heat_index_f_or_air_f32` | as heat_index_f; the air temperature outside the fit. |
| `heat_index_c_or_air_f32` | as heat_index_c; the air temperature outside the fit. |
| `wind_chill_f_f32` | t_f in degF, v_mph in mph; result degF. |
| `wind_chill_c_f32` | t_c in degC, v_kmh in km/h; result degC. |
| `wind_chill_f_or_air_f32` | as wind_chill_f; the air temperature outside the range. |
| `wind_chill_c_or_air_f32` | as wind_chill_c; the air temperature outside the range. |
| `humidex_f32` | t_c and dew_point_c in degC; result humidex number. |
| `humidex_from_rh_f32` | t_c in degC, rel_hum a fraction; result humidex number. |
| `heat_index_in_fitted_range_f32` | 1 inside the fitted range (t_f degF), else 0; NaN gives 0. |
| `humidex_band_f32` | Humidex band code 0 to 4. |
| `mix_streams_si` | Mix two streams; flows per dry air. |
| `mix_fraction_for_temperature_si` | Fraction of stream 1 for a target temperature. |
| `mix_fraction_for_humidity_si` | Fraction of stream 1 for a target humidity ratio. |
| `sensible_heat_si` | Sensible heat of a stream with no condensate. |
| `coil_loads_si` | Loads of a cooling and dehumidifying coil. |
| `humidify_steam_si` | Add steam to a stream. |
| `humidify_adiabatic_si` | Spray or pad humidifier. |
| `coil_bypass_si` | Coil with a bypass factor. |
| `bypass_factor_of_si` | Bypass factor from enthalpies. |
| `dry_air_mass_flow_si` | Dry-air mass flow from a volume flow. |
| `mix_streams_ip` | Mix two streams; flows per dry air. |
| `mix_fraction_for_temperature_ip` | Fraction of stream 1 for a target temperature. |
| `mix_fraction_for_humidity_ip` | Fraction of stream 1 for a target humidity ratio. |
| `sensible_heat_ip` | Sensible heat of a stream with no condensate. |
| `coil_loads_ip` | Loads of a cooling and dehumidifying coil. |
| `humidify_steam_ip` | Add steam to a stream. |
| `humidify_adiabatic_ip` | Spray or pad humidifier. |
| `coil_bypass_ip` | Coil with a bypass factor. |
| `bypass_factor_of_ip` | Bypass factor from enthalpies. |
| `dry_air_mass_flow_ip` | Dry-air mass flow from a volume flow. |

<!-- comfort-functions:end -->

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-psychro/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Comfort and air process functions with an uncertainty

COBOL does not have `heat_index_f_u`, `heat_index_c_u`, `wind_chill_f_u`, `wind_chill_c_u`, `humidex_u`, `humidex_from_rh_u`, `mix_streams_u` and `coil_loads_u`. The C functions take the measured inputs as structs by value (`rm_measured`). A CALL ... BY VALUE in COBOL passes only one elementary item, not a group. These C functions have no `_propagate` form with arrays, because the Rust functions have none. Use the C library.
