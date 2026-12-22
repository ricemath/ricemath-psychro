# specific_hum_from_hum_ratio

The function specific_hum_from_hum_ratio calculates the specific humidity of moist air.
Its input is the humidity ratio in kg/kg, the mass of water for each kg of dry air.
Its result is the specific humidity in kg/kg, the mass of water for each kg of moist air.

## Rust

### Get a result

This program calculates the specific humidity for a humidity ratio of 0.01 kg/kg.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::specific_hum_from_hum_ratio(0.01)?;
    println!("specific humidity: {value:.6} kg/kg");
    Ok(())
}
```

```text output
specific humidity: 0.009901 kg/kg
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg, which is below zero, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::specific_hum_from_hum_ratio(-0.01) {
        Ok(value) => println!("specific humidity: {value}"),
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

## C

### Get a result

This program calculates the specific humidity for a humidity ratio of 0.01 kg/kg.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_specific_hum_from_hum_ratio_si(0.01, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("specific humidity: %.6f kg/kg\n", value);
    return 0;
}
```

```text output
specific humidity: 0.009901 kg/kg
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg, which is below zero, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"hum_ratio"};
    double value;
    int32_t code = rm_psychro_specific_hum_from_hum_ratio_si(-0.01, &value);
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
input: 0 (hum_ratio)
```

## Python

### Get a result

This program calculates the specific humidity for a humidity ratio of 0.01 kg/kg.

```python run
import pyrmathpsychro as psy

result = psy.call("specific_hum_from_hum_ratio", "si", {"hum_ratio": 0.01})
print(f"specific humidity: {result['specific_hum']:.6f} kg/kg")
```

```text output
specific humidity: 0.009901 kg/kg
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg, which is below zero, and prints the error.

```python run
import pyrmathpsychro as psy

try:
    psy.call("specific_hum_from_hum_ratio", "si", {"hum_ratio": -0.01})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: hum_ratio, status: 257, code: 1
```

## JavaScript

### Get a result

This program calculates the specific humidity for a humidity ratio of 0.01 kg/kg.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("specific_hum_from_hum_ratio", "si", { hum_ratio: 0.01 });
console.log(`specific humidity: ${result.specific_hum.toFixed(6)} kg/kg`);
```

```text output
specific humidity: 0.009901 kg/kg
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg, which is below zero, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("specific_hum_from_hum_ratio", "si", { hum_ratio: -0.01 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: hum_ratio, code: 1
```

## Go

### Get a result

This program calculates the specific humidity for a humidity ratio of 0.01 kg/kg.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.SpecificHumFromHumRatio(0.01)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("specific humidity: %.6f kg/kg\n", value)
}
```

```text output
specific humidity: 0.009901 kg/kg
```

### Read an error

This program gives a humidity ratio of -0.01 kg/kg, which is below zero, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.SpecificHumFromHumRatio(-0.01)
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
