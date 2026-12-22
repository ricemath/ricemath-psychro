# sat_air_enthalpy

The function sat_air_enthalpy calculates the enthalpy of saturated moist air.
Its inputs are the dry-bulb temperature in degC and the pressure in Pa.
Its result is the enthalpy of the saturated air in J/kg of dry air.

## Rust

### Get a result

This program calculates the enthalpy of saturated air at 20 degC and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::sat_air_enthalpy(20.0, 101325.0)?;
    println!("saturated enthalpy: {value:.1} J/kg");
    Ok(())
}
```

```text output
saturated enthalpy: 57419.0 J/kg
```

### Read an error

This program gives a pressure of -101325 Pa, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::sat_air_enthalpy(20.0, -101325.0) {
        Ok(value) => println!("saturated enthalpy: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "pressure" }
kind: out_of_range, input: pressure
```


## C

### Get a result

This program calculates the enthalpy of saturated air at 20 degC and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_sat_air_enthalpy_si(20.0, 101325.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("saturated enthalpy: %.1f J/kg\n", value);
    return 0;
}
```

```text output
saturated enthalpy: 57419.0 J/kg
```

### Read an error

This program gives a pressure of -101325 Pa, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "pressure"};
    double value;
    int32_t code = rm_psychro_sat_air_enthalpy_si(20.0, -101325.0, &value);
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
status code: 513
kind: out_of_range
input: 1 (pressure)
```


## Python

### Get a result

This program calculates the enthalpy of saturated air at 20 degC and 101325 Pa.

```python run
import pyrmathpsychro as psy

result = psy.call("sat_air_enthalpy", "si", {"t_dry_bulb": 20.0, "pressure": 101325.0})
print(f"saturated enthalpy: {result['sat_air_enthalpy']:.1f} J/kg")
```

```text output
saturated enthalpy: 57419.0 J/kg
```

### Read an error

This program gives a pressure of -101325 Pa, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("sat_air_enthalpy", "si", {"t_dry_bulb": 20.0, "pressure": -101325.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: pressure, status: 513, code: 1
```


## JavaScript

### Get a result

This program calculates the enthalpy of saturated air at 20 degC and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("sat_air_enthalpy", "si", { t_dry_bulb: 20, pressure: 101325 });
console.log(`saturated enthalpy: ${result.sat_air_enthalpy.toFixed(1)} J/kg`);
```

```text output
saturated enthalpy: 57419.0 J/kg
```

### Read an error

This program gives a pressure of -101325 Pa, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("sat_air_enthalpy", "si", { t_dry_bulb: 20, pressure: -101325 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: pressure, code: 1
```


## Go

### Get a result

This program calculates the enthalpy of saturated air at 20 degC and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.SatAirEnthalpy(20, 101325)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("saturated enthalpy: %.1f J/kg\n", value)
}
```

```text output
saturated enthalpy: 57419.0 J/kg
```

### Read an error

This program gives a pressure of -101325 Pa, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.SatAirEnthalpy(20, -101325)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `pressure` is out of range
kind: out_of_range, input: pressure
```
