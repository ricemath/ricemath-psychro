# hum_ratio_from_specific_hum

The function hum_ratio_from_specific_hum converts the specific humidity of moist air to the humidity ratio.
Its input is the specific humidity as a fraction from 0 to 1, in kg of water vapour for each kg of moist air.
Its result is the humidity ratio in kg of water vapour for each kg of dry air.

## Rust

### Get a result

This program calculates the humidity ratio from 0.01 specific humidity.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let w = si::hum_ratio_from_specific_hum(0.01)?;
    println!("humidity ratio: {w:.6} kg/kg");
    Ok(())
}
```

```text output
humidity ratio: 0.010101 kg/kg
```

### Read an error

This program gives a specific humidity of 1.5 instead of a value below 1, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::hum_ratio_from_specific_hum(1.5) {
        Ok(w) => println!("humidity ratio: {w}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "specific_hum" }
kind: out_of_range, input: specific_hum
```

## C

### Get a result

This program calculates the humidity ratio from 0.01 specific humidity.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double w;
    int32_t code = rm_psychro_hum_ratio_from_specific_hum_si(0.01, &w);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("humidity ratio: %.6f kg/kg\n", w);
    return 0;
}
```

```text output
humidity ratio: 0.010101 kg/kg
```

### Read an error

This program gives a specific humidity of 1.5 instead of a value below 1, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"specific_hum"};
    double w;
    int32_t code = rm_psychro_hum_ratio_from_specific_hum_si(1.5, &w);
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
input: 0 (specific_hum)
```

## Python

### Get a result

This program calculates the humidity ratio from 0.01 specific humidity.

```python run
import pyrmathpsychro as psy

inputs = {"specific_hum": 0.01}
result = psy.call("hum_ratio_from_specific_hum", "si", inputs)
print(f"humidity ratio: {result['hum_ratio']:.6f} kg/kg")
```

```text output
humidity ratio: 0.010101 kg/kg
```

### Read an error

This program gives a specific humidity of 1.5 instead of a value below 1, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

inputs = {"specific_hum": 1.5}
try:
    psy.call("hum_ratio_from_specific_hum", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: specific_hum, status: 257, code: 0
```

## JavaScript

### Get a result

This program calculates the humidity ratio from 0.01 specific humidity.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("hum_ratio_from_specific_hum", "si", { specific_hum: 0.01 });
console.log(`humidity ratio: ${result.hum_ratio.toFixed(6)} kg/kg`);
```

```text output
humidity ratio: 0.010101 kg/kg
```

### Read an error

This program gives a specific humidity of 1.5 instead of a value below 1, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("hum_ratio_from_specific_hum", "si", { specific_hum: 1.5 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: specific_hum, code: 0
```

## Go

### Get a result

This program calculates the humidity ratio from 0.01 specific humidity.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	w, err := psychro.SI.HumRatioFromSpecificHum(0.01)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("humidity ratio: %.6f kg/kg\n", w)
}
```

```text output
humidity ratio: 0.010101 kg/kg
```

### Read an error

This program gives a specific humidity of 1.5 instead of a value below 1, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.HumRatioFromSpecificHum(1.5)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `specific_hum` is out of range
kind: out_of_range, input: specific_hum
```
