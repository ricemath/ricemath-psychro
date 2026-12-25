# Math::RiceMath::Psychro

This module calculates psychrometric properties of moist air.
Examples are humidity ratio, dew point, wet-bulb temperature, enthalpy and vapour pressure.
It has IP and SI units, in double and single precision.
It calls the ricemath-psychro C library with FFI::Platypus.

## Install

1. Get a prebuilt C archive from <https://github.com/ricemath/ricemath-psychro/releases>.
2. Unpack the archive.
3. Set `RICEMATH_PSYCHRO_LIB` to the path of the shared library in the archive.
4. The package is not on CPAN yet. Build it from the source: see [the Perl page](https://github.com/ricemath/ricemath-psychro/blob/main/docs/perl.md).

The library file is `.so` on Linux, `.dylib` on macOS and `.dll` on Windows.

## Example

```perl
use strict;
use warnings;
use Math::RiceMath::Psychro qw(t_dew_point_from_rel_hum_ip);

printf "%.4f\n", t_dew_point_from_rel_hum_ip( 75, 0.5 );
```

Read [docs/perl.md](https://github.com/ricemath/ricemath-psychro/blob/HEAD/docs/perl.md) for all functions.

## Licence

MIT OR Apache-2.0. See the file `LICENSE`.
