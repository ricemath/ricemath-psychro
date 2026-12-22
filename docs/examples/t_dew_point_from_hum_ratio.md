# t_dew_point_from_hum_ratio

The function t_dew_point_from_hum_ratio calculates the dew-point temperature of moist air from the humidity ratio.
Its inputs are the dry-bulb temperature in degC, the humidity ratio in kg/kg and the pressure in Pa.
Its result is the dew-point temperature in degC.

## Rust

### Get a result

This program calculates the dew point of air at 20 degC, 0.0073 kg/kg humidity ratio and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let t_dew_point = si::t_dew_point_from_hum_ratio(20.0, 0.0073, 101_325.0)?;
    println!("dew-point temperature: {:.3} degC", t_dew_point);
    Ok(())
}
```

```text output
dew-point temperature: 9.349 degC
```

### Read an error

This program gives a humidity ratio of -0.0073 instead of 0.0073, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_dew_point_from_hum_ratio(20.0, -0.0073, 101_325.0) {
        Ok(t_dew_point) => println!("dew-point temperature: {t_dew_point}"),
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

This program calculates the dew point of air at 20 degC, 0.0073 kg/kg humidity ratio and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double t_dp;
    int32_t code = rm_psychro_t_dew_point_from_hum_ratio_si(20.0, 0.0073, 101325.0, &t_dp);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", t_dp);
    return 0;
}
```

```text output
dew-point temperature: 9.349 degC
```

### Read an error

This program gives a humidity ratio of -0.0073 instead of 0.0073, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double t_dp;
    int32_t code = rm_psychro_t_dew_point_from_hum_ratio_si(20.0, -0.0073, 101325.0, &t_dp);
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

This program calculates the dew point of air at 20 degC, 0.0073 kg/kg humidity ratio and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": 0.0073, "pressure": 101325.0}
result = psy.call("t_dew_point_from_hum_ratio", "si", inputs)
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 9.349 degC
```

### Read an error

This program gives a humidity ratio of -0.0073 instead of 0.0073, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": -0.0073, "pressure": 101325.0}
try:
    psy.call("t_dew_point_from_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 513, code: 1
```

## JavaScript

### Get a result

This program calculates the dew point of air at 20 degC, 0.0073 kg/kg humidity ratio and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const inputs = { t_dry_bulb: 20, hum_ratio: 0.0073, pressure: 101325 };
const result = psy.call("t_dew_point_from_hum_ratio", "si", inputs);
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 9.349 degC
```

### Read an error

This program gives a humidity ratio of -0.0073 instead of 0.0073, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dew_point_from_hum_ratio", "si", { t_dry_bulb: 20, hum_ratio: -0.0073, pressure: 101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: hum_ratio, code: 1
```

## Go

### Get a result

This program calculates the dew point of air at 20 degC, 0.0073 kg/kg humidity ratio and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	tDewPoint, err := psychro.SI.TDewPointFromHumRatio(20, 0.0073, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", tDewPoint)
}
```

```text output
dew-point temperature: 9.349 degC
```

### Read an error

This program gives a humidity ratio of -0.0073 instead of 0.0073, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDewPointFromHumRatio(20, -0.0073, 101325)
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
