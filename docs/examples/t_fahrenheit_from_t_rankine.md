# t_fahrenheit_from_t_rankine

The function t_fahrenheit_from_t_rankine converts a temperature from Rankine to Fahrenheit.
Its input is a temperature in degR.
Its result is a temperature in degF.

## Rust

### Get a result

This program converts 530 degR to degF.

```rust run
use ricemath_psychro::ip;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = ip::t_fahrenheit_from_t_rankine(530.0)?;
    println!("temperature: {value:.6} degF");
    Ok(())
}
```

```text output
temperature: 70.330000 degF
```

### Read an error

This program gives NaN for t_rankine and prints the error details.

```rust run
use ricemath_psychro::ip;

fn main() {
    match ip::t_fahrenheit_from_t_rankine(f64::NAN) {
        Ok(value) => println!("temperature: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "t_rankine" }
kind: non_finite, input: t_rankine
```

### Use f32

This program uses f32 inputs and prints the result.

```rust run
use ricemath_psychro::ip32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = ip32::t_fahrenheit_from_t_rankine(530.0)?;
    println!("temperature: {value:.6} degF");
    Ok(())
}
```

```text output
temperature: 70.330002 degF
```

## C

### Get a result

This program converts 530 degR to degF.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_t_fahrenheit_from_t_rankine_ip(530.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degF\n", value);
    return 0;
}
```

```text output
temperature: 70.330000 degF
```

### Read an error

This program gives NaN for t_rankine and prints the error details.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_rankine"};
    double value;
    int32_t code = rm_psychro_t_fahrenheit_from_t_rankine_ip(NAN, &value);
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
input: 0 (t_rankine)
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
    int32_t code = rm_psychro_t_fahrenheit_from_t_rankine_ip_f32(530.0f, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degF\n", value);
    return 0;
}
```

```text output
temperature: 70.330002 degF
```

## Python

### Get a result

This program converts 530 degR to degF.

```python run
import pyrmathpsychro as psy

inputs = {"t_rankine": 530.0}
result = psy.call("t_fahrenheit_from_t_rankine", "ip", inputs)
print(f"temperature: {result['t_fahrenheit']:.6f} degF")
```

```text output
temperature: 70.330000 degF
```

### Read an error

This program gives NaN for t_rankine and prints the error details.

```python run
import pyrmathpsychro as psy

inputs = {"t_rankine": float("nan")}
try:
    psy.call("t_fahrenheit_from_t_rankine", "ip", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_rankine, status: 260, code: 4
function: t_fahrenheit_from_t_rankine, variant: ip
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```python run
import pyrmathpsychro as psy

inputs = {"t_rankine": 530.0}
result = psy.call32("t_fahrenheit_from_t_rankine", "ip", inputs)
print(f"temperature: {result['t_fahrenheit']:.6f} degF")
```

```text output
temperature: 70.330002 degF
```

## JavaScript

### Get a result

This program converts 530 degR to degF.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_fahrenheit_from_t_rankine", "ip", {"t_rankine": 530.0});
console.log(`temperature: ${result.t_fahrenheit.toFixed(6)} degF`);
```

```text output
temperature: 70.330000 degF
```

### Read an error

This program gives NaN for t_rankine and prints the error details.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_fahrenheit_from_t_rankine", "ip", {"t_rankine": NaN});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: t_rankine, code: 4
function: t_fahrenheit_from_t_rankine, variant: ip
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_fahrenheit_from_t_rankine", "ip", {"t_rankine": 530.0});
console.log(`temperature: ${result.t_fahrenheit.toFixed(6)} degF`);
```

```text output
temperature: 70.330002 degF
```

## Go

### Get a result

This program converts 530 degR to degF.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.TFahrenheitFromTRankine(530.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature: %.6f degF\n", value)
}
```

```text output
temperature: 70.330000 degF
```

### Read an error

This program gives NaN for t_rankine and prints the error details.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.TFahrenheitFromTRankine(math.NaN())
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_rankine` is not a finite number
kind: non_finite, input: t_rankine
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
	value, err := psychro.TFahrenheitFromTRankine32(530.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature: %.6f degF\n", value)
}
```

```text output
temperature: 70.330002 degF
```
