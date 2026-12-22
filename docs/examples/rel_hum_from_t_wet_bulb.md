# rel_hum_from_t_wet_bulb

The function rel_hum_from_t_wet_bulb calculates the relative humidity of moist air from its wet-bulb temperature.
Its inputs are the dry-bulb temperature in degC, the wet-bulb temperature in degC and the pressure in Pa.
Its result is the relative humidity as a fraction from 0 to 1.

## Rust

### Get a result

This program calculates the relative humidity of air at 20 degC dry bulb, 14 degC wet bulb and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let rel_hum = si::rel_hum_from_t_wet_bulb(20.0, 14.0, 101325.0)?;
    println!("relative humidity: {rel_hum:.4}");
    Ok(())
}
```

```text output
relative humidity: 0.5156
```

### Read an error

This program gives a wet bulb of 25 degC above the dry bulb of 20 degC, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::rel_hum_from_t_wet_bulb(20.0, 25.0, 101325.0) {
        Ok(rel_hum) => println!("relative humidity: {rel_hum}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: InconsistentInputs, input: "t_wet_bulb" }
kind: inconsistent_inputs, input: t_wet_bulb
```

## C

### Get a result

This program calculates the relative humidity of air at 20 degC dry bulb, 14 degC wet bulb and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_t_wet_bulb_si(20.0, 14.0, 101325.0, &rel_hum);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("relative humidity: %.4f\n", rel_hum);
    return 0;
}
```

```text output
relative humidity: 0.5156
```

### Read an error

This program gives a wet bulb of 25 degC above the dry bulb of 20 degC, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "t_wet_bulb", "pressure"};
    double rel_hum;
    int32_t code = rm_psychro_rel_hum_from_t_wet_bulb_si(20.0, 25.0, 101325.0, &rel_hum);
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
input: 1 (t_wet_bulb)
```

## Python

### Get a result

This program calculates the relative humidity of air at 20 degC dry bulb, 14 degC wet bulb and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_wet_bulb": 14.0, "pressure": 101325.0}
result = psy.call("rel_hum_from_t_wet_bulb", "si", inputs)
print(f"relative humidity: {result['rel_hum']:.4f}")
```

```text output
relative humidity: 0.5156
```

### Read an error

This program gives a wet bulb of 25 degC above the dry bulb of 20 degC, and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "t_wet_bulb": 25.0, "pressure": 101325.0}
try:
    psy.call("rel_hum_from_t_wet_bulb", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: InconsistentInputsError
kind: inconsistent_inputs, input: t_wet_bulb, status: 514, code: 2
```

## JavaScript

### Get a result

This program calculates the relative humidity of air at 20 degC dry bulb, 14 degC wet bulb and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("rel_hum_from_t_wet_bulb", "si", { t_dry_bulb: 20, t_wet_bulb: 14, pressure: 101325 });
console.log(`relative humidity: ${result.rel_hum.toFixed(4)}`);
```

```text output
relative humidity: 0.5156
```

### Read an error

This program gives a wet bulb of 25 degC above the dry bulb of 20 degC, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("rel_hum_from_t_wet_bulb", "si", { t_dry_bulb: 20, t_wet_bulb: 25, pressure: 101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: inconsistent_inputs, input: t_wet_bulb, code: 2
```

## Go

### Get a result

This program calculates the relative humidity of air at 20 degC dry bulb, 14 degC wet bulb and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	relHum, err := psychro.SI.RelHumFromTWetBulb(20, 14, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("relative humidity: %.4f\n", relHum)
}
```

```text output
relative humidity: 0.5156
```

### Read an error

This program gives a wet bulb of 25 degC above the dry bulb of 20 degC, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.RelHumFromTWetBulb(20, 25, 101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_wet_bulb` is inconsistent with the other inputs
kind: inconsistent_inputs, input: t_wet_bulb
```
