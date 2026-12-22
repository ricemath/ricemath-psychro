# rel_hum_from_hum_ratio

The function rel_hum_from_hum_ratio calculates relative humidity from the humidity ratio.
Its inputs are temperature in degC, humidity ratio in kg/kg, and pressure in Pa.
Its result is a fraction, not a percentage.

## Rust

### Get a result

This program calculates the relative humidity at 20 degC, 0.007 kg/kg and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::rel_hum_from_hum_ratio(20.0, 0.007, 101_325.0)?;
    println!("relative humidity: {:.6}", value);
    Ok(())
}
```

```text output
relative humidity: 0.482179
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg and prints the error details.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::rel_hum_from_hum_ratio(20.0, -0.01, 101_325.0) {
        Ok(value) => println!("result: {value}"),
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

### Use f32

This program uses f32 inputs at 20 degC, 0.007 kg/kg and 101325 Pa.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si32::rel_hum_from_hum_ratio(20.0, 0.007, 101_325.0)?;
    println!("relative humidity: {:.6}", value);
    Ok(())
}
```

```text output
relative humidity: 0.482179
```

## C

### Get a result

This program calculates the relative humidity at 20 degC, 0.007 kg/kg and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_rel_hum_from_hum_ratio_si(20.0, 0.007, 101325.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("relative humidity: %.6f\n", value);
    return 0;
}
```

```text output
relative humidity: 0.482179
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg and prints the error details.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double value;
    int32_t code = rm_psychro_rel_hum_from_hum_ratio_si(20.0, -0.01, 101325.0, &value);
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

### Use f32

This program uses f32 inputs at 20 degC, 0.007 kg/kg and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float value;
    int32_t code = rm_psychro_rel_hum_from_hum_ratio_si_f32(20.0f, 0.007f, 101325.0f, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("relative humidity: %.6f\n", value);
    return 0;
}
```

```text output
relative humidity: 0.482179
```

## Python

### Get a result

This program calculates the relative humidity at 20 degC, 0.007 kg/kg and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0}
result = psy.call("rel_hum_from_hum_ratio", "si", inputs)
print(f"relative humidity: {result['rel_hum']:.6f}")
```

```text output
relative humidity: 0.482179
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg and prints the error details.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": -0.01, "pressure": 101325.0}
try:
    psy.call("rel_hum_from_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 513, code: 1
function: rel_hum_from_hum_ratio, variant: si
```

### Use f32

This program uses f32 inputs at 20 degC, 0.007 kg/kg and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0}
result = psy.call32("rel_hum_from_hum_ratio", "si", inputs)
print(f"relative humidity: {result['rel_hum']:.6f}")
```

```text output
relative humidity: 0.482179
```

## JavaScript

### Get a result

This program calculates the relative humidity at 20 degC, 0.007 kg/kg and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("rel_hum_from_hum_ratio", "si", { t_dry_bulb: 20, hum_ratio: 0.007, pressure: 101325 });
console.log(`relative humidity: ${result.rel_hum.toFixed(6)}`);
```

```text output
relative humidity: 0.482179
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg and prints the error details.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("rel_hum_from_hum_ratio", "si", { t_dry_bulb: 20, hum_ratio: -0.01, pressure: 101325 });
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
function: rel_hum_from_hum_ratio, variant: si
```

### Use f32

This program uses f32 inputs at 20 degC, 0.007 kg/kg and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("rel_hum_from_hum_ratio", "si", { t_dry_bulb: 20, hum_ratio: 0.007, pressure: 101325 });
console.log(`relative humidity: ${result.rel_hum.toFixed(6)}`);
```

```text output
relative humidity: 0.482179
```

## Go

### Get a result

This program calculates the relative humidity at 20 degC, 0.007 kg/kg and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.RelHumFromHumRatio(20, 0.007, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("relative humidity: %.6f\n", value)
}
```

```text output
relative humidity: 0.482179
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg and prints the error details.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.RelHumFromHumRatio(20, -0.01, 101325)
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

### Use f32

This program uses f32 inputs at 20 degC, 0.007 kg/kg and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI32.RelHumFromHumRatio(20, 0.007, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("relative humidity: %.6f\n", value)
}
```

```text output
relative humidity: 0.482179
```
