# t_wet_bulb_from_hum_ratio

The function t_wet_bulb_from_hum_ratio calculates the wet-bulb temperature of moist air.
Its inputs are the dry-bulb temperature in degC, the humidity ratio in kg/kg and the total pressure in Pa.
Its result is the wet-bulb temperature in degC.

## Rust

### Get a result

Calculate the wet-bulb temperature at 25 degC dry bulb, humidity ratio 0.01 and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let t_wet_bulb = si::t_wet_bulb_from_hum_ratio(25.0, 0.01, 101325.0)?;
    println!("wet-bulb temperature: {t_wet_bulb:.3} degC");
    Ok(())
}
```

```text output
wet-bulb temperature: 17.986 degC
```

### Read an error

This program gives NaN as the humidity ratio.

```rust run
use ricemath_psychro::si;

fn main() {
    let result = si::t_wet_bulb_from_hum_ratio(25.0, f64::NAN, 101325.0);
    println!("{result:?}");
    let e = result.expect_err("invalid input must fail");
    println!("kind: {}, input: {}", e.kind(), e.input());
}
```

```text output
Err(Error { kind: NonFinite, input: "hum_ratio" })
kind: non_finite, input: hum_ratio
```

## C

### Get a result

Calculate the wet-bulb temperature at 25 degC dry bulb, humidity ratio 0.01 and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double t_wet_bulb;
    int32_t code = rm_psychro_t_wet_bulb_from_hum_ratio_si(25.0, 0.01, 101325.0, &t_wet_bulb);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("wet-bulb temperature: %.3f degC\n", t_wet_bulb);
    return 0;
}
```

```text output
wet-bulb temperature: 17.986 degC
```

### Read an error

This program gives NaN as the humidity ratio.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "hum_ratio", "pressure"};
    double t_wet_bulb;
    int32_t code = rm_psychro_t_wet_bulb_from_hum_ratio_si(25.0, NAN, 101325.0, &t_wet_bulb);
    if (code == 0) return 1;
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input < 0 || input >= 3) return 1;
    printf("input: %" PRId32 " (%s)\n", input, inputs[input]);
    return 0;
}
```

```text output
status code: 516
kind: non_finite
input: 1 (hum_ratio)
```

## Python

### Get a result

Calculate the wet-bulb temperature at 25 degC dry bulb, humidity ratio 0.01 and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "hum_ratio": 0.01, "pressure": 101325.0}
result = psy.call("t_wet_bulb_from_hum_ratio", "si", inputs)
print(f"wet-bulb temperature: {result['t_wet_bulb']:.3f} degC")
```

```text output
wet-bulb temperature: 17.986 degC
```

### Read an error

This program gives NaN as the humidity ratio.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 25.0, "hum_ratio": float("nan"), "pressure": 101325.0}
try:
    psy.call("t_wet_bulb_from_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
else:
    raise AssertionError("invalid input must fail")
```

```text output
exception: NonFiniteError
kind: non_finite, input: hum_ratio, status: 516, code: 4
function: t_wet_bulb_from_hum_ratio, variant: si
```

## JavaScript

### Get a result

Calculate the wet-bulb temperature at 25 degC dry bulb, humidity ratio 0.01 and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_wet_bulb_from_hum_ratio", "si", { t_dry_bulb: 25.0, hum_ratio: 0.01, pressure: 101325.0 });
console.log(`wet-bulb temperature: ${result.t_wet_bulb.toFixed(3)} degC`);
```

```text output
wet-bulb temperature: 17.986 degC
```

### Read an error

This program gives NaN as the humidity ratio.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_wet_bulb_from_hum_ratio", "si", { t_dry_bulb: 25.0, hum_ratio: NaN, pressure: 101325.0 });
  throw new Error("invalid input must fail");
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: hum_ratio, code: 4
function: t_wet_bulb_from_hum_ratio, variant: si
```

## Go

### Get a result

Calculate the wet-bulb temperature at 25 degC dry bulb, humidity ratio 0.01 and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	tWetBulb, err := psychro.SI.TWetBulbFromHumRatio(25.0, 0.01, 101325.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("wet-bulb temperature: %.3f degC\n", tWetBulb)
}
```

```text output
wet-bulb temperature: 17.986 degC
```

### Read an error

This program gives NaN as the humidity ratio.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TWetBulbFromHumRatio(25.0, math.NaN(), 101325.0)
	var e *psychro.Error
	if !errors.As(err, &e) {
		panic("expected a psychro error")
	}
	fmt.Println("error:", e)
	fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
}
```

```text output
error: input `hum_ratio` is not a finite number
kind: non_finite, input: hum_ratio
```
