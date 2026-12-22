# t_dew_point_from_rel_hum

The function t_dew_point_from_rel_hum calculates the dew-point temperature of moist air from the relative humidity.
Its inputs are the dry-bulb temperature in degC and the relative humidity as a fraction from 0 to 1.
Its result is the dew-point temperature in degC.

## Rust

### Get a result

This program calculates the dew point of air at 20 degC and 0.5 relative humidity.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let t_dew_point = si::t_dew_point_from_rel_hum(20.0, 0.5)?;
    println!("dew-point temperature: {:.3} degC", t_dew_point);
    Ok(())
}
```

```text output
dew-point temperature: 9.272 degC
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_dew_point_from_rel_hum(20.0, 50.0) {
        Ok(t_dew_point) => println!("dew-point temperature: {t_dew_point}"),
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

This program calculates the dew point of air at 20 degC and 0.5 relative humidity.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double t_dp;
    int32_t code = rm_psychro_t_dew_point_from_rel_hum_si(20.0, 0.5, &t_dp);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", t_dp);
    return 0;
}
```

```text output
dew-point temperature: 9.272 degC
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "rel_hum"};
    double t_dp;
    int32_t code = rm_psychro_t_dew_point_from_rel_hum_si(20.0, 50.0, &t_dp);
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

This program calculates the dew point of air at 20 degC and 0.5 relative humidity.

```python run
import pyrmathpsychro as psy

result = psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 20.0, "rel_hum": 0.5})
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 9.272 degC
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("t_dew_point_from_rel_hum", "si", {"t_dry_bulb": 20.0, "rel_hum": 50.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: rel_hum, status: 513, code: 1
```

## JavaScript

### Get a result

This program calculates the dew point of air at 20 degC and 0.5 relative humidity.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_dew_point_from_rel_hum", "si", { t_dry_bulb: 20, rel_hum: 0.5 });
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 9.272 degC
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dew_point_from_rel_hum", "si", { t_dry_bulb: 20, rel_hum: 50 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: rel_hum, code: 1
```

## Go

### Get a result

This program calculates the dew point of air at 20 degC and 0.5 relative humidity.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	tDewPoint, err := psychro.SI.TDewPointFromRelHum(20, 0.5)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", tDewPoint)
}
```

```text output
dew-point temperature: 9.272 degC
```

### Read an error

This program gives a relative humidity of 50 instead of 0.5, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDewPointFromRelHum(20, 50)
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
