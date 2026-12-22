# vap_pres_from_hum_ratio

The function vap_pres_from_hum_ratio calculates the partial pressure of water vapour in moist air.
Its inputs are the humidity ratio in kg/kg and the total pressure in Pa.
Its result is the vapour pressure in Pa.

## Rust

### Get a result

Calculate the vapour pressure with a humidity ratio of 0.009 kg/kg and 101325 Pa total pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let vap_pres = si::vap_pres_from_hum_ratio(0.009, 101325.0)?;
    println!("vapour pressure: {vap_pres:.1} Pa");
    Ok(())
}
```

```text output
vapour pressure: 1445.4 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::vap_pres_from_hum_ratio(-0.01, 101325.0) {
        Ok(vap_pres) => println!("vapour pressure: {vap_pres:.1} Pa"),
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

Calculate the vapour pressure with a humidity ratio of 0.009 kg/kg and 101325 Pa total pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_hum_ratio_si(0.009, 101325.0, &vap_pres);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("vapour pressure: %.1f Pa\n", vap_pres);
    return 0;
}
```

```text output
vapour pressure: 1445.4 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"hum_ratio", "pressure"};
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_hum_ratio_si(-0.01, 101325.0, &vap_pres);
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
input: 0 (hum_ratio)
```

## Python

### Get a result

Calculate the vapour pressure with a humidity ratio of 0.009 kg/kg and 101325 Pa total pressure.

```python run
import pyrmathpsychro as psy

inputs = {"hum_ratio": 0.009, "pressure": 101325.0}
result = psy.call("vap_pres_from_hum_ratio", "si", inputs)
print(f"vapour pressure: {result['vap_pres']:.1f} Pa")
```

```text output
vapour pressure: 1445.4 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```python run
import pyrmathpsychro as psy

inputs = {"hum_ratio": -0.01, "pressure": 101325.0}
try:
    psy.call("vap_pres_from_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 257, code: 1
function: vap_pres_from_hum_ratio, variant: si
```

## JavaScript

### Get a result

Calculate the vapour pressure with a humidity ratio of 0.009 kg/kg and 101325 Pa total pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("vap_pres_from_hum_ratio", "si", {"hum_ratio": 0.009, "pressure": 101325.0});
console.log(`vapour pressure: ${result.vap_pres.toFixed(1)} Pa`);
```

```text output
vapour pressure: 1445.4 Pa
```

### Read an error

Read the error for a negative humidity ratio of -0.01 kg/kg.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("vap_pres_from_hum_ratio", "si", {"hum_ratio": -0.01, "pressure": 101325.0});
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
function: vap_pres_from_hum_ratio, variant: si
```

## Go

### Get a result

Calculate the vapour pressure with a humidity ratio of 0.009 kg/kg and 101325 Pa total pressure.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    vapPres, err := psychro.SI.VapPresFromHumRatio(0.009, 101325.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("vapour pressure: %.1f Pa\n", vapPres)
}
```

```text output
vapour pressure: 1445.4 Pa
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
    _, err := psychro.SI.VapPresFromHumRatio(-0.01, 101325.0)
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
