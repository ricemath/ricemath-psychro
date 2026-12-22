# dry_air_enthalpy

The function dry_air_enthalpy calculates the enthalpy of dry air.
Its input is the dry-bulb temperature in degC.
Its result is the enthalpy in J/kg, with zero enthalpy at 0 degC.

## Rust

### Get a result

This program calculates the enthalpy at 20 degC.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let result = si::dry_air_enthalpy(20.0)?;
    println!("enthalpy: {result:.1} J/kg");
    Ok(())
}
```

```text output
enthalpy: 20120.0 J/kg
```

### Read an error

This program gives NaN as the dry-bulb temperature.

```rust run
use ricemath_psychro::si;

fn main() {
    let result = si::dry_air_enthalpy(f64::NAN);
    println!("{result:?}");
    let e = result.expect_err("invalid input must fail");
    println!("kind: {}, input: {}", e.kind(), e.input());
}
```

```text output
Err(Error { kind: NonFinite, input: "t_dry_bulb" })
kind: non_finite, input: t_dry_bulb
```

### Use f32

This program uses f32 inputs to calculate the result.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let result = si32::dry_air_enthalpy(20.0_f32)?;
    println!("enthalpy: {result:.1} J/kg");
    Ok(())
}
```

```text output
enthalpy: 20120.0 J/kg
```

## C

### Get a result

This program calculates the enthalpy at 20 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double result;
    int32_t code = rm_psychro_dry_air_enthalpy_si(20.0, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("enthalpy: %.1f J/kg\n", result);
    return 0;
}
```

```text output
enthalpy: 20120.0 J/kg
```

### Read an error

This program gives NaN as the dry-bulb temperature.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb"};
    double result;
    int32_t code = rm_psychro_dry_air_enthalpy_si(NAN, &result);
    if (code == 0) return 1;
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input < 0 || input >= 1) return 1;
    printf("input: %s\n", inputs[input]);
    return 0;
}
```

```text output
status code: 260
kind: non_finite
input: t_dry_bulb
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
    int32_t code = rm_psychro_dry_air_enthalpy_si_f32(20.0f, &result);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("enthalpy: %.1f J/kg\n", result);
    return 0;
}
```

```text output
enthalpy: 20120.0 J/kg
```

## Python

### Get a result

This program calculates the enthalpy at 20 degC.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0}
result = psy.call("dry_air_enthalpy", "si", inputs)["dry_air_enthalpy"]
print(f"enthalpy: {result:.1f} J/kg")
```

```text output
enthalpy: 20120.0 J/kg
```

### Read an error

This program gives NaN as the dry-bulb temperature.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": float("nan")}
try:
    psy.call("dry_air_enthalpy", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
else:
    raise AssertionError("invalid input must fail")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_dry_bulb, status: 260, code: 4
function: dry_air_enthalpy, variant: si
```

### Use f32

This program uses f32 inputs to calculate the result.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0}
result = psy.call32("dry_air_enthalpy", "si", inputs)["dry_air_enthalpy"]
print(f"enthalpy: {result:.1f} J/kg")
```

```text output
enthalpy: 20120.0 J/kg
```

## JavaScript

### Get a result

This program calculates the enthalpy at 20 degC.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("dry_air_enthalpy", "si", { t_dry_bulb: 20 }).dry_air_enthalpy;
console.log(`enthalpy: ${result.toFixed(1)} J/kg`);
```

```text output
enthalpy: 20120.0 J/kg
```

### Read an error

This program gives NaN as the dry-bulb temperature.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("dry_air_enthalpy", "si", { t_dry_bulb: NaN });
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
kind: non_finite, input: t_dry_bulb, code: 4
function: dry_air_enthalpy, variant: si
```

### Use f32

This program uses f32 inputs to calculate the result.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("dry_air_enthalpy", "si", { t_dry_bulb: 20 }).dry_air_enthalpy;
console.log(`enthalpy: ${result.toFixed(1)} J/kg`);
```

```text output
enthalpy: 20120.0 J/kg
```

## Go

### Get a result

This program calculates the enthalpy at 20 degC.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	result, err := psychro.SI.DryAirEnthalpy(20)
	if err != nil {
		panic(err)
	}
	fmt.Printf("enthalpy: %.1f J/kg\n", result)
}
```

```text output
enthalpy: 20120.0 J/kg
```

### Read an error

This program gives NaN as the dry-bulb temperature.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.DryAirEnthalpy(math.NaN())
	var e *psychro.Error
	if !errors.As(err, &e) {
		panic("expected a psychro error")
	}
	fmt.Println("error:", e)
	fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
}
```

```text output
error: input `t_dry_bulb` is not a finite number
kind: non_finite, input: t_dry_bulb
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
	result, err := psychro.SI32.DryAirEnthalpy(float32(20))
	if err != nil {
		panic(err)
	}
	fmt.Printf("enthalpy: %.1f J/kg\n", result)
}
```

```text output
enthalpy: 20120.0 J/kg
```
