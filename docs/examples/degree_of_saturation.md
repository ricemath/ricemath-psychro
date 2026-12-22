# degree_of_saturation

The function degree_of_saturation divides the humidity ratio by its saturated value at the same temperature and pressure.
Its inputs are dry-bulb temperature in degC, humidity ratio in kg/kg, and pressure in Pa.
Its result is a dimensionless ratio.

## Rust

### Get a result

This program calculates the degree of saturation at 20 degC, 0.007 kg/kg humidity ratio, and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::degree_of_saturation(20.0, 0.007, 101_325.0)?;
    println!("degree of saturation: {value:.6}");
    Ok(())
}
```

```text output
degree of saturation: 0.476351
```

### Read an error

This program gives a negative humidity ratio and prints the error details.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::degree_of_saturation(20.0, -0.007, 101_325.0) {
        Ok(value) => println!("degree of saturation: {value}"),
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

This program uses f32 inputs and prints the result.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si32::degree_of_saturation(20.0, 0.007, 101_325.0)?;
    println!("degree of saturation: {value:.6}");
    Ok(())
}
```

```text output
degree of saturation: 0.476351
```

## C

### Get a result

This program calculates the degree of saturation at 20 degC, 0.007 kg/kg humidity ratio, and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_degree_of_saturation_si(20.0, 0.007, 101325.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("degree of saturation: %.6f\n", value);
    return 0;
}
```

```text output
degree of saturation: 0.476351
```

### Read an error

This program gives a negative humidity ratio and prints the error details.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double value;
    int32_t code = rm_psychro_degree_of_saturation_si(20.0, -0.007, 101325.0, &value);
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

This program uses f32 inputs and prints the result.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float value;
    int32_t code = rm_psychro_degree_of_saturation_si_f32(20.0f, 0.007f, 101325.0f, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("degree of saturation: %.6f\n", value);
    return 0;
}
```

```text output
degree of saturation: 0.476351
```

## Python

### Get a result

This program calculates the degree of saturation at 20 degC, 0.007 kg/kg humidity ratio, and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0}
result = psy.call("degree_of_saturation", "si", inputs)
print(f"degree of saturation: {result['degree_of_saturation']:.6f}")
```

```text output
degree of saturation: 0.476351
```

### Read an error

This program gives a negative humidity ratio and prints the error details.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": -0.007, "pressure": 101325.0}
try:
    psy.call("degree_of_saturation", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 513, code: 1
function: degree_of_saturation, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0}
result = psy.call32("degree_of_saturation", "si", inputs)
print(f"degree of saturation: {result['degree_of_saturation']:.6f}")
```

```text output
degree of saturation: 0.476351
```

## JavaScript

### Get a result

This program calculates the degree of saturation at 20 degC, 0.007 kg/kg humidity ratio, and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("degree_of_saturation", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0});
console.log(`degree of saturation: ${result.degree_of_saturation.toFixed(6)}`);
```

```text output
degree of saturation: 0.476351
```

### Read an error

This program gives a negative humidity ratio and prints the error details.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("degree_of_saturation", "si", {"t_dry_bulb": 20.0, "hum_ratio": -0.007, "pressure": 101325.0});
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
function: degree_of_saturation, variant: si
```

### Use f32

This program uses call32 to round the inputs and result to f32.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("degree_of_saturation", "si", {"t_dry_bulb": 20.0, "hum_ratio": 0.007, "pressure": 101325.0});
console.log(`degree of saturation: ${result.degree_of_saturation.toFixed(6)}`);
```

```text output
degree of saturation: 0.476351
```

## Go

### Get a result

This program calculates the degree of saturation at 20 degC, 0.007 kg/kg humidity ratio, and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.DegreeOfSaturation(20.0, 0.007, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("degree of saturation: %.6f\n", value)
}
```

```text output
degree of saturation: 0.476351
```

### Read an error

This program gives a negative humidity ratio and prints the error details.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.DegreeOfSaturation(20.0, -0.007, 101325.0)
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

This program uses f32 inputs and prints the result.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI32.DegreeOfSaturation(20.0, 0.007, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("degree of saturation: %.6f\n", value)
}
```

```text output
degree of saturation: 0.476351
```
