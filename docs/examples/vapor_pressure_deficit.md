# vapor_pressure_deficit

The function vapor_pressure_deficit calculates how much drier the air is than saturated air.
Its inputs are the dry-bulb temperature in degC, the humidity ratio in kg/kg and the total pressure in Pa.
Its result is the saturation pressure minus the vapour pressure, in Pa.

## Rust

### Get a result

Calculate the deficit at 25 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let deficit = si::vapor_pressure_deficit(25.0, 0.01, 101325.0)?;
    println!("vapour pressure deficit: {deficit:.2} Pa");
    Ok(())
}
```

```text output
vapour pressure deficit: 1565.83 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::vapor_pressure_deficit(25.0, -0.01, 101325.0) {
        Ok(deficit) => println!("vapour pressure deficit: {deficit:.2} Pa"),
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

## C

### Get a result

Calculate the deficit at 25 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double deficit;
    int32_t code = rm_psychro_vapor_pressure_deficit_si(25.0, 0.01, 101325.0, &deficit);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("vapour pressure deficit: %.2f Pa\n", deficit);
    return 0;
}
```

```text output
vapour pressure deficit: 1565.83 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double deficit;
    int32_t code = rm_psychro_vapor_pressure_deficit_si(25.0, -0.01, 101325.0, &deficit);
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

## Python

### Get a result

Calculate the deficit at 25 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
result = psy.call("vapor_pressure_deficit", "si", inputs)
print(f"vapour pressure deficit: {result['vapor_pressure_deficit']:.2f} Pa")
```

```text output
vapour pressure deficit: 1565.83 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "hum_ratio": -0.01, "pressure": 101325.0}
try:
    psy.call("vapor_pressure_deficit", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 513, code: 1
function: vapor_pressure_deficit, variant: si
```

## JavaScript

### Get a result

Calculate the deficit at 25 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("vapor_pressure_deficit", "si", {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0});
console.log(`vapour pressure deficit: ${result.vapor_pressure_deficit.toFixed(2)} Pa`);
```

```text output
vapour pressure deficit: 1565.83 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("vapor_pressure_deficit", "si", {"t_dry_bulb": 25.0, "hum_ratio": -0.01, "pressure": 101325.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: hum_ratio, code: 1
function: vapor_pressure_deficit, variant: si
```

## Go

### Get a result

Calculate the deficit at 25 degC, a humidity ratio of 0.01 kg/kg and 101325 Pa.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    deficit, err := psychro.SI.VaporPressureDeficit(25.0, 0.01, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("vapour pressure deficit: %.2f Pa\n", deficit)
}
```

```text output
vapour pressure deficit: 1565.83 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```go run
package main

import (
    "errors"
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    _, err := psychro.SI.VaporPressureDeficit(25.0, -0.01, 101325.0)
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
