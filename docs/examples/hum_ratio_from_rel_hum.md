# hum_ratio_from_rel_hum

The function hum_ratio_from_rel_hum calculates the humidity ratio of moist air.
Its inputs are dry-bulb temperature in degC, relative humidity from 0 to 1, and pressure in Pa.
Its result is the mass of water per mass of dry air in kg/kg.

## Rust

### Get a result

This program calculates the humidity ratio at 20 degC, 0.5 relative humidity and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si::hum_ratio_from_rel_hum(20.0, 0.5, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.007262 kg/kg
```

### Read an error

This program gives 50 for relative humidity and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::hum_ratio_from_rel_hum(20.0, 50.0, 101325.0) {
        Ok(ratio) => println!("humidity ratio: {ratio:.6} kg/kg"),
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

### Use f32

This program uses the same inputs with f32 precision.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let ratio = si32::hum_ratio_from_rel_hum(20.0, 0.5, 101325.0)?;
    println!("humidity ratio: {ratio:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.007262 kg/kg
```

## C

### Get a result

This program calculates the humidity ratio at 20 degC, 0.5 relative humidity and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double ratio = 0;
    int32_t code = rm_psychro_hum_ratio_from_rel_hum_si(20.0, 0.5, 101325.0, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", ratio);
    return 0;
}
```

```text output
humidity ratio: 0.007262 kg/kg
```

### Read an error

This program gives 50 for relative humidity and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "rel_hum", "pressure"};
    double ratio = 0;
    int32_t code = rm_psychro_hum_ratio_from_rel_hum_si(20.0, 50.0, 101325.0, &ratio);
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
input: 1 (rel_hum)
```

### Use f32

This program uses the same inputs with f32 precision.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float ratio = 0;
    int32_t code = rm_psychro_hum_ratio_from_rel_hum_si_f32(20.0f, 0.5f, 101325.0f, &ratio);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", (double)ratio);
    return 0;
}
```

```text output
humidity ratio: 0.007262 kg/kg
```

## Python

### Get a result

This program calculates the humidity ratio at 20 degC, 0.5 relative humidity and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 0.5, "pressure": 101325.0}
result = psy.call("hum_ratio_from_rel_hum", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.007262 kg/kg
```

### Read an error

This program gives 50 for relative humidity and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 50.0, "pressure": 101325.0}
try:
    psy.call("hum_ratio_from_rel_hum", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: rel_hum, status: 513, code: 1
```

### Use f32

This program uses the same inputs with f32 precision.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "rel_hum": 0.5, "pressure": 101325.0}
result = psy.call32("hum_ratio_from_rel_hum", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.007262 kg/kg
```

## JavaScript

### Get a result

This program calculates the humidity ratio at 20 degC, 0.5 relative humidity and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb: 20.0, rel_hum: 0.5, pressure: 101325.0 });
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.007262 kg/kg
```

### Read an error

This program gives 50 for relative humidity and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("hum_ratio_from_rel_hum", "si", { t_dry_bulb: 20.0, rel_hum: 50.0, pressure: 101325.0 });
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

### Use f32

This program uses the same inputs with f32 precision.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("hum_ratio_from_rel_hum", "si", { t_dry_bulb: 20.0, rel_hum: 0.5, pressure: 101325.0 });
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.007262 kg/kg
```

## Go

### Get a result

This program calculates the humidity ratio at 20 degC, 0.5 relative humidity and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	ratio, err := psychro.SI.HumRatioFromRelHum(20.0, 0.5, 101325.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.007262 kg/kg
```

### Read an error

This program gives 50 for relative humidity and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.HumRatioFromRelHum(20.0, 50.0, 101325.0)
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

### Use f32

This program uses the same inputs with f32 precision.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	ratio, err := psychro.SI32.HumRatioFromRelHum(20.0, 0.5, 101325.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("humidity ratio: %.6f kg/kg\n", ratio)
}
```

```text output
humidity ratio: 0.007262 kg/kg
```
