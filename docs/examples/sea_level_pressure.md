# sea_level_pressure

The function sea_level_pressure reduces a station pressure to the pressure at sea level.
Its inputs are the station pressure in Pa, the altitude in m and the dry-bulb temperature in degC.
Its result is the pressure at sea level in Pa.

## Rust

### Get a result

This program reduces a station pressure of 95000 Pa at 500 m and 15 degC to sea level.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::sea_level_pressure(95_000.0, 500.0, 15.0)?;
    println!("sea-level pressure: {value:.1} Pa");
    Ok(())
}
```

```text output
sea-level pressure: 100768.6 Pa
```

### Read an error

This program gives a dry-bulb temperature of -300 degC, which is below absolute zero, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::sea_level_pressure(95_000.0, 500.0, -300.0) {
        Ok(value) => println!("sea-level pressure: {value}"),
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

This program reduces a station pressure of 95000 Pa at 500 m and 15 degC to sea level.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_sea_level_pressure_si(95000.0, 500.0, 15.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("sea-level pressure: %.1f Pa\n", value);
    return 0;
}
```

```text output
sea-level pressure: 100768.6 Pa
```

### Read an error

This program gives a dry-bulb temperature of -300 degC, which is below absolute zero, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"station_pressure", "altitude", "t_dry_bulb"};
    double value;
    int32_t code = rm_psychro_sea_level_pressure_si(95000.0, 500.0, -300.0, &value);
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
status code: 769
kind: out_of_range
input: 2 (t_dry_bulb)
```

## Python

### Get a result

This program reduces a station pressure of 95000 Pa at 500 m and 15 degC to sea level.

```python run
import pyrmathpsychro as psy

result = psy.call("sea_level_pressure", "si", {"station_pressure": 95000.0, "altitude": 500.0, "t_dry_bulb": 15.0})
print(f"sea-level pressure: {result['sea_level_pressure']:.1f} Pa")
```

```text output
sea-level pressure: 100768.6 Pa
```

### Read an error

This program gives a dry-bulb temperature of -300 degC, which is below absolute zero, and prints the error.

```python run
import pyrmathpsychro as psy

try:
    psy.call("sea_level_pressure", "si", {"station_pressure": 95000.0, "altitude": 500.0, "t_dry_bulb": -300.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: t_dry_bulb, status: 769, code: 1
```

## JavaScript

### Get a result

This program reduces a station pressure of 95000 Pa at 500 m and 15 degC to sea level.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("sea_level_pressure", "si", { station_pressure: 95000.0, altitude: 500.0, t_dry_bulb: 15.0 });
console.log(`sea-level pressure: ${result.sea_level_pressure.toFixed(1)} Pa`);
```

```text output
sea-level pressure: 100768.6 Pa
```

### Read an error

This program gives a dry-bulb temperature of -300 degC, which is below absolute zero, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("sea_level_pressure", "si", { station_pressure: 95000.0, altitude: 500.0, t_dry_bulb: -300.0 });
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

This program reduces a station pressure of 95000 Pa at 500 m and 15 degC to sea level.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.SeaLevelPressure(95000, 500, 15)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("sea-level pressure: %.1f Pa\n", value)
}
```

```text output
sea-level pressure: 100768.6 Pa
```

### Read an error

This program gives a dry-bulb temperature of -300 degC, which is below absolute zero, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.SeaLevelPressure(95000, 500, -300)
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
