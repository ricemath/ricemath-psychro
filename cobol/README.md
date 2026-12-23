# psychro, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-psychro/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-psychro/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-psychro/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-psychro/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-psychro/blob/main/docs/c-api.md) | [Ada](https://github.com/ricemath/ricemath-psychro/blob/main/docs/ada.md) | [Excel](https://github.com/ricemath/ricemath-psychro/blob/main/docs/excel.md) | [R](https://github.com/ricemath/ricemath-psychro/blob/main/r/README.md) | [COBOL](https://github.com/ricemath/ricemath-psychro/blob/main/cobol/README.md) | [Perl (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#perl) | [Java (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#java) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#matlab) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#csharp) | [PHP (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-psychro/blob/main/docs/pages/under-construction.md#vb)

Air always holds some water. `ricemath-psychro` is a library that does the sums about air and the water in it. These sums have the name psychrometrics. You give the library a few facts, such as the air temperature and the relative humidity. It gives you other facts, such as the temperature at which the air starts to drop water.

This page is for programs written in COBOL. They call the C library of `ricemath-psychro` with `CALL`. The library has 43 functions for moist air, in SI and IP units, in double and single precision. The code is for GnuCOBOL 3 or newer.

## Install

You need the GnuCOBOL compiler `cobc` (version 3 or newer) and the C library of `ricemath-psychro`. Build the C library from a checkout, then compile your program with it:

```sh
git clone https://github.com/ricemath/ricemath-psychro
cd ricemath-psychro
cargo build --release -p ricemath-psychro-capi
cobc -x -free -fstatic-call -o myprogram myprogram.cob \
  target/release/libricemath_psychro_capi.a -ldl -lpthread -lm
```

- The folder `cobol/copy/` has the copybook `RMPSYST.cpy`. It has the status codes and the constants of the library. Add `-I cobol/copy` to `cobc` and write `COPY RMPSYST.` in your program.
- Pass a number of type `double` as `COMP-2` and a number of type `float` as `COMP-1`. Pass an integer of 32 bits as `PIC S9(9) COMP-5`.
- Pass an input `BY VALUE`. Pass an output `BY REFERENCE`. Take the status with `RETURNING`.
- To use the shared library `libricemath_psychro_capi.so` instead, leave out `-fstatic-call` and the `.a` file, and add `-L target/release -lricemath_psychro_capi`.

## Quick start

This program gets a result. It finds the humidity ratio, wet-bulb temperature, dew point, enthalpy and volume of air at 25 degC, 50 % relative humidity and 101325 Pa:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. QUICKSTART.
DATA DIVISION.
WORKING-STORAGE SECTION.
01  W-T COMP-2 VALUE 25.
01  W-RH COMP-2 VALUE 0.5.
01  W-P COMP-2 VALUE 101325.
01  W-OUT COMP-2 OCCURS 7 TIMES.
01  W-CODE PIC S9(9) COMP-5.
01  W-SHOW PIC -9.999999999.
01  W-SHOW2 PIC -(5)9.999.
PROCEDURE DIVISION.
MAIN.
    CALL "rm_psychro_calc_from_rel_hum_si"
        USING BY VALUE W-T BY VALUE W-RH BY VALUE W-P
              BY REFERENCE W-OUT (1) BY REFERENCE W-OUT (2)
              BY REFERENCE W-OUT (3) BY REFERENCE W-OUT (4)
              BY REFERENCE W-OUT (5) BY REFERENCE W-OUT (6)
              BY REFERENCE W-OUT (7)
        RETURNING W-CODE
    IF W-CODE NOT = 0
        DISPLAY "status " W-CODE
        STOP RUN
    END-IF
    COMPUTE W-SHOW ROUNDED = W-OUT (1)
    DISPLAY "humidity ratio " W-SHOW " kg/kg"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (2)
    DISPLAY "wet bulb " FUNCTION TRIM(W-SHOW2) " degC"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (3)
    DISPLAY "dew point " FUNCTION TRIM(W-SHOW2) " degC"
    COMPUTE W-SHOW2 ROUNDED = W-OUT (5)
    DISPLAY "enthalpy " FUNCTION TRIM(W-SHOW2) " J/kg"
    COMPUTE W-SHOW ROUNDED = W-OUT (6)
    DISPLAY "volume " W-SHOW " m3/kg"
    STOP RUN.
END PROGRAM QUICKSTART.
```

Output:

```text
humidity ratio  0.009881044 kg/kg
wet bulb 17.889 degC
dew point 13.864 degC
enthalpy 50321.959 J/kg
volume  0.858043264 m3/kg
```

## How to read an error

Each function gives a status number. 0 means success. When the status is not 0, the function writes no output, and your program goes on. It does not stop.

- 5: an output address was null.
- Any other status is the kind of error plus 256 times the place of the input that caused it (1 for the first input). When no input is named, the status is the kind alone.
- Kinds: 1 `out_of_range` (an input is outside the limits), 2 `inconsistent_inputs` (the inputs do not fit together), 3 `no_convergence` (the search for an answer did not finish), 4 `non_finite` (an input is NaN or infinite).

For example, the status 513 is kind 1 for the second input: the relative humidity was out of range. The copybook `RMPSYST.cpy` names these numbers. To get the name of a kind, call `rm_psychro_error_kind` with the status (`BY VALUE`, `RETURNING` a `PIC S9(9) COMP-5`), then `rm_psychro_error_kind_name` with the kind (`RETURNING` a `POINTER`). The text ends with a null byte. Do not free it. `rm_psychro_version` gives the version in the same way.

## Functions

Each function has four forms: `rm_psychro_<name>_si`, `rm_psychro_<name>_ip`, and the same two with `_f32` at the end. The `_f32` forms take and give `COMP-1` items. The others take and give `COMP-2` items.

The C header has no struct and no callback, so no function takes a `PROCEDURE-POINTER`. Every function of the header can be called from COBOL.

## Numbers with uncertainty

Plain calls do not change. A plain call passes each input number by value:

```cobol
CALL "rm_psychro_sat_vap_pres_si"
    USING BY VALUE W-T BY REFERENCE W-PW RETURNING W-CODE
```

For a call with uncertainty, add `COPY RMPSYU` in working storage and
`COPY RMPSYUC` after your main procedure's `STOP RUN`. Each paragraph name ends
in `-U`. Supply nominal inputs and standard deviations in the same input order:

```cobol
MOVE 25 TO RM-INPUT-U(1)
MOVE 0.1 TO RM-STD-DEV-U(1)
PERFORM SAT-VAP-PRES-SI-U
IF RM-STATUS-U = 0
    MOVE 1 TO RM-NOTE-INDEX-U
    PERFORM NOTE-TEXT-U
    DISPLAY RM-NOTE-TEXT-U
    IF FUNCTION MOD(RM-NOTE-U(1), 256) NOT = 2
        DISPLAY RM-OUTPUT-U(1) " +/- " RM-OUTPUT-STD-U(1)
    END-IF
END-IF
```

Always read the note of each output after success. `near_limit` names the
input; the result is complete and status is zero. `unavailable` explains a jump;
that output contains NaN, while the other outputs remain available. A jump in a
single-output function gives error kind 8. Error kind 6 means `bad_std_dev` and
kind 7 means `bad_correlation`. The kind is `FUNCTION MOD(RM-STATUS-U, 256)`;
`FUNCTION INTEGER(RM-STATUS-U / 256)` gives the input position for input errors.
Use `PERFORM ERROR-TEXT-U` and read `RM-ERROR-TEXT-U` for the reason and input name.
Errors leave output arrays unchanged. Negative or nonfinite deviations are errors.

`RM-GRADIENT-U((output - 1) * input_count + input)` holds a partial derivative.
An exact input has zero standard deviation and zero gradient. A temperature
standard deviation is a temperature difference. Inputs are independent when
`RM-CORRELATION-U` is NULL. To link inputs, fill the square, row-major matrix in
`RM-CORR-U`, then set `RM-CORRELATION-U` to the address of `RM-CORRELATIONS-U`.
The paragraphs call the C `_propagate` functions with arrays by reference.
The `-F32-U` paragraphs round inputs to single precision and return their
results in the same working-storage output fields.
See `cobol/examples/uncertain.cob` for a program that also checks a warning.

<!-- functions-begin -->
<!-- functions-end -->

## Release notes

- Version 0.1.1: the first COBOL release. All 43 functions of the C library can be called. It has the copybook `RMPSYST.cpy` and one example.

Limits that you must know:

- This is an alpha release. ASHRAE does not certify, approve or endorse it. It does not replace a check of the result by a qualified person.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-psychro/issues).

The source folder of this page: https://github.com/ricemath/ricemath-psychro/tree/main/cobol

## Technical notes

For maintainers.

- `cobol/tools/gen_cobol.py` writes `cobol/copy/RMPSYTAB.cpy`, `cobol/test/callentry.cob` and the function sections of this page from the C header. `cobol/tools/test.sh` builds and runs the tests with `cobc`.
- The replay test `cobol/test/replay.cob` checks the value rows, the error rows and the round-trip rows of the replay table of the C library. It does not replay the unit rows.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

FOOTER_HERE
