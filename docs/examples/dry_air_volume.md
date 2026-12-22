# dry_air_volume

The function dry_air_volume calculates the specific volume of dry air.
Its inputs are the dry-bulb temperature in degC and the pressure in Pa.
Its result is the volume per unit mass in m3/kg.

## Rust

### Get a result

This program calculates the specific volume at 20 degC and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let result = si::dry_air_volume(20.0, 101_325.0)?;
    println!("specific volume: {result:.6} m3/kg");
    Ok(())
}
```

```text output
specific volume: 0.830460 m3/kg
```

### Read an error

This program gives a pressure of 0 Pa.

```rust run
use ricemath_psychro::si;

fn main() {
    let result = si::dry_air_volume(20.0, 0.0);
    println!("{result:?}");
    let e = result.expect_err("invalid input must fail");
    println!("kind: {}, input: {}", e.kind(), e.input());
}
```

```text output
Err(Error { kind: OutOfRange, input: "pressure" })
kind: out_of_range, input: pressure
```

### Use f32

This program uses f32 inputs to calculate the result.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let result = si32::dry_air_volume(20.0_f32, 101_325.0_f32)?;
    println!("specific volume: {result:.6} m3/kg");
    Ok(())
}
```

```text output
specific volume: 0.830460 m3/kg
```

## C

### Get a result

This program calculates the specific volume at 20 degC and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double result;
    int32_t code = rm_psychro_dry_air_volume_si(20.0, 101325.0, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("specific volume: %.6f m3/kg\n", result);
    return 0;
}
```

```text output
specific volume: 0.830460 m3/kg
```

### Read an error

This program gives a pressure of 0 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "pressure"};
    double result;
    int32_t code = rm_psychro_dry_air_volume_si(20.0, 0.0, &result);
    if (code == 0) return 1;
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input < 0 || input >= 2) return 1;
    printf("input: %s\n", inputs[input]);
    return 0;
}
```

```text output
status code: 513
kind: out_of_range
input: pressure
```

### Use f32

This program uses f32 inputs to calculate the result.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float result;
    int32_t code = rm_psychro_dry_air_volume_si_f32(20.0f, 101325.0f, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("specific volume: %.6f m3/kg\n", result);
    return 0;
}
```

```text output
specific volume: 0.830460 m3/kg
```

## Python

### Get a result

This program calculates the specific volume at 20 degC and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 101325.0}
result = psy.call("dry_air_volume", "si", inputs)["dry_air_volume"]
print(f"specific volume: {result:.6f} m3/kg")
```

```text output
specific volume: 0.830460 m3/kg
```

### Read an error

This program gives a pressure of 0 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 0.0}
try:
    psy.call("dry_air_volume", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
else:
    raise AssertionError("invalid input must fail")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: pressure, status: 513, code: 1
function: dry_air_volume, variant: si
```

### Use f32

This program uses f32 inputs to calculate the result.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "pressure": 101325.0}
result = psy.call32("dry_air_volume", "si", inputs)["dry_air_volume"]
print(f"specific volume: {result:.6f} m3/kg")
```

```text output
specific volume: 0.830460 m3/kg
```

## JavaScript

### Get a result

This program calculates the specific volume at 20 degC and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("dry_air_volume", "si", { t_dry_bulb: 20, pressure: 101325 }).dry_air_volume;
console.log(`specific volume: ${result.toFixed(6)} m3/kg`);
```

```text output
specific volume: 0.830460 m3/kg
```

### Read an error

This program gives a pressure of 0 Pa.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("dry_air_volume", "si", { t_dry_bulb: 20, pressure: 0 });
  throw new Error("invalid input must fail");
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
function: dry_air_volume, variant: si
```

### Use f32

This program uses f32 inputs to calculate the result.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("dry_air_volume", "si", { t_dry_bulb: 20, pressure: 101325 }).dry_air_volume;
console.log(`specific volume: ${result.toFixed(6)} m3/kg`);
```

```text output
specific volume: 0.830460 m3/kg
```

## Go

### Get a result

This program calculates the specific volume at 20 degC and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	result, err := psychro.SI.DryAirVolume(20, 101325)
	if err != nil {
		panic(err)
	}
	fmt.Printf("specific volume: %.6f m3/kg\n", result)
}
```

```text output
specific volume: 0.830460 m3/kg
```

### Read an error

This program gives a pressure of 0 Pa.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.DryAirVolume(20, 0)
	var e *psychro.Error
	if !errors.As(err, &e) {
		panic("expected a psychro error")
	}
	fmt.Println("error:", e)
	fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
}
```

```text output
error: input `pressure` is out of range
kind: out_of_range, input: pressure
```

### Use f32

This program uses f32 inputs to calculate the result.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	result, err := psychro.SI32.DryAirVolume(float32(20), float32(101325))
	if err != nil {
		panic(err)
	}
	fmt.Printf("specific volume: %.6f m3/kg\n", result)
}
```

```text output
specific volume: 0.830460 m3/kg
```
