# Numbers with an uncertainty

## Start with a plain number

Use the ordinary call when you need a calculated value. At 25 degC,
`si::sat_vap_pres(25.0)` gives saturation vapour pressure in Pa.
`si::calc_from_rel_hum(25.0, 0.5, 101_325.0)` gives a complete moist-air state.
Relative humidity 0.5 means 50 percent.

## Without uncertainty nothing changes

The plain call keeps its signature, type hints, error messages, return type,
result bits and speed. There is no new argument and nothing more to install.
You can use every plain function without reading the rest of this page.

## When to include uncertainty

Use a measured number when you know how much a measurement can vary.
A measured number holds a value and `std_dev`, its standard deviation.
A temperature of 25 degC with `std_dev` 0.1 means 25 +/- 0.1 degC at one
standard deviation. It is not a hard bound or a guaranteed confidence interval.
The standard deviation has the input's unit; for temperature it is a difference.
An exact input has `std_dev` 0. All exact inputs give an output standard deviation
of 0. A negative, infinite or NaN `std_dev` is an error naming `std_dev`.

Replace each input with a measured number, in the same order as the plain call.
The result's value has exactly the same bits as the plain result.
The examples below use SI units. Use `ip` for IP units and `si32` or `ip32`
for 32-bit numbers where the language provides them. Batch calls take plain numbers only.

## Rust

The first block is plain. The second adds measured inputs. Both calculate
saturation pressure and a complete state; we print the humidity ratio of that state.

```rust run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_psychro::si;
    let pressure = si::sat_vap_pres(25.0)?;
    let state = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
    println!("{pressure:.3} Pa; {:.6} kg/kg", state.hum_ratio);
    Ok(())
}
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

```rust run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_psychro::{si, Measured};
    let t = Measured::new(25.0, 0.1)?;
    let rh = Measured::new(0.5, 0.01)?;
    let pressure = si::sat_vap_pres_u(t)?;
    let state = si::calc_from_rel_hum_u(t, rh, Measured::exact(101_325.0))?;
    let humidity = state.hum_ratio?;
    println!("{:.3} +/- {:.3} Pa; {:.6} +/- {:.6} kg/kg",
        pressure.value, pressure.std_dev, humidity.value, humidity.std_dev);
    Ok(())
}
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

Read `result.warning` even on success. `WarningKind::NearLimit` names the input
in `warning.input`. Each field of a measured state is a `Result`; read the reason
before using a field that is unavailable.

## JavaScript

The inputs count as independent. Plain calls come first; measured calls use
`{ value, stdDev }` in the same positions. No extra package is needed.

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";
const psy = await load(readFileSync(process.argv[2]));
const si = psy.f64.si;
const pressure = si.sat_vap_pres(25);
const state = si.calc_from_rel_hum(25, 0.5, 101325);
console.log(`${pressure.toFixed(3)} Pa; ${state[0].toFixed(6)} kg/kg`);
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

```js run
import { readFileSync } from "node:fs";
import { load } from "./psychro.js";
const psy = await load(readFileSync(process.argv[2]));
const si = psy.f64.si;
const t = { value: 25, stdDev: 0.1 };
const rh = { value: 0.5, stdDev: 0.01 };
const pressure = si.sat_vap_pres(t);
const state = si.calc_from_rel_hum(t, rh, { value: 101325, stdDev: 0 });
console.log(`${pressure.value.toFixed(3)} +/- ${pressure.stdDev.toFixed(3)} Pa; ${state[0].value.toFixed(6)} +/- ${state[0].stdDev.toFixed(6)} kg/kg`);
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

A warning appears through `console.warn` as `near_limit: …` and in `warnings`.
An unavailable record has `value: null` and `stdDev: null`; the result's
`unavailable` mapping gives the reason. A single unavailable output throws.

## Go

Use the `U` suffix for measured inputs. Both calls return an error as their
second return value. Check it before reading the result.

```go run
package main
import (
    "fmt"
    psy "ricemath.com/psychro"
)
func main() {
    p, err := psy.SI.SatVapPres(25)
    if err != nil { panic(err) }
    s, err := psy.SI.CalcFromRelHum(25, 0.5, 101325)
    if err != nil { panic(err) }
    fmt.Printf("%.3f Pa; %.6f kg/kg\n", p, s.HumRatio)
}
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

```go run
package main
import (
    "fmt"
    psy "ricemath.com/psychro"
)
func main() {
    t := psy.Measured{Value:25, StdDev:0.1}
    rh := psy.Measured{Value:0.5, StdDev:0.01}
    p, err := psy.SI.SatVapPresU(t)
    if err != nil { panic(err) }
    s, err := psy.SI.CalcFromRelHumU(t, rh, psy.Measured{Value:101325})
    if err != nil { panic(err) }
    fmt.Printf("%.3f +/- %.3f Pa; %.6f +/- %.6f kg/kg\n", p.Value, p.StdDev, s.HumRatio.Value, s.HumRatio.StdDev)
}
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

Read `Warning` on the result and `Err` on the state for each unavailable field.
A warning says `near_limit` and names the input; an unavailable field has a reason.

## C

Use `_u` with `rm_measured`. Always read each output’s `note`: call
`rm_psychro_note_text(note)` for `near_limit: t_dry_bulb`, or the reason
an output is unavailable. Note kind 2 means unavailable; do not use its NaN
numeric fields. `_propagate` accepts a row-major correlation matrix.

Plain:

```c run
#include <stdio.h>
#include "ricemath_psychro.h"
int main(void) {
    double p, h, wet, dew, vap, enthalpy, volume, degree;
    if (rm_psychro_sat_vap_pres_si(25, &p)) return 1;
    if (rm_psychro_calc_from_rel_hum_si(25, .5, 101325,
        &h, &wet, &dew, &vap, &enthalpy, &volume, &degree)) return 1;
    printf("%.3f Pa; %.6f kg/kg\n", p, h);
    return 0;
}
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

With an uncertainty:

```c run
#include <stdio.h>
#include "ricemath_psychro_uncertain.h"
int main(void) {
    rm_measured t = {25, .1}, rh = {.5, .01}, pressure = {101325, 0};
    rm_measured_out p, h, wet, dew, vap, enthalpy, volume, degree;
    if (rm_psychro_sat_vap_pres_si_u(t, &p)) return 1;
    if (rm_psychro_calc_from_rel_hum_si_u(t, rh, pressure,
        &h, &wet, &dew, &vap, &enthalpy, &volume, &degree)) return 1;
    printf("%.3f +/- %.3f Pa; %.6f +/- %.6f kg/kg\n", p.value, p.std_dev, h.value, h.std_dev);
    return 0;
}
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

## Python

Keep the same call. Your application supplies a measured type with `nominal`,
`std_dev` and arithmetic operators. No uncertainty package is required. The
small class below retains shared sources; your own type can do this too.
`NearLimitWarning: near_limit: t_dry_bulb (…)` is a Python warning. A jump
makes a field `None`; `result.unavailable` maps field names to reasons.
A single unavailable output raises `PsychroError`. A `covariance(other)` method
or a module-level `covariance(x, y)` function supplies linked inputs.

Plain:

```python run
import pyrmathpsychro as psy
p = psy.call("sat_vap_pres", "si", {"t_dry_bulb": 25.0})["vap_pres"]
s = psy.call("calc_from_rel_hum", "si", {"t_dry_bulb": 25.0, "rel_hum": 0.5, "pressure": 101325.0})
print(f"{p:.3f} Pa; {s['hum_ratio']:.6f} kg/kg")
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

With an uncertainty:

```python run
import math

class Reading:
    """A small caller-owned number for independent inputs in this example."""
    def __init__(self, nominal, std_dev, slopes=None):
        self.nominal, self.std_dev = nominal, std_dev
        self.slopes = {object(): std_dev} if slopes is None else slopes
    def __add__(self, other):
        if not isinstance(other, Reading):
            other = Reading(other, 0, {})
        slopes = self.slopes.copy()
        for key, value in other.slopes.items():
            slopes[key] = slopes.get(key, 0) + value
        return Reading(self.nominal + other.nominal, math.hypot(*slopes.values()), slopes)
    __radd__ = __add__
    def __mul__(self, factor):
        return Reading(self.nominal * factor, self.std_dev * abs(factor),
                       {key: factor * value for key, value in self.slopes.items()})
    __rmul__ = __mul__
    def __sub__(self, other):
        return self + other * -1
    def covariance(self, other):
        return sum(value * getattr(other, "slopes", {}).get(key, 0)
                   for key, value in self.slopes.items())

import pyrmathpsychro as psy
t = Reading(25.0, 0.1)
rh = Reading(0.5, 0.01)
p = psy.call("sat_vap_pres", "si", {"t_dry_bulb": t})["vap_pres"]
s = psy.call("calc_from_rel_hum", "si", {"t_dry_bulb": t, "rel_hum": rh, "pressure": Reading(101325.0, 0)})
h = s["hum_ratio"]
print(f"{p.nominal:.3f} +/- {p.std_dev:.3f} Pa; {h.nominal:.6f} +/- {h.std_dev:.6f} kg/kg")
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

## Java

Java has measured overloads under the same names. `warnings()` lists
`near_limit` messages; Java also sends them to its logger. Read `isAvailable()`
before `value()` or `stdDev()`. `unavailableReason()` explains a missing field.
The `Propagate` forms accept a correlation matrix. Single-output jumps throw
`PsychroException`.

Plain:

```java run
import com.ricemath.psychro.Psychro;
public class GuideExample {
    public static void main(String[] args) {
        double p = Psychro.satVapPresSi(25.0);
        var s = Psychro.calcFromRelHumSi(25.0, 0.5, 101325.0);
        System.out.printf(java.util.Locale.ROOT, "%.3f Pa; %.6f kg/kg%n", p, s.humRatio());
    }
}
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

With an uncertainty:

```java run
import com.ricemath.psychro.Psychro;
import com.ricemath.psychro.Measured;
public class GuideExample {
    public static void main(String[] args) {
        var t = new Measured(25.0, 0.1);
        var rh = new Measured(0.5, 0.01);
        var p = Psychro.satVapPresSi(t);
        var s = Psychro.calcFromRelHumSi(t, rh, Measured.exact(101325.0));
        var h = s.humRatio();
        System.out.printf(java.util.Locale.ROOT, "%.3f +/- %.3f Pa; %.6f +/- %.6f kg/kg%n",
                          p.value(), p.stdDev(), h.value(), h.stdDev());
    }
}
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

## Fortran

Use the same name with `measured` inputs and `measured_result` outputs.
Always read `psychro_note_text(result)`: it shows `near_limit: t_dry_bulb`
or an unavailable reason. A note kind of 2 marks an unavailable field.
The optional `correlation` matrix follows input order. Single-output jumps
return a nonzero status.

Plain:

```fortran run
program guide_example
    use ricemath_psychro
    implicit none
    real(c_double) :: p, h, wet, dew, vap, enthalpy, volume, degree
    integer(c_int32_t) :: code
    code = psychro_sat_vap_pres_si(25.0_c_double, p)
    if (code /= 0) stop 1
    code = psychro_calc_from_rel_hum_si(25.0_c_double, 0.5_c_double, 101325.0_c_double, &
        h, wet, dew, vap, enthalpy, volume, degree)
    if (code /= 0) stop 1
    write(*,'(F8.3,A,F8.6,A)') p, ' Pa; ', h, ' kg/kg'
end program
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

With an uncertainty:

```fortran run
program guide_example
    use ricemath_psychro
    implicit none
    type(measured) :: t, rh, pressure
    type(measured_result) :: p, h, wet, dew, vap, enthalpy, volume, degree
    integer(c_int32_t) :: code
    t = measured(25.0_c_double, 0.1_c_double)
    rh = measured(0.5_c_double, 0.01_c_double)
    pressure = measured(101325.0_c_double, 0.0_c_double)
    code = psychro_sat_vap_pres_si(t, p)
    if (code /= 0) stop 1
    code = psychro_calc_from_rel_hum_si(t, rh, pressure, h, wet, dew, vap, enthalpy, volume, degree)
    if (code /= 0) stop 1
    write(*,'(F8.3,A,F6.3,A,F8.6,A,F8.6,A)') &
        p%value, ' +/- ', p%std_dev, ' Pa; ', h%value, ' +/- ', h%std_dev, ' kg/kg'
end program
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

## Ada

Use the same name with `Measured` records. Check `Status` and read `Image`
and `Note`, even on success. `Image` shows `near_limit: t_dry_bulb`.
Check `Available` before reading `Value` or `Std_Dev`; an unavailable field
has a reason in `Image`. An optional `Links` matrix supplies correlations.
Single-output jumps return an error value.

Plain:

```ada run
with Ada.Text_IO;
with Ricemath_Psychro.Si_Units;
procedure Guide_Example is
   package Si is new Ricemath_Psychro.Si_Units (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   P : constant Si.Value := Si.Sat_Vap_Pres (25.0);
   S : constant Si.State := Si.Calc_From_Rel_Hum (25.0, 0.5, 101325.0);
begin
   if not P.Ok or else not S.Ok then raise Program_Error; end if;
   Numbers.Put (P.Data, Fore => 1, Aft => 3, Exp => 0);
   Ada.Text_IO.Put (" Pa; ");
   Numbers.Put (S.Hum_Ratio, Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.Put_Line (" kg/kg");
end Guide_Example;
```
```text output
3169.216 Pa; 0.009881 kg/kg
```

With an uncertainty:

```ada run
with Ada.Text_IO;
with Ricemath_Psychro.Si_Units;
procedure Guide_Example is
   package Si is new Ricemath_Psychro.Si_Units (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);
   T : constant Si.Measured := (25.0, 0.1);
   P : constant Si.Measured_Result := Si.Sat_Vap_Pres (T);
   S : constant Si.Measured_State := Si.Calc_From_Rel_Hum (T, (0.5, 0.01), (101325.0, 0.0));
begin
   if not P.Available or else not S.Hum_Ratio.Available then raise Program_Error; end if;
   Numbers.Put (P.Value, Fore => 1, Aft => 3, Exp => 0);
   Ada.Text_IO.Put (" +/- ");
   Numbers.Put (P.Std_Dev, Fore => 1, Aft => 3, Exp => 0);
   Ada.Text_IO.Put (" Pa; ");
   Numbers.Put (S.Hum_Ratio.Value, Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.Put (" +/- ");
   Numbers.Put (S.Hum_Ratio.Std_Dev, Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.Put_Line (" kg/kg");
end Guide_Example;
```
```text output
3169.216 +/- 18.893 Pa; 0.009881 +/- 0.000209 kg/kg
```

## Warnings, corners and unavailable outputs

A `near_limit` warning means that nominal +/- 2 standard deviations reaches
outside an input's range. The full result is returned. A nominal value outside
the range is an error, just as in the plain call. Always show the warning to the
person who uses the result.

A seam is a place where the formula changes. Near a corner, the larger +/- is
given, with a `near_limit` warning. The calculation compares the full gradient
on each side, including every combination when several seams are near.
It never mixes slopes from different sides. It calculates the step `s` across
the seam at run time. If `s` is at most 0.01 times the largest standard deviation
`u`, the reported standard deviation is `u + s`; the selected gradient is scaled
by `(u + s) / u` when `u` is nonzero.

A larger step is a jump: that output is unavailable, with a reason.
The wet-bulb equations change at freezing. At 2 degC and relative humidity 0.69,
a state can keep its humidity ratio while its wet bulb is unavailable.
Do not display a +/- for that wet bulb. Keep the other outputs and show the
reason. Check the measurements, reduce uncertainty only if justified by better
data, or use a model that handles the change of phase. A single-output function,
or a call with no output left, returns an error.

```rust run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_psychro::{si, Measured};
    let corner = si::sat_vap_pres_u(Measured::new(0.01, 0.1)?)?;
    let warning = corner.warning.ok_or("missing corner warning")?;
    println!("{:?}: {}", warning.kind, warning.input);
    let state = si::calc_from_rel_hum_u(
        Measured::new(2.0, 0.05)?, Measured::new(0.69, 0.01)?,
        Measured::exact(101_325.0))?;
    println!("humidity available: {}; wet bulb unavailable: {}",
        state.hum_ratio.is_ok(), state.t_wet_bulb.is_err());
    Ok(())
}
```
```text output
NearLimit: ice/water saturation pressure at the triple point
humidity available: true; wet bulb unavailable: true
```

## Correlated inputs and first-order limits

Inputs are independent when no correlation matrix is supplied. If two sensors
share an error source, include their correlation. A correlation matrix follows
input order, is symmetric, has ones on its diagonal and must be positive
semidefinite. Each entry is between -1 and 1.

The method is first order. It uses partial derivatives at the measured point,
not repeated random sampling. For gradient `g`, input standard deviations `u`
and correlation matrix `r`, output variance is
`sum(i,j, g[i] * g[j] * u[i] * u[j] * r[i][j])`.
Strong curvature and large uncertainties can make this approximation unsuitable.
Warnings do not guarantee that the model is accurate for your application.

```rust run
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use ricemath_psychro::si;
    let links = [[1.0, 0.5, 0.0], [0.5, 1.0, 0.0], [0.0, 0.0, 1.0]];
    let result = si::calc_from_rel_hum_propagate(
        &[25.0, 0.5, 101_325.0], &[0.1, 0.01, 0.0], Some(&links))?;
    println!("{:.6} kg/kg", result.state.hum_ratio?.value);
    Ok(())
}
```
```text output
0.009881 kg/kg
```
