# vap_pres_from_t_dew_point

The function vap_pres_from_t_dew_point calculates the vapour pressure of moist air.
Its input is the dew-point temperature in degC, from -100 to 200.
Its result is the partial pressure of water vapour in Pa.

## Rust

### Get a result

Calculate the vapour pressure for a dew point of 10 degC.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let vap_pres = si::vap_pres_from_t_dew_point(10.0)?;
    println!("vapour pressure: {vap_pres:.2} Pa");
    Ok(())
}
```

```text output
vapour pressure: 1228.00 Pa
```

### Read an error

Read the error for a dew point of 250 degC, which is too high.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::vap_pres_from_t_dew_point(250.0) {
        Ok(vap_pres) => println!("vapour pressure: {vap_pres:.2} Pa"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "t_dew_point" }
kind: out_of_range, input: t_dew_point
```

## C

### Get a result

Calculate the vapour pressure for a dew point of 10 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_t_dew_point_si(10.0, &vap_pres);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("vapour pressure: %.2f Pa\n", vap_pres);
    return 0;
}
```

```text output
vapour pressure: 1228.00 Pa
```

### Read an error

Read the error for a dew point of 250 degC, which is too high.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dew_point"};
    double vap_pres;
    int32_t code = rm_psychro_vap_pres_from_t_dew_point_si(250.0, &vap_pres);
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input >= 0 && input < 1) {
        printf("input: %" PRId32 " (%s)\n", input, inputs[input]);
    }
    return 0;
}
```

```text output
status code: 257
kind: out_of_range
input: 0 (t_dew_point)
```

## Python

### Get a result

Calculate the vapour pressure for a dew point of 10 degC.

```python run
import pyrmathpsychro as psy

result = psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 10.0})
print(f"vapour pressure: {result['vap_pres']:.2f} Pa")
```

```text output
vapour pressure: 1228.00 Pa
```

### Read an error

Read the error for a dew point of 250 degC, which is too high.

```python run
import pyrmathpsychro as psy

try:
    psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 250.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: t_dew_point, status: 257, code: 1
function: vap_pres_from_t_dew_point, variant: si
```

## JavaScript

### Get a result

Calculate the vapour pressure for a dew point of 10 degC.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 10.0});
console.log(`vapour pressure: ${result.vap_pres.toFixed(2)} Pa`);
```

```text output
vapour pressure: 1228.00 Pa
```

### Read an error

Read the error for a dew point of 250 degC, which is too high.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("vap_pres_from_t_dew_point", "si", {"t_dew_point": 250.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: t_dew_point, code: 1
function: vap_pres_from_t_dew_point, variant: si
```

## Go

### Get a result

Calculate the vapour pressure for a dew point of 10 degC.

```go run
package main

import (
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    vapPres, err := psychro.SI.VapPresFromTDewPoint(10.0)
    if err != nil {
        panic(err)
    }
    fmt.Printf("vapour pressure: %.2f Pa\n", vapPres)
}
```

```text output
vapour pressure: 1228.00 Pa
```

### Read an error

Read the error for a dew point of 250 degC, which is too high.

```go run
package main

import (
    "errors"
    "fmt"

    psychro "ricemath.com/psychro"
)

func main() {
    _, err := psychro.SI.VapPresFromTDewPoint(250.0)
    var e *psychro.Error
    if errors.As(err, &e) {
        fmt.Println("error:", e)
        fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
    }
}
```

```text output
error: input `t_dew_point` is out of range
kind: out_of_range, input: t_dew_point
```
