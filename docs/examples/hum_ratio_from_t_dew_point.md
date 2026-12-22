# hum_ratio_from_t_dew_point

The function hum_ratio_from_t_dew_point calculates the humidity ratio of moist air from the dew-point temperature.
Its inputs are the dew-point temperature in degC and the pressure in Pa.
Its result is the humidity ratio in kg of water vapour for each kg of dry air.

## Rust

### Get a result

This program calculates the humidity ratio from a dew point of 15 degC and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let w = si::hum_ratio_from_t_dew_point(15.0, 101325.0)?;
    println!("humidity ratio: {w:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.010647 kg/kg
```

### Read an error

This program gives a negative pressure of -101325 Pa, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::hum_ratio_from_t_dew_point(15.0, -101325.0) {
        Ok(w) => println!("humidity ratio: {w}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "pressure" }
kind: out_of_range, input: pressure
```

## C

### Get a result

This program calculates the humidity ratio from a dew point of 15 degC and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double w;
    int32_t code = rm_psychro_hum_ratio_from_t_dew_point_si(15.0, 101325.0, &w);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", w);
    return 0;
}
```

```text output
humidity ratio: 0.010647 kg/kg
```

### Read an error

This program gives a negative pressure of -101325 Pa, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dew_point", "pressure"};
    double w;
    int32_t code = rm_psychro_hum_ratio_from_t_dew_point_si(15.0, -101325.0, &w);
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
input: 1 (pressure)
```

## Python

### Get a result

This program calculates the humidity ratio from a dew point of 15 degC and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dew_point": 15.0, "pressure": 101325.0}
result = psy.call("hum_ratio_from_t_dew_point", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.010647 kg/kg
```

### Read an error

This program gives a negative pressure of -101325 Pa, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

inputs = {"t_dew_point": 15.0, "pressure": -101325.0}
try:
    psy.call("hum_ratio_from_t_dew_point", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: pressure, status: 513, code: 1
```

## JavaScript

### Get a result

This program calculates the humidity ratio from a dew point of 15 degC and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("hum_ratio_from_t_dew_point", "si", { t_dew_point: 15, pressure: 101325 });
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.010647 kg/kg
```

### Read an error

This program gives a negative pressure of -101325 Pa, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("hum_ratio_from_t_dew_point", "si", { t_dew_point: 15, pressure: -101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: pressure, code: 1
```

## Go

### Get a result

This program calculates the humidity ratio from a dew point of 15 degC and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	w, err := psychro.SI.HumRatioFromTDewPoint(15, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("humidity ratio: %.6f kg/kg\n", w)
}
```

```text output
humidity ratio: 0.010647 kg/kg
```

### Read an error

This program gives a negative pressure of -101325 Pa, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.HumRatioFromTDewPoint(15, -101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `pressure` is out of range
kind: out_of_range, input: pressure
```
