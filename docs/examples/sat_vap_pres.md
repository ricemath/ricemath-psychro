# sat_vap_pres

The function sat_vap_pres calculates the saturation vapour pressure of water.
Its input is the dry-bulb temperature in degC.
Its result is the saturation vapour pressure in Pa.

## Rust

### Get a result

This program calculates the saturation vapour pressure at 20 degC.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::sat_vap_pres(20.0)?;
    println!("sat_vap_pres: {value:.2} Pa");
    Ok(())
}
```

```text output
sat_vap_pres: 2338.80 Pa
```

### Read an error

This program gives a temperature of 500 degC, which is too high, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::sat_vap_pres(500.0) {
        Ok(value) => println!("sat_vap_pres: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "t_dry_bulb" }
kind: out_of_range, input: t_dry_bulb
```

## C

### Get a result

This program calculates the saturation vapour pressure at 20 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_sat_vap_pres_si(20.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("sat_vap_pres: %.2f Pa\n", value);
    return 0;
}
```

```text output
sat_vap_pres: 2338.80 Pa
```

### Read an error

This program gives a temperature of 500 degC, which is too high, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb"};
    double value;
    int32_t code = rm_psychro_sat_vap_pres_si(500.0, &value);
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
input: 0 (t_dry_bulb)
```

## Python

### Get a result

This program calculates the saturation vapour pressure at 20 degC.

```python run
import pyrmathpsychro as psy

result = psy.call("sat_vap_pres", "si", {"t_dry_bulb": 20.0})
print(f"sat_vap_pres: {result['sat_vap_pres']:.2f} Pa")
```

```text output
sat_vap_pres: 2338.80 Pa
```

### Read an error

This program gives a temperature of 500 degC, which is too high, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("sat_vap_pres", "si", {"t_dry_bulb": 500.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: t_dry_bulb, status: 257, code: 1
```

## JavaScript

### Get a result

This program calculates the saturation vapour pressure at 20 degC.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("sat_vap_pres", "si", { t_dry_bulb: 20 });
console.log(`sat_vap_pres: ${result.sat_vap_pres.toFixed(2)} Pa`);
```

```text output
sat_vap_pres: 2338.80 Pa
```

### Read an error

This program gives a temperature of 500 degC, which is too high, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("sat_vap_pres", "si", { t_dry_bulb: 500 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: t_dry_bulb, code: 1
```

## Go

### Get a result

This program calculates the saturation vapour pressure at 20 degC.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.SatVapPres(20)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("sat_vap_pres: %.2f Pa\n", value)
}
```

```text output
sat_vap_pres: 2338.80 Pa
```

### Read an error

This program gives a temperature of 500 degC, which is too high, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.SatVapPres(500)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_dry_bulb` is out of range
kind: out_of_range, input: t_dry_bulb
```
