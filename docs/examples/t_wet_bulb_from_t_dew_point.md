# t_wet_bulb_from_t_dew_point

The function t_wet_bulb_from_t_dew_point calculates the wet-bulb temperature of moist air from its dew-point temperature.
Its inputs are the dry-bulb temperature in degC, the dew-point temperature in degC and the pressure in Pa.
Its result is the wet-bulb temperature in degC.

## Rust

### Get a result

This program calculates the wet-bulb temperature of air at 20 degC dry bulb, 10 degC dew point and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let res = si::t_wet_bulb_from_t_dew_point(20.0, 10.0, 101325.0)?;
    println!("wet-bulb temperature: {res:.4}");
    Ok(())
}
```

```text output
wet-bulb temperature: 14.1304
```

### Read an error

This program gives a dew point of 25 degC above the dry bulb of 20 degC, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_wet_bulb_from_t_dew_point(20.0, 25.0, 101325.0) {
        Ok(res) => println!("wet-bulb temperature: {res}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: InconsistentInputs, input: "t_dew_point" }
kind: inconsistent_inputs, input: t_dew_point
```

## C

### Get a result

This program calculates the wet-bulb temperature of air at 20 degC dry bulb, 10 degC dew point and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double res;
    int32_t code = rm_psychro_t_wet_bulb_from_t_dew_point_si(20.0, 10.0, 101325.0, &res);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("wet-bulb temperature: %.4f\n", res);
    return 0;
}
```

```text output
wet-bulb temperature: 14.1304
```

### Read an error

This program gives a dew point of 25 degC above the dry bulb of 20 degC, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "t_dew_point", "pressure"};
    double res;
    int32_t code = rm_psychro_t_wet_bulb_from_t_dew_point_si(20.0, 25.0, 101325.0, &res);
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
status code: 514
kind: inconsistent_inputs
input: 1 (t_dew_point)
```

## Python

### Get a result

This program calculates the wet-bulb temperature of air at 20 degC dry bulb, 10 degC dew point and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_dew_point": 10.0, "pressure": 101325.0}
result = psy.call("t_wet_bulb_from_t_dew_point", "si", inputs)
print(f"wet-bulb temperature: {result['t_wet_bulb']:.4f}")
```

```text output
wet-bulb temperature: 14.1304
```

### Read an error

This program gives a dew point of 25 degC above the dry bulb of 20 degC, and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_dew_point": 25.0, "pressure": 101325.0}
try:
    psy.call("t_wet_bulb_from_t_dew_point", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: InconsistentInputsError
kind: inconsistent_inputs, input: t_dew_point, status: 514, code: 2
```

## JavaScript

### Get a result

This program calculates the wet-bulb temperature of air at 20 degC dry bulb, 10 degC dew point and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_wet_bulb_from_t_dew_point", "si", { t_dry_bulb: 20, t_dew_point: 10.0, pressure: 101325 });
console.log(`wet-bulb temperature: ${result.t_wet_bulb.toFixed(4)}`);
```

```text output
wet-bulb temperature: 14.1304
```

### Read an error

This program gives a dew point of 25 degC above the dry bulb of 20 degC, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_wet_bulb_from_t_dew_point", "si", { t_dry_bulb: 20, t_dew_point: 25.0, pressure: 101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: inconsistent_inputs, input: t_dew_point, code: 2
```

## Go

### Get a result

This program calculates the wet-bulb temperature of air at 20 degC dry bulb, 10 degC dew point and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	res, err := psychro.SI.TWetBulbFromTDewPoint(20, 10.0, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("wet-bulb temperature: %.4f\n", res)
}
```

```text output
wet-bulb temperature: 14.1304
```

### Read an error

This program gives a dew point of 25 degC above the dry bulb of 20 degC, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TWetBulbFromTDewPoint(20, 25.0, 101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_dew_point` is inconsistent with the other inputs
kind: inconsistent_inputs, input: t_dew_point
```
