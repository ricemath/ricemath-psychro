# standard_atm_temperature

The function standard_atm_temperature calculates the temperature of the standard atmosphere at an altitude.
Its input is the altitude in m.
Its result is the temperature in degC.
The function returns an error when the altitude is not a finite number.

## Rust

### Get a result

This program calculates the temperature of the standard atmosphere at 1500 m.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::standard_atm_temperature(1500.0)?;
    println!("temperature: {value:.2} degC");
    Ok(())
}
```

```text output
temperature: 5.25 degC
```

### Read an error

This program gives an infinite altitude, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::standard_atm_temperature(f64::INFINITY) {
        Ok(value) => println!("temperature: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "altitude" }
kind: non_finite, input: altitude
```

## C

### Get a result

This program calculates the temperature of the standard atmosphere at 1500 m.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_standard_atm_temperature_si(1500.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.2f degC\n", value);
    return 0;
}
```

```text output
temperature: 5.25 degC
```

### Read an error

This program gives an infinite altitude, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"altitude"};
    double value;
    int32_t code = rm_psychro_standard_atm_temperature_si(INFINITY, &value);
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
status code: 260
kind: non_finite
input: 0 (altitude)
```

## Python

### Get a result

This program calculates the temperature of the standard atmosphere at 1500 m.

```python run
import pyrmathpsychro as psy

result = psy.call("standard_atm_temperature", "si", {"altitude": 1500.0})
print(f"temperature: {result['standard_atm_temperature']:.2f} degC")
```

```text output
temperature: 5.25 degC
```

### Read an error

This program gives an infinite altitude, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("standard_atm_temperature", "si", {"altitude": float("inf")})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: altitude, status: 260, code: 4
```

## JavaScript

### Get a result

This program calculates the temperature of the standard atmosphere at 1500 m.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("standard_atm_temperature", "si", { altitude: 1500 });
console.log(`temperature: ${result.standard_atm_temperature.toFixed(2)} degC`);
```

```text output
temperature: 5.25 degC
```

### Read an error

This program gives an infinite altitude, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("standard_atm_temperature", "si", { altitude: Infinity });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: altitude, code: 4
```

## Go

### Get a result

This program calculates the temperature of the standard atmosphere at 1500 m.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.StandardAtmTemperature(1500)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.2f degC\n", value)
}
```

```text output
temperature: 5.25 degC
```

### Read an error

This program gives an infinite altitude, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.StandardAtmTemperature(math.Inf(1))
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `altitude` is not a finite number
kind: non_finite, input: altitude
```
