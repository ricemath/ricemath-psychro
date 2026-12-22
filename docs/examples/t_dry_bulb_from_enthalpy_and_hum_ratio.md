# t_dry_bulb_from_enthalpy_and_hum_ratio

The function t_dry_bulb_from_enthalpy_and_hum_ratio calculates the dry-bulb temperature from moist-air enthalpy and humidity ratio.
Its inputs are enthalpy in J/kg of dry air and humidity ratio in kg/kg.
Its result is the dry-bulb temperature in degC.

## Rust

### Get a result

This program calculates the temperature at 50000 J/kg of dry air and a humidity ratio of 0.01 kg/kg.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let temperature = si::t_dry_bulb_from_enthalpy_and_hum_ratio(50000.0, 0.01)?;
    println!("temperature: {temperature:.6} degC");
    Ok(())
}
```

```text output
temperature: 24.390006 degC
```

### Read an error

This program gives NaN for enthalpy and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_dry_bulb_from_enthalpy_and_hum_ratio(f64::NAN, 0.01) {
        Ok(temperature) => println!("temperature: {temperature:.6} degC"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "enthalpy" }
kind: non_finite, input: enthalpy
```

### Use f32

This program uses the same inputs with f32 precision.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let temperature = si32::t_dry_bulb_from_enthalpy_and_hum_ratio(50000.0, 0.01)?;
    println!("temperature: {temperature:.6} degC");
    Ok(())
}
```

```text output
temperature: 24.390007 degC
```

## C

### Get a result

This program calculates the temperature at 50000 J/kg of dry air and a humidity ratio of 0.01 kg/kg.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si(50000.0, 0.01, &temperature);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degC\n", temperature);
    return 0;
}
```

```text output
temperature: 24.390006 degC
```

### Read an error

This program gives NaN for enthalpy and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"enthalpy", "hum_ratio"};
    double temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si(NAN, 0.01, &temperature);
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
status code: 260
kind: non_finite
input: 0 (enthalpy)
```

### Use f32

This program uses the same inputs with f32 precision.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32(50000.0f, 0.01f, &temperature);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degC\n", (double)temperature);
    return 0;
}
```

```text output
temperature: 24.390007 degC
```

## Python

### Get a result

This program calculates the temperature at 50000 J/kg of dry air and a humidity ratio of 0.01 kg/kg.

```python run
import pyrmathpsychro as psy

inputs = {"enthalpy": 50000.0, "hum_ratio": 0.01}
result = psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", inputs)
print(f"temperature: {result['t_dry_bulb']:.6f} degC")
```

```text output
temperature: 24.390006 degC
```

### Read an error

This program gives NaN for enthalpy and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"enthalpy": float("nan"), "hum_ratio": 0.01}
try:
    psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: enthalpy, status: 260, code: 4
```

### Use f32

This program uses the same inputs with f32 precision.

```python run
import pyrmathpsychro as psy

inputs = {"enthalpy": 50000.0, "hum_ratio": 0.01}
result = psy.call32("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", inputs)
print(f"temperature: {result['t_dry_bulb']:.6f} degC")
```

```text output
temperature: 24.390007 degC
```

## JavaScript

### Get a result

This program calculates the temperature at 50000 J/kg of dry air and a humidity ratio of 0.01 kg/kg.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", { enthalpy: 50000.0, hum_ratio: 0.01 });
console.log(`temperature: ${result.t_dry_bulb.toFixed(6)} degC`);
```

```text output
temperature: 24.390006 degC
```

### Read an error

This program gives NaN for enthalpy and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", { enthalpy: NaN, hum_ratio: 0.01 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: enthalpy, code: 4
```

### Use f32

This program uses the same inputs with f32 precision.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_dry_bulb_from_enthalpy_and_hum_ratio", "si", { enthalpy: 50000.0, hum_ratio: 0.01 });
console.log(`temperature: ${result.t_dry_bulb.toFixed(6)} degC`);
```

```text output
temperature: 24.390007 degC
```

## Go

### Get a result

This program calculates the temperature at 50000 J/kg of dry air and a humidity ratio of 0.01 kg/kg.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	temperature, err := psychro.SI.TDryBulbFromEnthalpyAndHumRatio(50000.0, 0.01)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.6f degC\n", temperature)
}
```

```text output
temperature: 24.390006 degC
```

### Read an error

This program gives NaN for enthalpy and prints the error.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDryBulbFromEnthalpyAndHumRatio(math.NaN(), 0.01)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `enthalpy` is not a finite number
kind: non_finite, input: enthalpy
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
	temperature, err := psychro.SI32.TDryBulbFromEnthalpyAndHumRatio(50000.0, 0.01)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.6f degC\n", temperature)
}
```

```text output
temperature: 24.390007 degC
```
