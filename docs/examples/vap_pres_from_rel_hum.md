# vap_pres_from_rel_hum

The function vap_pres_from_rel_hum calculates the partial pressure of water vapour in moist air.
Its inputs are the dry-bulb temperature in degC and the relative humidity as a fraction.
Its result is the vapour pressure in Pa.

## Rust

### Get a result

Calculate the vapour pressure at 20 degC and 0.5 relative humidity.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let vap_pres = si::vap_pres_from_rel_hum(20.0, 0.5)?;
    println!("vapour pressure: {vap_pres:.1} Pa");
    Ok(())
}
```

```text output
vapour pressure: 1169.0 Pa
```

### Read an error

Read the error for a relative humidity of 50, which is not a fraction.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::vap_pres_from_rel_hum(20.0, 50.0) {
        Ok(vap_pres) => println!("vapour pressure: {vap_pres:.1} Pa"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "rel_hum" }
kind: out_of_range, input: rel_hum
```

## C

### Get a result

Calculate the vapour pressure at 20 degC and 0.5 relative humidity.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_rel_hum_si(20.0, 0.5, &vap_pres);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("vapour pressure: %.1f Pa\n", vap_pres);
    return 0;
}
```

```text output
vapour pressure: 1169.0 Pa
```

### Read an error

Read the error for a relative humidity of 50, which is not a fraction.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "rel_hum"};
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_rel_hum_si(20.0, 50.0, &vap_pres);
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
input: 1 (rel_hum)
```

## Python

### Get a result

Calculate the vapour pressure at 20 degC and 0.5 relative humidity.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 0.5}
result = psy.call("vap_pres_from_rel_hum", "si", inputs)
print(f"vapour pressure: {result['vap_pres']:.1f} Pa")
```

```text output
vapour pressure: 1169.0 Pa
```

### Read an error

Read the error for a relative humidity of 50, which is not a fraction.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 50.0}
try:
    psy.call("vap_pres_from_rel_hum", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: rel_hum, status: 513, code: 1
function: vap_pres_from_rel_hum, variant: si
```

## JavaScript

### Get a result

Calculate the vapour pressure at 20 degC and 0.5 relative humidity.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 20.0, "rel_hum": 0.5});
console.log(`vapour pressure: ${result.vap_pres.toFixed(1)} Pa`);
```

```text output
vapour pressure: 1169.0 Pa
```

### Read an error

Read the error for a relative humidity of 50, which is not a fraction.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("vap_pres_from_rel_hum", "si", {"t_dry_bulb": 20.0, "rel_hum": 50.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: rel_hum, code: 1
function: vap_pres_from_rel_hum, variant: si
```

## Go

### Get a result

Calculate the vapour pressure at 20 degC and 0.5 relative humidity.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    vapPres, err := psychro.SI.VapPresFromRelHum(20.0, 0.5)
    if err != nil {
        panic(err)
    }
    fmt.Printf("vapour pressure: %.1f Pa\n", vapPres)
}
```

```text output
vapour pressure: 1169.0 Pa
```

### Read an error

Read the error for a relative humidity of 50, which is not a fraction.

```go run
package main

import (
    "errors"
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    _, err := psychro.SI.VapPresFromRelHum(20.0, 50.0)
    var e *psychro.Error
    if errors.As(err, &e) {
        fmt.Println("error:", e)
        fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
    }
}
```

```text output
error: input `rel_hum` is out of range
kind: out_of_range, input: rel_hum
```
