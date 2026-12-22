# t_celsius_from_t_kelvin

The function t_celsius_from_t_kelvin converts a temperature from kelvin to degrees Celsius.
Its input is the temperature in K.
Its result is the temperature in degC.

## Rust

### Get a result

This program converts a temperature of 293.15 K to degrees Celsius.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let t_celsius = si::t_celsius_from_t_kelvin(293.15)?;
    println!("temperature: {:.2} degC", t_celsius);
    Ok(())
}
```

```text output
temperature: 20.00 degC
```

### Read an error

This program gives a temperature in kelvin that is not a number, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_celsius_from_t_kelvin(f64::NAN) {
        Ok(t_celsius) => println!("temperature: {t_celsius} degC"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "t_kelvin" }
kind: non_finite, input: t_kelvin
```

## C

### Get a result

This program converts a temperature of 293.15 K to degrees Celsius.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double t;
    int32_t code = rm_psychro_t_celsius_from_t_kelvin_si(293.15, &t);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.2f degC\n", t);
    return 0;
}
```

```text output
temperature: 20.00 degC
```

### Read an error

This program gives a temperature in kelvin that is not a number, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_kelvin"};
    double t;
    int32_t code = rm_psychro_t_celsius_from_t_kelvin_si(NAN, &t);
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
input: 0 (t_kelvin)
```

## Python

### Get a result

This program converts a temperature of 293.15 K to degrees Celsius.

```python run
import pyrmathpsychro as psy

result = psy.call("t_celsius_from_t_kelvin", "si", {"t_kelvin": 293.15})
print(f"temperature: {result['t_celsius']:.2f} degC")
```

```text output
temperature: 20.00 degC
```

### Read an error

This program gives a temperature in kelvin that is not a number, and prints the error.

```python run
import pyrmathpsychro as psy

try:
    psy.call("t_celsius_from_t_kelvin", "si", {"t_kelvin": float("nan")})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_kelvin, status: 260, code: 4
```

## JavaScript

### Get a result

This program converts a temperature of 293.15 K to degrees Celsius.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_celsius_from_t_kelvin", "si", { t_kelvin: 293.15 });
console.log(`temperature: ${result.t_celsius.toFixed(2)} degC`);
```

```text output
temperature: 20.00 degC
```

### Read an error

This program gives a temperature in kelvin that is not a number, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_celsius_from_t_kelvin", "si", { t_kelvin: NaN });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: t_kelvin, code: 4
```

## Go

### Get a result

This program converts a temperature of 293.15 K to degrees Celsius.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	t, err := psychro.TCelsiusFromTKelvin(293.15)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.2f degC\n", t)
}
```

```text output
temperature: 20.00 degC
```

### Read an error

This program gives a temperature in kelvin that is not a number, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.TCelsiusFromTKelvin(math.NaN())
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_kelvin` is not a finite number
kind: non_finite, input: t_kelvin
```
