# moist_air_density

The function moist_air_density calculates the density of moist air.
Its inputs are the dry-bulb temperature in degC, the humidity ratio in kg/kg and the pressure in Pa.
Its result is the mass of moist air for each volume, in kg/m3.

## Rust

### Get a result

This program calculates the density of air at 20 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::moist_air_density(20.0, 0.01, 101_325.0)?;
    println!("density: {value:.4} kg/m3");
    Ok(())
}
```

```text output
density: 1.1969 kg/m3
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the error and the input it names.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::moist_air_density(20.0, -0.01, 101_325.0) {
        Ok(value) => println!("density: {value}"),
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
    let value = si32::moist_air_density(20.0_f32, 0.01_f32, 101325.0_f32)?;
    println!("density: {value:.4} kg/m3");
    Ok(())
}
```

```text output
density: 1.1969 kg/m3
```

## C

### Get a result

This program calculates the density of air at 20 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double result;
    int32_t code = rm_psychro_moist_air_density_si(20.0, 0.01, 101325.0, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("density: %.4f kg/m3\n", (double)result);
    return 0;
}
```

```text output
density: 1.1969 kg/m3
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double result;
    int32_t code = rm_psychro_moist_air_density_si(20.0, -0.01, 101325.0, &result);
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
    int32_t code = rm_psychro_moist_air_density_si_f32(20.0f, 0.01f, 101325.0f, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("density: %.4f kg/m3\n", (double)result);
    return 0;
}
```

```text output
density: 1.1969 kg/m3
```

## Python

### Get a result

This program calculates the density of air at 20 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```python run
import pyrmathpsychro as psy

result = psy.call("moist_air_density", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.01, "pressure": 101325.0})
print(f"density: {result['moist_air_density']:.4f} kg/m3")
```

```text output
density: 1.1969 kg/m3
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("moist_air_density", "si", {"t_dry_bulb": 20.0, "hum_ratio": -0.01, "pressure": 101325.0})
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

result = psy.call32("moist_air_density", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.01, "pressure": 101325.0})
print(f"density: {result['moist_air_density']:.4f} kg/m3")
```

```text output
density: 1.1969 kg/m3
```

## JavaScript

### Get a result

This program calculates the density of air at 20 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("moist_air_density", "si", { t_dry_bulb: 20, hum_ratio: 0.01, pressure: 101325 });
console.log(`density: ${result.moist_air_density.toFixed(4)} kg/m3`);
```

```text output
density: 1.1969 kg/m3
```

### Read an error

This program gives a negative humidity ratio of -0.01 kg/kg, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("moist_air_density", "si", { t_dry_bulb: 20, hum_ratio: -0.01, pressure: 101325 });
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
const result = psy.call32("moist_air_density", "si", { t_dry_bulb: 20, hum_ratio: 0.01, pressure: 101325 });
console.log(`density: ${result.moist_air_density.toFixed(4)} kg/m3`);
```

```text output
density: 1.1969 kg/m3
```

## Go

### Get a result

This program calculates the density of air at 20 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.MoistAirDensity(20, 0.01, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("density: %.4f kg/m3\n", value)
}
```

```text output
density: 1.1969 kg/m3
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
	_, err := psychro.SI.MoistAirDensity(20, -0.01, 101325)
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
	value, err := psychro.SI32.MoistAirDensity(float32(20), float32(0.01), float32(101325))
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("density: %.4f kg/m3\n", value)
}
```

```text output
density: 1.1969 kg/m3
```
