# hum_ratio_from_t_wet_bulb

The function hum_ratio_from_t_wet_bulb calculates the humidity ratio of moist air.
Its inputs are the dry-bulb and wet-bulb temperatures in degC and the total pressure in Pa.
Its result is the mass of water per mass of dry air in kg/kg.

## Rust

### Get a result

Calculate the humidity ratio at 25 degC dry bulb, 18 degC wet bulb and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si::hum_ratio_from_t_wet_bulb(25.0, 18.0, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.010018 kg/kg
```

### Read an error

Read the error for a wet-bulb temperature of 30 degC above the dry-bulb temperature of 25 degC.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::hum_ratio_from_t_wet_bulb(25.0, 30.0, 101325.0) {
        Ok(ratio) => println!("humidity ratio: {ratio:.6} kg/kg"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: InconsistentInputs, input: "t_wet_bulb" }
kind: inconsistent_inputs, input: t_wet_bulb
```

### Use f32

Calculate the same humidity ratio with f32 inputs and output.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si32::hum_ratio_from_t_wet_bulb(25.0, 18.0, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.010018 kg/kg
```

## C

### Get a result

Calculate the humidity ratio at 25 degC dry bulb, 18 degC wet bulb and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double ratio;
    int32_t code = rm_psychro_hum_ratio_from_t_wet_bulb_si(25.0, 18.0, 101325.0, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", (double)ratio);
    return 0;
}
```

```text output
humidity ratio: 0.010018 kg/kg
```

### Read an error

Read the error for a wet-bulb temperature of 30 degC above the dry-bulb temperature of 25 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "t_wet_bulb", "pressure"};
    double ratio;
    int32_t code = rm_psychro_hum_ratio_from_t_wet_bulb_si(25.0, 30.0, 101325.0, &ratio);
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

Calculate the same humidity ratio with float inputs and output.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float ratio;
    int32_t code = rm_psychro_hum_ratio_from_t_wet_bulb_si_f32(25.0f, 18.0f, 101325.0f, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", (double)ratio);
    return 0;
}
```

```text output
humidity ratio: 0.010018 kg/kg
```

## Python

### Get a result

Calculate the humidity ratio at 25 degC dry bulb, 18 degC wet bulb and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
result = psy.call("hum_ratio_from_t_wet_bulb", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.010018 kg/kg
```

### Read an error

Read the error for a wet-bulb temperature of 30 degC above the dry-bulb temperature of 25 degC.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "t_wet_bulb": 30.0, "pressure": 101325.0}
try:
    psy.call("hum_ratio_from_t_wet_bulb", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: InconsistentInputsError
kind: inconsistent_inputs, input: t_wet_bulb, status: 514, code: 2
function: hum_ratio_from_t_wet_bulb, variant: si
```

### Use f32

Calculate the same humidity ratio with call32 for single precision.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0}
result = psy.call32("hum_ratio_from_t_wet_bulb", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.010018 kg/kg
```

## JavaScript

### Get a result

Calculate the humidity ratio at 25 degC dry bulb, 18 degC wet bulb and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("hum_ratio_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0});
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.010018 kg/kg
```

### Read an error

Read the error for a wet-bulb temperature of 30 degC above the dry-bulb temperature of 25 degC.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("hum_ratio_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 30.0, "pressure": 101325.0});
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
function: hum_ratio_from_t_wet_bulb, variant: si
```

### Use f32

Calculate the same humidity ratio with call32 for single precision.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("hum_ratio_from_t_wet_bulb", "si", {"t_dry_bulb": 25.0, "t_wet_bulb": 18.0, "pressure": 101325.0});
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.010018 kg/kg
```

## Go

### Get a result

Calculate the humidity ratio at 25 degC dry bulb, 18 degC wet bulb and 101325 Pa.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    ratio, err := psychro.SI.HumRatioFromTWetBulb(25.0, 18.0, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.010018 kg/kg
```

### Read an error

Read the error for a wet-bulb temperature of 30 degC above the dry-bulb temperature of 25 degC.

```go run
package main

import (
    "errors"
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    _, err := psychro.SI.HumRatioFromTWetBulb(25.0, 30.0, 101325.0)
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

Calculate the same humidity ratio with SI32 for float32 inputs and output.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    ratio, err := psychro.SI32.HumRatioFromTWetBulb(25.0, 18.0, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.010018 kg/kg
```
