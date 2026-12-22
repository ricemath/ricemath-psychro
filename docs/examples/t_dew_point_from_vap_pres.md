# t_dew_point_from_vap_pres

This function calculates dew-point temperature from dry-bulb temperature and water vapour partial pressure.
Its inputs use degC and Pa, and its result uses degC.
The result does not exceed the dry-bulb temperature.

## Rust

### Get a result

This program uses 20 degC dry-bulb temperature and 1200 Pa vapour pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let dew_point = si::t_dew_point_from_vap_pres(20.0, 1200.0);
    println!("dew-point temperature: {:.3} degC", dew_point?);
    Ok(())
}
```

```text output
dew-point temperature: 9.656 degC
```

### Read an error

This program sets the vapour pressure to -1 Pa.

```rust run
use ricemath_psychro::si;

fn main() {
    let result = si::t_dew_point_from_vap_pres(20.0, -1.0);
    println!("{result:?}");
    if let Err(e) = result {
        println!("kind: {}, input: {}", e.kind(), e.input());
    }
}
```

```text output
Err(Error { kind: OutOfRange, input: "vap_pres" })
kind: out_of_range, input: vap_pres
```

### Use f32

This program uses the same inputs with the f32 form.

```rust run
use ricemath_psychro::si32;

fn main() -> Result<(), ricemath_psychro::Error> {
    let dew_point = si32::t_dew_point_from_vap_pres(20.0, 1200.0);
    println!("dew-point temperature: {:.3} degC", dew_point?);
    Ok(())
}
```

```text output
dew-point temperature: 9.656 degC
```

## C

### Get a result

This program uses 20 degC dry-bulb temperature and 1200 Pa vapour pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double dew_point;
    int32_t code = rm_psychro_t_dew_point_from_vap_pres_si(20.0, 1200.0, &dew_point);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", dew_point);
    return 0;
}
```

```text output
dew-point temperature: 9.656 degC
```

### Read an error

This program sets the vapour pressure to -1 Pa.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "vap_pres"};
    double dew_point;
    int32_t code = rm_psychro_t_dew_point_from_vap_pres_si(20.0, -1.0, &dew_point);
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
input: 1 (vap_pres)
```

### Use f32

This program uses the same inputs with the f32 form.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    float dew_point;
    int32_t code = rm_psychro_t_dew_point_from_vap_pres_si_f32(20.0f, 1200.0f, &dew_point);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("dew-point temperature: %.3f degC\n", dew_point);
    return 0;
}
```

```text output
dew-point temperature: 9.656 degC
```

## Python

### Get a result

This program uses 20 degC dry-bulb temperature and 1200 Pa vapour pressure.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "vap_pres": 1200.0}
result = psy.call("t_dew_point_from_vap_pres", "si", inputs)
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 9.656 degC
```

### Read an error

This program sets the vapour pressure to -1 Pa.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "vap_pres": -1.0}
try:
    psy.call("t_dew_point_from_vap_pres", "si", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: vap_pres, status: 513, code: 1
function: t_dew_point_from_vap_pres, variant: si
```

### Use f32

This program uses the same inputs with the f32 form.

```python run
import pyrmathpsychro as psy

inputs = {"t_dry_bulb": 20.0, "vap_pres": 1200.0}
result = psy.call32("t_dew_point_from_vap_pres", "si", inputs)
print(f"dew-point temperature: {result['t_dew_point']:.3f} degC")
```

```text output
dew-point temperature: 9.656 degC
```

## JavaScript

### Get a result

This program uses 20 degC dry-bulb temperature and 1200 Pa vapour pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_dew_point_from_vap_pres", "si", {"t_dry_bulb": 20.0, "vap_pres": 1200.0});
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 9.656 degC
```

### Read an error

This program sets the vapour pressure to -1 Pa.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_dew_point_from_vap_pres", "si", {"t_dry_bulb": 20.0, "vap_pres": -1.0});
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: vap_pres, code: 1
function: t_dew_point_from_vap_pres, variant: si
```

### Use f32

This program uses the same inputs with the f32 form.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call32("t_dew_point_from_vap_pres", "si", {"t_dry_bulb": 20.0, "vap_pres": 1200.0});
console.log(`dew-point temperature: ${result.t_dew_point.toFixed(3)} degC`);
```

```text output
dew-point temperature: 9.656 degC
```

## Go

### Get a result

This program uses 20 degC dry-bulb temperature and 1200 Pa vapour pressure.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	dewPoint, err := psychro.SI.TDewPointFromVapPres(20.0, 1200.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", dewPoint)
}
```

```text output
dew-point temperature: 9.656 degC
```

### Read an error

This program sets the vapour pressure to -1 Pa.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.TDewPointFromVapPres(20.0, -1.0)
	var e *psychro.Error
	if errors.As(err, &e) {
		fmt.Println("error:", e)
		fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
	}
}
```

```text output
error: input `vap_pres` is out of range
kind: out_of_range, input: vap_pres
```

### Use f32

This program uses the same inputs with the f32 form.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	dewPoint, err := psychro.SI32.TDewPointFromVapPres(20.0, 1200.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("dew-point temperature: %.3f degC\n", dewPoint)
}
```

```text output
dew-point temperature: 9.656 degC
```
