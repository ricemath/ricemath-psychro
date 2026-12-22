# moist_air_enthalpy

The function moist_air_enthalpy calculates the enthalpy of moist air.
Its inputs are the dry-bulb temperature in degC and the humidity ratio in kg/kg.
Its result is the enthalpy for each mass of dry air, in J/kg.

## Rust

### Get a result

This program calculates the enthalpy of air at 20 degC and a humidity ratio of 0.01 kg/kg.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::moist_air_enthalpy(20.0, 0.01)?;
    println!("enthalpy: {value:.1} J/kg");
    Ok(())
}
```

```text output
enthalpy: 45502.0 J/kg
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the error and the input it names.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::moist_air_enthalpy(20.0, -0.01) {
        Ok(value) => println!("enthalpy: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "hum_ratio" }
kind: out_of_range, input: hum_ratio
```

### Use f32

This program makes the same calculation with f32 numbers.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si32::moist_air_enthalpy(20.0_f32, 0.01_f32)?;
    println!("enthalpy: {value:.1} J/kg");
    Ok(())
}
```

```text output
enthalpy: 45502.0 J/kg
```

## C

### Get a result

This program calculates the enthalpy of air at 20 degC and a humidity ratio of 0.01 kg/kg.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double result;
    int32_t code = rm_psychro_moist_air_enthalpy_si(20.0, 0.01, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("enthalpy: %.1f J/kg\n", (double)result);
    return 0;
}
```

```text output
enthalpy: 45502.0 J/kg
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio"};
    double result;
    int32_t code = rm_psychro_moist_air_enthalpy_si(20.0, -0.01, &result);
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input >= 0 && input < 2) {
        printf("input: %" PRId32 " (%s)\n", input, inputs[input]);
    }
    return 0;
}
```

```text output
status code: 513
kind: out_of_range
input: 1 (hum_ratio)
```

### Use f32

This program makes the same calculation with f32 numbers.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float result;
    int32_t code = rm_psychro_moist_air_enthalpy_si_f32(20.0f, 0.01f, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("enthalpy: %.1f J/kg\n", (double)result);
    return 0;
}
```

```text output
enthalpy: 45502.0 J/kg
```

## Python

### Get a result

This program calculates the enthalpy of air at 20 degC and a humidity ratio of 0.01 kg/kg.

```python run
import pyrmathpsychro as psy

result = psy.call("moist_air_enthalpy", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.01})
print(f"enthalpy: {result['moist_air_enthalpy']:.1f} J/kg")
```

```text output
enthalpy: 45502.0 J/kg
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("moist_air_enthalpy", "si", {"t_dry_bulb": 20.0, "hum_ratio": -0.01})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 513, code: 1
```

### Use f32

This program makes the same calculation with f32 numbers.

```python run
import pyrmathpsychro as psy

result = psy.call32("moist_air_enthalpy", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.01})
print(f"enthalpy: {result['moist_air_enthalpy']:.1f} J/kg")
```

```text output
enthalpy: 45502.0 J/kg
```

## JavaScript

### Get a result

This program calculates the enthalpy of air at 20 degC and a humidity ratio of 0.01 kg/kg.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("moist_air_enthalpy", "si", { t_dry_bulb: 20, hum_ratio: 0.01 });
console.log(`enthalpy: ${result.moist_air_enthalpy.toFixed(1)} J/kg`);
```

```text output
enthalpy: 45502.0 J/kg
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("moist_air_enthalpy", "si", { t_dry_bulb: 20, hum_ratio: -0.01 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: hum_ratio, code: 1
```

### Use f32

This program makes the same calculation with f32 numbers.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("moist_air_enthalpy", "si", { t_dry_bulb: 20, hum_ratio: 0.01 });
console.log(`enthalpy: ${result.moist_air_enthalpy.toFixed(1)} J/kg`);
```

```text output
enthalpy: 45502.0 J/kg
```

## Go

### Get a result

This program calculates the enthalpy of air at 20 degC and a humidity ratio of 0.01 kg/kg.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.MoistAirEnthalpy(20, 0.01)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("enthalpy: %.1f J/kg\n", value)
}
```

```text output
enthalpy: 45502.0 J/kg
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.MoistAirEnthalpy(20, -0.01)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `hum_ratio` is out of range
kind: out_of_range, input: hum_ratio
```

### Use f32

This program makes the same calculation with f32 numbers.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI32.MoistAirEnthalpy(float32(20), float32(0.01))
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("enthalpy: %.1f J/kg\n", value)
}
```

```text output
enthalpy: 45502.0 J/kg
```
