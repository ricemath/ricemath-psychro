# t_kelvin_from_t_celsius

The function t_kelvin_from_t_celsius converts a temperature from Celsius to kelvin.
Its input is a temperature in degC.
Its result is a temperature in K.

## Rust

### Get a result

This program converts 20 degC to K.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::t_kelvin_from_t_celsius(20.0)?;
    println!("temperature: {value:.6} K");
    Ok(())
}
```

```text output
temperature: 293.150000 K
```

### Read an error

This program gives NaN for t_celsius and prints the error details.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_kelvin_from_t_celsius(f64::NAN) {
        Ok(value) => println!("temperature: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "t_celsius" }
kind: non_finite, input: t_celsius
```

### Use f32

This program uses f32 inputs and prints the result.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si32::t_kelvin_from_t_celsius(20.0)?;
    println!("temperature: {value:.6} K");
    Ok(())
}
```

```text output
temperature: 293.149994 K
```

## C

### Get a result

This program converts 20 degC to K.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_t_kelvin_from_t_celsius_si(20.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f K\n", value);
    return 0;
}
```

```text output
temperature: 293.150000 K
```

### Read an error

This program gives NaN for t_celsius and prints the error details.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_celsius"};
    double value;
    int32_t code = rm_psychro_t_kelvin_from_t_celsius_si(NAN, &value);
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
input: 0 (t_celsius)
```

### Use f32

This program uses f32 inputs and prints the result.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float value;
    int32_t code = rm_psychro_t_kelvin_from_t_celsius_si_f32(20.0f, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f K\n", value);
    return 0;
}
```

```text output
temperature: 293.149994 K
```

## Python

### Get a result

This program converts 20 degC to K.

```python run
import pyrmathpsychro as psy

inputs = {"t_celsius": 20.0}
result = psy.call("t_kelvin_from_t_celsius", "si", inputs)
print(f"temperature: {result['t_kelvin']:.6f} K")
```

```text output
temperature: 293.150000 K
```

### Read an error

This program gives NaN for t_celsius and prints the error details.

```python run
import pyrmathpsychro as psy

inputs = {"t_celsius": float("nan")}
try:
    psy.call("t_kelvin_from_t_celsius", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_celsius, status: 260, code: 4
function: t_kelvin_from_t_celsius, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```python run
import pyrmathpsychro as psy

inputs = {"t_celsius": 20.0}
result = psy.call32("t_kelvin_from_t_celsius", "si", inputs)
print(f"temperature: {result['t_kelvin']:.6f} K")
```

```text output
temperature: 293.149994 K
```

## JavaScript

### Get a result

This program converts 20 degC to K.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_kelvin_from_t_celsius", "si", {"t_celsius": 20.0});
console.log(`temperature: ${result.t_kelvin.toFixed(6)} K`);
```

```text output
temperature: 293.150000 K
```

### Read an error

This program gives NaN for t_celsius and prints the error details.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_kelvin_from_t_celsius", "si", {"t_celsius": NaN});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: t_celsius, code: 4
function: t_kelvin_from_t_celsius, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_kelvin_from_t_celsius", "si", {"t_celsius": 20.0});
console.log(`temperature: ${result.t_kelvin.toFixed(6)} K`);
```

```text output
temperature: 293.149994 K
```

## Go

### Get a result

This program converts 20 degC to K.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.TKelvinFromTCelsius(20.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature: %.6f K\n", value)
}
```

```text output
temperature: 293.150000 K
```

### Read an error

This program gives NaN for t_celsius and prints the error details.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.TKelvinFromTCelsius(math.NaN())
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_celsius` is not a finite number
kind: non_finite, input: t_celsius
```

### Use f32

This program uses f32 inputs and prints the result.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.TKelvinFromTCelsius32(20.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature: %.6f K\n", value)
}
```

```text output
temperature: 293.149994 K
```
