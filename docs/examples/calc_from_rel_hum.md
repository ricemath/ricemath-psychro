# calc_from_rel_hum

The function calc_from_rel_hum calculates the state of moist air from the relative humidity.
Its inputs are the dry-bulb temperature in degC, the relative humidity as a fraction from 0 to 1, and the pressure in Pa.
Its result is the humidity ratio, the wet-bulb and dew-point temperatures, the vapour pressure, the enthalpy, the specific volume and the degree of saturation.

## Rust

### Get a result

This program calculates the state of air at 20 degC, 0.5 relative humidity and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let state = si::calc_from_rel_hum(20.0, 0.5, 101_325.0)?;
    println!("humidity ratio: {:.6} kg/kg", state.hum_ratio);
    println!("wet-bulb temperature: {:.3} degC", state.t_wet_bulb);
    println!("dew-point temperature: {:.3} degC", state.t_dew_point);
    println!("enthalpy: {:.1} J/kg", state.moist_air_enthalpy);
    Ok(())
}
```

```text output
humidity ratio: 0.007262 kg/kg
wet-bulb temperature: 13.784 degC
dew-point temperature: 9.272 degC
enthalpy: 38551.7 J/kg
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::calc_from_rel_hum(20.0, 50.0, 101_325.0) {
        Ok(state) => println!("humidity ratio: {}", state.hum_ratio),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "rel_hum" }
kind: out_of_range, input: rel_hum
```

## C

### Get a result

This program calculates the state of air at 20 degC, 0.5 relative humidity and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double w, t_wb, t_dp, p_w, h, v, mu;
    int32_t code = rm_psychro_calc_from_rel_hum_si(20.0, 0.5, 101325.0,
                                                   &w, &t_wb, &t_dp, &p_w, &h, &v, &mu);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", w);
    printf("wet-bulb temperature: %.3f degC\n", t_wb);
    printf("dew-point temperature: %.3f degC\n", t_dp);
    printf("enthalpy: %.1f J/kg\n", h);
    return 0;
}
```

```text output
humidity ratio: 0.007262 kg/kg
wet-bulb temperature: 13.784 degC
dew-point temperature: 9.272 degC
enthalpy: 38551.7 J/kg
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "rel_hum", "pressure"};
    double w, t_wb, t_dp, p_w, h, v, mu;
    int32_t code = rm_psychro_calc_from_rel_hum_si(20.0, 50.0, 101325.0,
                                                   &w, &t_wb, &t_dp, &p_w, &h, &v, &mu);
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
status code: 513
kind: out_of_range
input: 1 (rel_hum)
```

## Python

### Get a result

This program calculates the state of air at 20 degC, 0.5 relative humidity and 101325 Pa.

```python run
import ricemath_psychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 0.5, "pressure": 101325.0}
state = psy.moist_air("calc_from_rel_hum", "si", inputs)
print(f"humidity ratio: {state.hum_ratio:.6f} kg/kg")
print(f"wet-bulb temperature: {state.t_wet_bulb:.3f} degC")
print(f"dew-point temperature: {state.t_dew_point:.3f} degC")
print(f"enthalpy: {state.moist_air_enthalpy:.1f} J/kg")
```

```text output
humidity ratio: 0.007262 kg/kg
wet-bulb temperature: 13.784 degC
dew-point temperature: 9.272 degC
enthalpy: 38551.7 J/kg
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the exception and its fields.

```python run
import ricemath_psychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 50.0, "pressure": 101325.0}
try:
    psy.moist_air("calc_from_rel_hum", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: rel_hum, status: 513, code: 1
```

## JavaScript

### Get a result

This program calculates the state of air at 20 degC, 0.5 relative humidity and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const state = psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 20, rel_hum: 0.5, pressure: 101325 });
console.log(`humidity ratio: ${state.hum_ratio.toFixed(6)} kg/kg`);
console.log(`wet-bulb temperature: ${state.t_wet_bulb.toFixed(3)} degC`);
console.log(`dew-point temperature: ${state.t_dew_point.toFixed(3)} degC`);
console.log(`enthalpy: ${state.moist_air_enthalpy.toFixed(1)} J/kg`);
```

```text output
humidity ratio: 0.007262 kg/kg
wet-bulb temperature: 13.784 degC
dew-point temperature: 9.272 degC
enthalpy: 38551.7 J/kg
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("calc_from_rel_hum", "si", { t_dry_bulb: 20, rel_hum: 50, pressure: 101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: rel_hum, code: 1
```

## Go

### Get a result

This program calculates the state of air at 20 degC, 0.5 relative humidity and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "github.com/ricemath/ricemath-psychro-rust/go"
)

func main() {
	state, err := psychro.SI.CalcFromRelHum(20, 0.5, 101325)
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
humidity ratio: 0.007262 kg/kg
wet-bulb temperature: 13.784 degC
dew-point temperature: 9.272 degC
enthalpy: 38551.7 J/kg
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "github.com/ricemath/ricemath-psychro-rust/go"
)

func main() {
	_, err := psychro.SI.CalcFromRelHum(20, 50, 101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `rel_hum` is out of range
kind: out_of_range, input: rel_hum
```
