# rel_hum_from_vap_pres

The function rel_hum_from_vap_pres calculates the relative humidity of moist air from the vapour pressure.
Its inputs are the dry-bulb temperature in degC and the partial pressure of water vapour in Pa.
Its result is the relative humidity as a fraction from 0 to 1.

## Rust

### Get a result

This program calculates the relative humidity at 20 degC and 1500 Pa of vapour pressure.

```rust run
use ricemath_psychro::si;

fn main() -> Result<(), ricemath_psychro::Error> {
    let value = si::rel_hum_from_vap_pres(20.0, 1500.0)?;
    println!("relative humidity: {value:.4}");
    Ok(())
}
```

```text output
relative humidity: 0.6414
```

### Read an error

This program gives a vapour pressure of -1500 Pa, and prints the error.

```rust run
use ricemath_psychro::si;

fn main() {
    match si::rel_hum_from_vap_pres(20.0, -1500.0) {
        Ok(value) => println!("relative humidity: {value}"),
        Err(e) => {
            println!("Err: {e:?}");
            println!("kind: {}, input: {}", e.kind(), e.input());
        }
    }
}
```

```text output
Err: Error { kind: OutOfRange, input: "vap_pres" }
kind: out_of_range, input: vap_pres
```


## C

### Get a result

This program calculates the relative humidity at 20 degC and 1500 Pa of vapour pressure.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value;
    int32_t code = rm_psychro_rel_hum_from_vap_pres_si(20.0, 1500.0, &value);
    if (code != 0) {
        printf("error: code %" PRId32 "\n", code);
        return 1;
    }
    printf("relative humidity: %.4f\n", value);
    return 0;
}
```

```text output
relative humidity: 0.6414
```

### Read an error

This program gives a vapour pressure of -1500 Pa, and prints the status code and the input it names.

```c run
#include "ricemath_psychro.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    static const char *const inputs[] = {"t_dry_bulb", "vap_pres"};
    double value;
    int32_t code = rm_psychro_rel_hum_from_vap_pres_si(20.0, -1500.0, &value);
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


## Python

### Get a result

This program calculates the relative humidity at 20 degC and 1500 Pa of vapour pressure.

```python run
import pyrmathpsychro as psy

result = psy.call("rel_hum_from_vap_pres", "si", {"t_dry_bulb": 20.0, "vap_pres": 1500.0})
print(f"relative humidity: {result['rel_hum']:.4f}")
```

```text output
relative humidity: 0.6414
```

### Read an error

This program gives a vapour pressure of -1500 Pa, and prints the exception and its fields.

```python run
import pyrmathpsychro as psy

try:
    psy.call("rel_hum_from_vap_pres", "si", {"t_dry_bulb": 20.0, "vap_pres": -1500.0})
except psy.PsychroError as e:
    print(f"exception: {type(e).__name__}")
    print(f"kind: {e.kind}, input: {e.input}, status: {e.status}, code: {e.code}")
```

```text output
exception: OutOfRangeError
kind: out_of_range, input: vap_pres, status: 513, code: 1
```


## JavaScript

### Get a result

This program calculates the relative humidity at 20 degC and 1500 Pa of vapour pressure.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
const result = psy.call("rel_hum_from_vap_pres", "si", { t_dry_bulb: 20, vap_pres: 1500 });
console.log(`relative humidity: ${result.rel_hum.toFixed(4)}`);
```

```text output
relative humidity: 0.6414
```

### Read an error

This program gives a vapour pressure of -1500 Pa, and prints the error.

```js run
import { readFileSync } from "node:fs";
import { load, PsychroError } from "./psychro.js";

// The first argument is the path of the .wasm file.
const psy = await load(readFileSync(process.argv[2]));
try {
  psy.call("rel_hum_from_vap_pres", "si", { t_dry_bulb: 20, vap_pres: -1500 });
} catch (e) {
  if (!(e instanceof PsychroError)) throw e;
  console.log(`error: ${e.name}`);
  console.log(`kind: ${e.kind}, input: ${e.input}, code: ${e.code}`);
}
```

```text output
error: PsychroError
kind: out_of_range, input: vap_pres, code: 1
```


## Go

### Get a result

This program calculates the relative humidity at 20 degC and 1500 Pa of vapour pressure.

```go run
package main

import (
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	value, err := psychro.SI.RelHumFromVapPres(20, 1500)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("relative humidity: %.4f\n", value)
}
```

```text output
relative humidity: 0.6414
```

### Read an error

This program gives a vapour pressure of -1500 Pa, and prints the error.

```go run
package main

import (
	"errors"
	"fmt"

	psychro "ricemath.com/psychro"
)

func main() {
	_, err := psychro.SI.RelHumFromVapPres(20, -1500)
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
