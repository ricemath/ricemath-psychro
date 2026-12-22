# t_dew_point_from_t_wet_bulb

This function calculates dew-point temperature from dry-bulb and wet-bulb temperatures and total pressure.
Its temperature inputs use degC, and its pressure input uses Pa.
The result is the dew-point temperature in degC.

## Rust

### Get a result

This program uses 20 degC dry-bulb temperature, 15 degC wet-bulb temperature and 101325 Pa pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let dew_point = si::t_dew_point_from_t_wet_bulb(20.0, 15.0, 101325.0);
    println!("dew-point temperature: {:.3} degC", dew_point?);
    Ok(())
}
```

```text output
dew-point temperature: 11.733 degC
```

### Read an error

This program sets the wet-bulb temperature above the dry-bulb temperature.

```rust run
use ricemath_psychro::si;

fn main() {
    let result = si::t_dew_point_from_t_wet_bulb(20.0, 25.0, 101325.0);
    println!("{result:?}");
    if let Err(e) = result {
        println!("kind: {}, input: {}", e.kind(), e.input());
    }
}
```

```text output
Err(Error { kind: InconsistentInputs, input: "t_wet_bulb" })
kind: inconsistent_inputs, input: t_wet_bulb
```

### Use f32

This program uses the same inputs with the f32 form.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let dew_point = si32::t_dew_point_from_t_wet_bulb(20.0, 15.0, 101325.0);
    println!("dew-point temperature: {:.3} degC", dew_point?);
    Ok(())
}
```

```text output
dew-point temperature: 11.733 degC
```

## C

### Get a result

This program uses 20 degC dry-bulb temperature, 15 degC wet-bulb temperature and 101325 Pa pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double dew_point;
    int32_t code = rm_psychro_t_dew_point_from_t_wet_bulb_si(20.0, 15.0, 101325.0, &dew_point);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", dew_point);
    return 0;
}
```

```text output
dew-point temperature: 11.733 degC
```

### Read an error

This program sets the wet-bulb temperature above the dry-bulb temperature.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "t_wet_bulb", "pressure"};
    double dew_point;
    int32_t code = rm_psychro_t_dew_point_from_t_wet_bulb_si(20.0, 25.0, 101325.0, &dew_point);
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
input: 1 (t_wet_bulb)
```

### Use f32

This program uses the same inputs with the f32 form.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float dew_point;
    int32_t code = rm_psychro_t_dew_point_from_t_wet_bulb_si_f32(20.0f, 15.0f, 101325.0f, &dew_point);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", dew_point);
    return 0;
}
```

```text output
dew-point temperature: 11.733 degC
```

## Python

### Get a result

This program uses 20 degC dry-bulb temperature, 15 degC wet-bulb temperature and 101325 Pa pressure.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_wet_bulb": 15.0, "pressure": 101325.0}
result = psy.call("t_dew_point_from_t_wet_bulb", "si", inputs)
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 11.733 degC
```

### Read an error

This program sets the wet-bulb temperature above the dry-bulb temperature.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_wet_bulb": 25.0, "pressure": 101325.0}
try:
    psy.call("t_dew_point_from_t_wet_bulb", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: InconsistentInputsError
kind: inconsistent_inputs, input: t_wet_bulb, status: 514, code: 2
function: t_dew_point_from_t_wet_bulb, variant: si
```

### Use f32

This program uses the same inputs with the f32 form.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_wet_bulb": 15.0, "pressure": 101325.0}
result = psy.call32("t_dew_point_from_t_wet_bulb", "si", inputs)
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 11.733 degC
```

## JavaScript

### Get a result

This program uses 20 degC dry-bulb temperature, 15 degC wet-bulb temperature and 101325 Pa pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_dew_point_from_t_wet_bulb", "si", {"t_dry_bulb": 20.0, "t_wet_bulb": 15.0, "pressure": 101325.0});
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 11.733 degC
```

### Read an error

This program sets the wet-bulb temperature above the dry-bulb temperature.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dew_point_from_t_wet_bulb", "si", {"t_dry_bulb": 20.0, "t_wet_bulb": 25.0, "pressure": 101325.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: inconsistent_inputs, input: t_wet_bulb, code: 2
function: t_dew_point_from_t_wet_bulb, variant: si
```

### Use f32

This program uses the same inputs with the f32 form.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_dew_point_from_t_wet_bulb", "si", {"t_dry_bulb": 20.0, "t_wet_bulb": 15.0, "pressure": 101325.0});
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 11.733 degC
```

## Go

### Get a result

This program uses 20 degC dry-bulb temperature, 15 degC wet-bulb temperature and 101325 Pa pressure.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	dewPoint, err := psychro.SI.TDewPointFromTWetBulb(20.0, 15.0, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", dewPoint)
}
```

```text output
dew-point temperature: 11.733 degC
```

### Read an error

This program sets the wet-bulb temperature above the dry-bulb temperature.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDewPointFromTWetBulb(20.0, 25.0, 101325.0)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_wet_bulb` is inconsistent with the other inputs
kind: inconsistent_inputs, input: t_wet_bulb
```

### Use f32

This program uses the same inputs with the f32 form.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	dewPoint, err := psychro.SI32.TDewPointFromTWetBulb(20.0, 15.0, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", dewPoint)
}
```

```text output
dew-point temperature: 11.733 degC
```
