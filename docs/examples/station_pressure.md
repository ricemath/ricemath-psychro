# station_pressure

The function station_pressure calculates the pressure at a station from the sea-level pressure.
Its inputs are the sea-level pressure in Pa, the altitude in m and the dry-bulb temperature in degC.
Its result is the station pressure in Pa.

## Rust

### Get a result

This program calculates the pressure at 500 m from a sea-level pressure of 101325 Pa and 15 degC.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let pressure = si::station_pressure(101_325.0, 500.0, 15.0)?;
    println!("station pressure: {:.1} Pa", pressure);
    Ok(())
}
```

```text output
station pressure: 95524.6 Pa
```

### Read an error

This program gives a dry-bulb temperature that is not a number, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::station_pressure(101_325.0, 500.0, f64::NAN) {
        Ok(pressure) => println!("station pressure: {pressure} Pa"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: NonFinite, input: "t_dry_bulb" }
kind: non_finite, input: t_dry_bulb
```

## C

### Get a result

This program calculates the pressure at 500 m from a sea-level pressure of 101325 Pa and 15 degC.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double p;
    int32_t code = rm_psychro_station_pressure_si(101325.0, 500.0, 15.0, &p);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("station pressure: %.1f Pa\n", p);
    return 0;
}
```

```text output
station pressure: 95524.6 Pa
```

### Read an error

This program gives a dry-bulb temperature that is not a number, and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"sea_level_pressure", "altitude", "t_dry_bulb"};
    double p;
    int32_t code = rm_psychro_station_pressure_si(101325.0, 500.0, NAN, &p);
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
status code: 772
kind: non_finite
input: 2 (t_dry_bulb)
```

## Python

### Get a result

This program calculates the pressure at 500 m from a sea-level pressure of 101325 Pa and 15 degC.

```python run
import pyrmathpsychro as psy

result = psy.call("station_pressure", "si", {"sea_level_pressure": 101325.0, "altitude": 500.0, "t_dry_bulb": 15.0})
print(f"station pressure: {result['station_pressure']:.1f} Pa")
```

```text output
station pressure: 95524.6 Pa
```

### Read an error

This program gives a dry-bulb temperature that is not a number, and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"sea_level_pressure": 101325.0, "altitude": 500.0, "t_dry_bulb": float("nan")}
try:
    psy.call("station_pressure", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_dry_bulb, status: 772, code: 4
```

## JavaScript

### Get a result

This program calculates the pressure at 500 m from a sea-level pressure of 101325 Pa and 15 degC.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("station_pressure", "si", { sea_level_pressure: 101325, altitude: 500, t_dry_bulb: 15 });
console.log(`station pressure: ${result.station_pressure.toFixed(1)} Pa`);
```

```text output
station pressure: 95524.6 Pa
```

### Read an error

This program gives a dry-bulb temperature that is not a number, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("station_pressure", "si", { sea_level_pressure: 101325, altitude: 500, t_dry_bulb: NaN });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: t_dry_bulb, code: 4
```

## Go

### Get a result

This program calculates the pressure at 500 m from a sea-level pressure of 101325 Pa and 15 degC.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	pressure, err := psychro.SI.StationPressure(101325, 500, 15)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("station pressure: %.1f Pa\n", pressure)
}
```

```text output
station pressure: 95524.6 Pa
```

### Read an error

This program gives a dry-bulb temperature that is not a number, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.StationPressure(101325, 500, math.NaN())
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `t_dry_bulb` is not a finite number
kind: non_finite, input: t_dry_bulb
```
