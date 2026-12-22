# t_rankine_from_t_fahrenheit

The function t_rankine_from_t_fahrenheit converts a temperature from degF to degR.
Its input is the temperature in degF.
Its result is the temperature in degR.

## Rust

### Get a result

Convert a temperature of 77 degF to degR.

```rust run
use ricemath_psychro::ip;

fn main() -> Result<(), ricemath_psychro::Error> {
    let t_rankine = ip::t_rankine_from_t_fahrenheit(77.0)?;
    println!("temperature: {t_rankine:.2} degR");
    Ok(())
}
```

```text output
temperature: 536.67 degR
```

### Read an error

This program gives NaN as the temperature.

```rust run
use ricemath_psychro::ip;

fn main() {
    let result = ip::t_rankine_from_t_fahrenheit(f64::NAN);
    println!("{result:?}");
    let e = result.expect_err("invalid input must fail");
    println!("kind: {}, input: {}", e.kind(), e.input());
}
```

```text output
Err(Error { kind: NonFinite, input: "t_fahrenheit" })
kind: non_finite, input: t_fahrenheit
```

## C

### Get a result

Convert a temperature of 77 degF to degR.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double t_rankine;
    int32_t code = rm_psychro_t_rankine_from_t_fahrenheit_ip(77.0, &t_rankine);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("temperature: %.2f degR\n", t_rankine);
    return 0;
}
```

```text output
temperature: 536.67 degR
```

### Read an error

This program gives NaN as the temperature.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <math.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_fahrenheit"};
    double t_rankine;
    int32_t code = rm_psychro_t_rankine_from_t_fahrenheit_ip(NAN, &t_rankine);
    if (code == 0) return 1;
    int32_t input = code / 256 - 1;
    printf("status code: %" PRId32 "\n", code);
    printf("kind: %s\n", rm_psychro_error_kind_name(code));
    if (input < 0 || input >= 1) return 1;
    printf("input: %s\n", inputs[input]);
    return 0;
}
```

```text output
status code: 260
kind: non_finite
input: t_fahrenheit
```

## Python

### Get a result

Convert a temperature of 77 degF to degR.

```python run
import pyrmathpsychro as psy

result = psy.call("t_rankine_from_t_fahrenheit", "ip", {"t_fahrenheit": 77.0})
print(f"temperature: {result['t_rankine']:.2f} degR")
```

```text output
temperature: 536.67 degR
```

### Read an error

This program gives NaN as the temperature.

```python run
import pyrmathpsychro as psy

inputs = {"t_fahrenheit": float("nan")}
try:
    psy.call("t_rankine_from_t_fahrenheit", "ip", inputs)
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
    print(f"function: {e.function}, variant: {e.variant}")
else:
    raise AssertionError("invalid input must fail")
```

```text output
exception: NonFiniteError
kind: non_finite, input: t_fahrenheit, status: 260, code: 4
function: t_rankine_from_t_fahrenheit, variant: ip
```

## JavaScript

### Get a result

Convert a temperature of 77 degF to degR.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("t_rankine_from_t_fahrenheit", "ip", { t_fahrenheit: 77.0 });
console.log(`temperature: ${result.t_rankine.toFixed(2)} degR`);
```

```text output
temperature: 536.67 degR
```

### Read an error

This program gives NaN as the temperature.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("t_rankine_from_t_fahrenheit", "ip", { t_fahrenheit: NaN });
  throw new Error("invalid input must fail");
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
  console.log(`function: ${e.fn}, variant: ${e.variant}`);
}
```

```text output
error: PsychroError
kind: non_finite, input: t_fahrenheit, code: 4
function: t_rankine_from_t_fahrenheit, variant: ip
```

## Go

### Get a result

Convert a temperature of 77 degF to degR.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	tRankine, err := psychro.TRankineFromTFahrenheit(77.0)
	if err != nil {
		panic(err)
	}
	fmt.Printf("temperature: %.2f degR\n", tRankine)
}
```

```text output
temperature: 536.67 degR
```

### Read an error

This program gives NaN as the temperature.

```go run
package main

import (
	"errors"
	"fmt"
	"math"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.TRankineFromTFahrenheit(math.NaN())
	var e *psychro.Error
	if !errors.As(err, &e) {
		panic("expected a psychro error")
	}
	fmt.Println("error:", e)
	fmt.Printf("kind: %v, input: %s\n", e.Kind, e.Input)
}
```

```text output
error: input `t_fahrenheit` is not a finite number
kind: non_finite, input: t_fahrenheit
```
