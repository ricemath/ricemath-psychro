# Fortran

Use `ricemath_psychro` and pass numbers in the units named by the function.
A status of zero means success. For example, saturation pressure at 25 degrees Celsius:

```fortran
use ricemath_psychro
real(c_double) :: pressure
integer(c_int32_t) :: code
code = psychro_sat_vap_pres_si(25.0_c_double, pressure)
```

Build the module with a Fortran 2008 compiler and link the C library of this
repository. The `_si` functions use SI units; `_ip` functions use IP units.
The `_f32` forms accept `real(c_float)` numbers.

## Numbers with uncertainty

Plain calls do not change. Replace each input number with `measured(value, std_dev)`
and each output with `measured_result`. The function name stays the same:

```fortran
! Plain call
code = psychro_sat_vap_pres_si(25.0_c_double, pressure)
! Call with uncertainty
block
    type(measured_result) :: result
    code = psychro_sat_vap_pres_si(measured(25.0_c_double, 0.1_c_double), result)
    if (code == 0) then
        print *, psychro_note_text(result)
        if (mod(result%note, 256) /= 2) print *, result%value, result%std_dev
    else
        print *, psychro_uncertain_error_text(code)
    end if
end block
```

`gradient` holds the partial derivatives in input order. An exact input has a
standard deviation of zero and a zero gradient entry. Temperature deviations
are temperature differences. Use `measured32` and `measured_result32` with `_f32`
functions. An optional `correlation` argument takes a square matrix with one row
and column for each input. Without it, inputs are independent.

Always read each output's note after success. `psychro_note_text(result)` names
an input for a `near_limit` warning. This warning gives a full result and status
zero. A note whose kind is 2 marks an unavailable output and explains the jump;
its numeric fields contain NaN. Other outputs remain available. A function with
only one output returns an error for a jump. Errors leave outputs unchanged.
A negative or nonfinite standard deviation returns `bad_std_dev`; the status
also encodes the input position as `code / 256`.

The method is first order. Near a corner, the larger +/- is given with a `near_limit` warning.
See [numbers with an uncertainty](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/numbers-with-an-uncertainty.md) for the same terms and worked examples in each language.
