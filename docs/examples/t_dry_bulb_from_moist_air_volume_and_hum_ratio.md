# t_dry_bulb_from_moist_air_volume_and_hum_ratio

The function t_dry_bulb_from_moist_air_volume_and_hum_ratio calculates the dry-bulb temperature from moist-air specific volume, humidity ratio, and pressure.
Its inputs are specific volume in m3/kg of dry air, humidity ratio in kg/kg, and total pressure in Pa.
Its result is the dry-bulb temperature in degC.

## Rust

### Get a result

This program uses 0.86 m3/kg of dry air, a humidity ratio of 0.01 kg/kg, and 101325 Pa.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let temperature = si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.86, 0.01, 101325.0)?;
    println!("temperature: {temperature:.6} degC");
    Ok(())
}
```

```text output
temperature: 25.623669 degC
```

### Read an error

This program gives zero for pressure and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.86, 0.01, 0.0) {
        Ok(temperature) => println!("temperature: {temperature:.6} degC"),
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

### Use f32

This program uses the same inputs with f32 precision.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let temperature = si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.86, 0.01, 101325.0)?;
    println!("temperature: {temperature:.6} degC");
    Ok(())
}
```

```text output
temperature: 25.623674 degC
```

## C

### Get a result

This program uses 0.86 m3/kg of dry air, a humidity ratio of 0.01 kg/kg, and 101325 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 101325.0, &temperature);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degC\n", temperature);
    return 0;
}
```

```text output
temperature: 25.623669 degC
```

### Read an error

This program gives zero for pressure and prints the error.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"volume", "hum_ratio", "pressure"};
    double temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si(0.86, 0.01, 0.0, &temperature);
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
input: 2 (pressure)
```

### Use f32

This program uses the same inputs with f32 precision.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float temperature = 0;
    int32_t code = rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_si_f32(0.86f, 0.01f, 101325.0f, &temperature);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.6f degC\n", (double)temperature);
    return 0;
}
```

```text output
temperature: 25.623674 degC
```

## Python

### Get a result

This program uses 0.86 m3/kg of dry air, a humidity ratio of 0.01 kg/kg, and 101325 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"volume": 0.86, "hum_ratio": 0.01, "pressure": 101325.0}
result = psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", inputs)
print(f"temperature: {result['t_dry_bulb']:.6f} degC")
```

```text output
temperature: 25.623669 degC
```

### Read an error

This program gives zero for pressure and prints the error.

```python run
import pyrmathpsychro as psy

inputs = {"volume": 0.86, "hum_ratio": 0.01, "pressure": 0.0}
try:
    psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: pressure, status: 769, code: 1
```

### Use f32

This program uses the same inputs with f32 precision.

```python run
import pyrmathpsychro as psy

inputs = {"volume": 0.86, "hum_ratio": 0.01, "pressure": 101325.0}
result = psy.call32("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", inputs)
print(f"temperature: {result['t_dry_bulb']:.6f} degC")
```

```text output
temperature: 25.623674 degC
```

## JavaScript

### Get a result

This program uses 0.86 m3/kg of dry air, a humidity ratio of 0.01 kg/kg, and 101325 Pa.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", { volume: 0.86, hum_ratio: 0.01, pressure: 101325.0 });
console.log(`temperature: ${result.t_dry_bulb.toFixed(6)} degC`);
```

```text output
temperature: 25.623669 degC
```

### Read an error

This program gives zero for pressure and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", { volume: 0.86, hum_ratio: 0.01, pressure: 0.0 });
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

### Use f32

This program uses the same inputs with f32 precision.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_dry_bulb_from_moist_air_volume_and_hum_ratio", "si", { volume: 0.86, hum_ratio: 0.01, pressure: 101325.0 });
console.log(`temperature: ${result.t_dry_bulb.toFixed(6)} degC`);
```

```text output
temperature: 25.623674 degC
```

## Go

### Get a result

This program uses 0.86 m3/kg of dry air, a humidity ratio of 0.01 kg/kg, and 101325 Pa.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	temperature, err := psychro.SI.TDryBulbFromMoistAirVolumeAndHumRatio(0.86, 0.01, 101325.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.6f degC\n", temperature)
}
```

```text output
temperature: 25.623669 degC
```

### Read an error

This program gives zero for pressure and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDryBulbFromMoistAirVolumeAndHumRatio(0.86, 0.01, 0.0)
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

### Use f32

This program uses the same inputs with f32 precision.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	temperature, err := psychro.SI32.TDryBulbFromMoistAirVolumeAndHumRatio(0.86, 0.01, 101325.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("temperature: %.6f degC\n", temperature)
}
```

```text output
temperature: 25.623674 degC
```
