# hum_ratio_from_vap_pres

The function hum_ratio_from_vap_pres calculates the humidity ratio of moist air.
Its inputs are the vapour pressure and the total pressure in Pa.
Its result is the mass of water per mass of dry air in kg/kg.

## Rust

### Get a result

Calculate the humidity ratio with 1500 Pa vapour pressure and 101325 Pa total pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si::hum_ratio_from_vap_pres(1500.0, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.009346 kg/kg
```

### Read an error

Read the error for a negative vapour pressure of -1500 Pa.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::hum_ratio_from_vap_pres(-1500.0, 101325.0) {
        Ok(ratio) => println!("humidity ratio: {ratio:.6} kg/kg"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "vap_pres" }
kind: out_of_range, input: vap_pres
```

### Use f32

Calculate the same humidity ratio with f32 inputs and output.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si32::hum_ratio_from_vap_pres(1500.0, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.009346 kg/kg
```

## C

### Get a result

Calculate the humidity ratio with 1500 Pa vapour pressure and 101325 Pa total pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double ratio;
    int32_t code = rm_psychro_hum_ratio_from_vap_pres_si(1500.0, 101325.0, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", (double)ratio);
    return 0;
}
```

```text output
humidity ratio: 0.009346 kg/kg
```

### Read an error

Read the error for a negative vapour pressure of -1500 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"vap_pres", "pressure"};
    double ratio;
    int32_t code = rm_psychro_hum_ratio_from_vap_pres_si(-1500.0, 101325.0, &ratio);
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
status code: 257
kind: out_of_range
input: 0 (vap_pres)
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
    int32_t code = rm_psychro_hum_ratio_from_vap_pres_si_f32(1500.0f, 101325.0f, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", (double)ratio);
    return 0;
}
```

```text output
humidity ratio: 0.009346 kg/kg
```

## Python

### Get a result

Calculate the humidity ratio with 1500 Pa vapour pressure and 101325 Pa total pressure.

```python run
import pyrmathpsychro as psy

inputs = {"vap_pres": 1500.0, "pressure": 101325.0}
result = psy.call("hum_ratio_from_vap_pres", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.009346 kg/kg
```

### Read an error

Read the error for a negative vapour pressure of -1500 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"vap_pres": -1500.0, "pressure": 101325.0}
try:
    psy.call("hum_ratio_from_vap_pres", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: vap_pres, status: 257, code: 1
function: hum_ratio_from_vap_pres, variant: si
```

### Use f32

Calculate the same humidity ratio with call32 for single precision.

```python run
import pyrmathpsychro as psy

inputs = {"vap_pres": 1500.0, "pressure": 101325.0}
result = psy.call32("hum_ratio_from_vap_pres", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.009346 kg/kg
```

## JavaScript

### Get a result

Calculate the humidity ratio with 1500 Pa vapour pressure and 101325 Pa total pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("hum_ratio_from_vap_pres", "si", {"vap_pres": 1500.0, "pressure": 101325.0});
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.009346 kg/kg
```

### Read an error

Read the error for a negative vapour pressure of -1500 Pa.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("hum_ratio_from_vap_pres", "si", {"vap_pres": -1500.0, "pressure": 101325.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: vap_pres, code: 1
function: hum_ratio_from_vap_pres, variant: si
```

### Use f32

Calculate the same humidity ratio with call32 for single precision.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("hum_ratio_from_vap_pres", "si", {"vap_pres": 1500.0, "pressure": 101325.0});
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.009346 kg/kg
```

## Go

### Get a result

Calculate the humidity ratio with 1500 Pa vapour pressure and 101325 Pa total pressure.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    ratio, err := psychro.SI.HumRatioFromVapPres(1500.0, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.009346 kg/kg
```

### Read an error

Read the error for a negative vapour pressure of -1500 Pa.

```go run
package main

import (
    "errors"
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    _, err := psychro.SI.HumRatioFromVapPres(-1500.0, 101325.0)
    var e *psychro.Error
    if errors.As(err, &e) {
        fmt.Println("error:", e)
        fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
    }
}
```

```text output
error: input `vap_pres` is out of range
kind: out_of_range, input: vap_pres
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
    ratio, err := psychro.SI32.HumRatioFromVapPres(1500.0, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.009346 kg/kg
```
