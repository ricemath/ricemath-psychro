# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`.

## [0.1.2]

- Version number set to 0.1.2, the version of the Rust crate.

## [0.1.1]

First Go release.

- Functions for temperature, vapour pressure, dew point, humidity ratio, specific humidity, wet bulb, saturation, enthalpy, volume, density and atmosphere, for SI and IP units.
- Single-precision systems `SI32` and `IP32`.
- The state types `MoistAir` and `MoistAir32`.
- The `Error` type with the sentinels `ErrOutOfRange`, `ErrInconsistentInputs`, `ErrNoConvergence` and `ErrNonFinite`.
