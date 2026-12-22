# calc_from_t_dew_point

The function calc_from_t_dew_point calculates the state of moist air from a dew-point temperature.
Its inputs are dry-bulb and dew-point temperatures in degC, and total pressure in Pa.
The result contains humidity ratio, relative humidity, vapour pressure, enthalpy, specific volume, degree of saturation, and wet-bulb and dew-point temperatures.

## Rust

### Get a result

This program uses 20 degC dry-bulb temperature, 10 degC dew-point temperature and 101325 Pa pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let state = si::calc_from_t_dew_point(20.0, 10.0, 101_325.0)?;
    println!("humidity ratio: {:.6} kg/kg", state.hum_ratio);
    println!("wet-bulb temperature: {:.3} degC", state.t_wet_bulb);
    println!("dew-point temperature: {:.3} degC", state.t_dew_point);
    println!("enthalpy: {:.1} J/kg", state.moist_air_enthalpy);
    Ok(())
}
```

```text output
humidity ratio: 0.007630 kg/kg
wet-bulb temperature: 14.130 degC
dew-point temperature: 10.000 degC
enthalpy: 39486.6 J/kg
```

### Read an error

This program prints the error for a dew-point temperature of 25 degC above the dry bulb of 20 degC.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::calc_from_t_dew_point(20.0, 25.0, 101_325.0) {
        Ok(state) => println!("humidity ratio: {}", state.hum_ratio),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: InconsistentInputs, input: "t_dew_point" }
kind: inconsistent_inputs, input: t_dew_point
```

## C

### Get a result

This program uses 20 degC dry-bulb temperature, 10 degC dew-point temperature and 101325 Pa pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double w, t_wb, rh, p_w, h, v, mu;
    int32_t code = rm_psychro_calc_from_t_dew_point_si(20.0, 10.0, 101325.0,
                                                   &w, &t_wb, &rh, &p_w, &h, &v, &mu);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", w);
    printf("wet-bulb temperature: %.3f degC\n", t_wb);
    printf("relative humidity: %.3f\n", rh);
    printf("enthalpy: %.1f J/kg\n", h);
    return 0;
}
```

```text output
humidity ratio: 0.007630 kg/kg
wet-bulb temperature: 14.130 degC
relative humidity: 0.525
enthalpy: 39486.6 J/kg
```

### Read an error

This program prints the error for a dew-point temperature of 25 degC above the dry bulb of 20 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "t_dew_point", "pressure"};
    double w, t_wb, rh, p_w, h, v, mu;
    int32_t code = rm_psychro_calc_from_t_dew_point_si(20.0, 25.0, 101325.0,
                                                   &w, &t_wb, &rh, &p_w, &h, &v, &mu);
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input >= 0 && input < 3) {
        printf("input: %" PRId32 " (%s)\n", input, inputs[input]);
    }
    return 0;
}
```

```text output
status code: 514
kind: inconsistent_inputs
input: 1 (t_dew_point)
```

## Python

### Get a result

This program uses 20 degC dry-bulb temperature, 10 degC dew-point temperature and 101325 Pa pressure.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_dew_point": 10.0, "pressure": 101325.0}
state = psy.moist_air("calc_from_t_dew_point", "si", inputs)
print(f"humidity ratio: {state.hum_ratio:.6f} kg/kg")
print(f"wet-bulb temperature: {state.t_wet_bulb:.3f} degC")
print(f"dew-point temperature: {state.t_dew_point:.3f} degC")
print(f"enthalpy: {state.moist_air_enthalpy:.1f} J/kg")
```

```text output
humidity ratio: 0.007630 kg/kg
wet-bulb temperature: 14.130 degC
dew-point temperature: 10.000 degC
enthalpy: 39486.6 J/kg
```

### Read an error

This program prints the error for a dew-point temperature of 25 degC above the dry bulb of 20 degC.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_dew_point": 25.0, "pressure": 101325.0}
try:
    psy.moist_air("calc_from_t_dew_point", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: InconsistentInputsError
kind: inconsistent_inputs, input: t_dew_point, status: 514, code: 2
```

## JavaScript

### Get a result

This program uses 20 degC dry-bulb temperature, 10 degC dew-point temperature and 101325 Pa pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const state = psy.call("calc_from_t_dew_point", "si", { t_dry_bulb: 20, t_dew_point: 10, pressure: 101325 });
console.log(`humidity ratio: ${state.hum_ratio.toFixed(6)} kg/kg`);
console.log(`wet-bulb temperature: ${state.t_wet_bulb.toFixed(3)} degC`);
console.log(`dew-point temperature: ${state.t_dew_point.toFixed(3)} degC`);
console.log(`enthalpy: ${state.moist_air_enthalpy.toFixed(1)} J/kg`);
```

```text output
humidity ratio: 0.007630 kg/kg
wet-bulb temperature: 14.130 degC
dew-point temperature: 10.000 degC
enthalpy: 39486.6 J/kg
```

### Read an error

This program prints the error for a dew-point temperature of 25 degC above the dry bulb of 20 degC.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("calc_from_t_dew_point", "si", { t_dry_bulb: 20, t_dew_point: 25, pressure: 101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: inconsistent_inputs, input: t_dew_point, code: 2
```

## Go

### Get a result

This program uses 20 degC dry-bulb temperature, 10 degC dew-point temperature and 101325 Pa pressure.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	state, err := psychro.SI.CalcFromTDewPoint(20, 10, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("humidity ratio: %.6f kg/kg\n", state.HumRatio)
	fmt.Printf("wet-bulb temperature: %.3f degC\n", state.TWetBulb)
	fmt.Printf("dew-point temperature: %.3f degC\n", state.TDewPoint)
	fmt.Printf("enthalpy: %.1f J/kg\n", state.MoistAirEnthalpy)
}
```

```text output
humidity ratio: 0.007630 kg/kg
wet-bulb temperature: 14.130 degC
dew-point temperature: 10.000 degC
enthalpy: 39486.6 J/kg
```

### Read an error

This program prints the error for a dew-point temperature of 25 degC above the dry bulb of 20 degC.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.CalcFromTDewPoint(20, 25, 101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_dew_point` is inconsistent with the other inputs
kind: inconsistent_inputs, input: t_dew_point
```
