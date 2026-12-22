# dry_air_density

The function dry_air_density calculates the mass of dry air per unit volume.
Its inputs are dry-bulb temperature in degC and pressure in Pa.
Its result is the density in kg/m3.

## Rust

### Get a result

This program calculates the density of dry air at 20 degC and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::dry_air_density(20.0, 101_325.0)?;
    println!("density: {value:.6} kg/m3");
    Ok(())
}
```

```text output
density: 1.204152 kg/m3
```

### Read an error

This program gives zero pressure and prints the error details.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::dry_air_density(20.0, 0.0) {
        Ok(value) => println!("density: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "pressure" }
kind: out_of_range, input: pressure
```

### Use f32

This program uses f32 inputs and prints the result.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si32::dry_air_density(20.0, 101_325.0)?;
    println!("density: {value:.6} kg/m3");
    Ok(())
}
```

```text output
density: 1.204152 kg/m3
```

## C

### Get a result

This program calculates the density of dry air at 20 degC and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_dry_air_density_si(20.0, 101325.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("density: %.6f kg/m3\n", value);
    return 0;
}
```

```text output
density: 1.204152 kg/m3
```

### Read an error

This program gives zero pressure and prints the error details.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "pressure"};
    double value;
    int32_t code = rm_psychro_dry_air_density_si(20.0, 0.0, &value);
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
input: 1 (pressure)
```

### Use f32

This program uses f32 inputs and prints the result.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float value;
    int32_t code = rm_psychro_dry_air_density_si_f32(20.0f, 101325.0f, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("density: %.6f kg/m3\n", value);
    return 0;
}
```

```text output
density: 1.204152 kg/m3
```

## Python

### Get a result

This program calculates the density of dry air at 20 degC and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 101325.0}
result = psy.call("dry_air_density", "si", inputs)
print(f"density: {result['dry_air_density']:.6f} kg/m3")
```

```text output
density: 1.204152 kg/m3
```

### Read an error

This program gives zero pressure and prints the error details.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 0.0}
try:
    psy.call("dry_air_density", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: pressure, status: 513, code: 1
function: dry_air_density, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 101325.0}
result = psy.call32("dry_air_density", "si", inputs)
print(f"density: {result['dry_air_density']:.6f} kg/m3")
```

```text output
density: 1.204152 kg/m3
```

## JavaScript

### Get a result

This program calculates the density of dry air at 20 degC and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("dry_air_density", "si", {"t_dry_bulb": 20.0, "pressure": 101325.0});
console.log(`density: ${result.dry_air_density.toFixed(6)} kg/m3`);
```

```text output
density: 1.204152 kg/m3
```

### Read an error

This program gives zero pressure and prints the error details.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("dry_air_density", "si", {"t_dry_bulb": 20.0, "pressure": 0.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: pressure, code: 1
function: dry_air_density, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("dry_air_density", "si", {"t_dry_bulb": 20.0, "pressure": 101325.0});
console.log(`density: ${result.dry_air_density.toFixed(6)} kg/m3`);
```

```text output
density: 1.204152 kg/m3
```

## Go

### Get a result

This program calculates the density of dry air at 20 degC and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.DryAirDensity(20.0, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("density: %.6f kg/m3\n", value)
}
```

```text output
density: 1.204152 kg/m3
```

### Read an error

This program gives zero pressure and prints the error details.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.DryAirDensity(20.0, 0.0)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `pressure` is out of range
kind: out_of_range, input: pressure
```

### Use f32

This program uses f32 inputs and prints the result.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI32.DryAirDensity(20.0, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("density: %.6f kg/m3\n", value)
}
```

```text output
density: 1.204152 kg/m3
```
