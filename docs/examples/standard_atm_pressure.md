# standard_atm_pressure

The function standard_atm_pressure calculates the pressure of the standard atmosphere at an altitude.
Its input is the altitude in m.
Its result is the pressure in Pa.
The function returns an error when the altitude is too high for the model.

## Rust

### Get a result

This program calculates the pressure of the standard atmosphere at 1500 m.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::standard_atm_pressure(1500.0)?;
    println!("pressure: {value:.1} Pa");
    Ok(())
}
```

```text output
pressure: 84555.9 Pa
```

### Read an error

This program gives an altitude of 50000 m, which is too high, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::standard_atm_pressure(50_000.0) {
        Ok(value) => println!("pressure: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "altitude" }
kind: out_of_range, input: altitude
```

## C

### Get a result

This program calculates the pressure of the standard atmosphere at 1500 m.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_standard_atm_pressure_si(1500.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("pressure: %.1f Pa\n", value);
    return 0;
}
```

```text output
pressure: 84555.9 Pa
```

### Read an error

This program gives an altitude of 50000 m, which is too high, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"altitude"};
    double value;
    int32_t code = rm_psychro_standard_atm_pressure_si(50000.0, &value);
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
status code: 257
kind: out_of_range
input: 0 (altitude)
```

## Python

### Get a result

This program calculates the pressure of the standard atmosphere at 1500 m.

```python run
import pyrmathpsychro as psy

result = psy.call("standard_atm_pressure", "si", {"altitude": 1500.0})
print(f"pressure: {result['standard_atm_pressure']:.1f} Pa")
```

```text output
pressure: 84555.9 Pa
```

### Read an error

This program gives an altitude of 50000 m, which is too high, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("standard_atm_pressure", "si", {"altitude": 50000.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: altitude, status: 257, code: 1
```

## JavaScript

### Get a result

This program calculates the pressure of the standard atmosphere at 1500 m.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("standard_atm_pressure", "si", { altitude: 1500 });
console.log(`pressure: ${result.standard_atm_pressure.toFixed(1)} Pa`);
```

```text output
pressure: 84555.9 Pa
```

### Read an error

This program gives an altitude of 50000 m, which is too high, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("standard_atm_pressure", "si", { altitude: 50000 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: altitude, code: 1
```

## Go

### Get a result

This program calculates the pressure of the standard atmosphere at 1500 m.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.StandardAtmPressure(1500)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("pressure: %.1f Pa\n", value)
}
```

```text output
pressure: 84555.9 Pa
```

### Read an error

This program gives an altitude of 50000 m, which is too high, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"


	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.StandardAtmPressure(50000)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `altitude` is out of range
kind: out_of_range, input: altitude
```
