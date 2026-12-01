//! The fixture rows whose spec tolerance cannot be met, with the bound that was measured.
//!
//! Each entry names a finding in `docs/psy-2-spec-findings.md`. The test for the row uses the
//! measured bound instead of the tolerance of the spec; the spec and the fixture are not
//! changed. The list is short on purpose: add an entry only with a finding.

#![expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
/// One row with a measured bound. The bound is in the unit of the spec tolerance for the route
/// (relative with the generator's floor, or K for the output of a solver).
pub(crate) struct Exception {
    /// The row id after the `thermo.psychro.` prefix.
    pub row: &'static str,
    /// The measured bound (the measured maximum, rounded up).
    pub bound: f64,
    /// The finding in `docs/psy-2-spec-findings.md`.
    pub finding: &'static str,
}

pub(crate) const EXCEPTIONS: &[Exception] = &[
    // F2: the oracle subtracts the exact decimal 273.15 (459.67), binary64 holds a nearby number.
    Exception {
        row: "t_celsius_from_t_kelvin/si/O/0001",
        bound: 1.0e-15,
        finding: "F2",
    },
    Exception {
        row: "t_celsius_from_t_kelvin/si/O/0002",
        bound: 2.3e-14,
        finding: "F2",
    },
    Exception {
        row: "t_celsius_from_t_kelvin/si/O/0003",
        bound: 1.1e-15,
        finding: "F2",
    },
    Exception {
        row: "t_celsius_from_t_kelvin/si/O/0004",
        bound: 3.0e-16,
        finding: "F2",
    },
    Exception {
        row: "t_celsius_from_t_kelvin/si/O/0005",
        bound: 3.0e-16,
        finding: "F2",
    },
    Exception {
        row: "t_fahrenheit_from_t_rankine/ip/O/0001",
        bound: 4.0e-16,
        finding: "F2",
    },
    Exception {
        row: "t_fahrenheit_from_t_rankine/ip/O/0002",
        bound: 1.7e-14,
        finding: "F2",
    },
    Exception {
        row: "t_fahrenheit_from_t_rankine/ip/O/0003",
        bound: 4.4e-16,
        finding: "F2",
    },
    // F3: the wet-bulb equation amplifies the rounding of the saturation pressure about 400 times.
    Exception {
        row: "hum_ratio_from_t_wet_bulb/si/O/0030",
        bound: 2.5e-12,
        finding: "F3",
    },
    Exception {
        row: "hum_ratio_from_t_wet_bulb/ip/O/0030",
        bound: 1.3e-12,
        finding: "F3",
    },
    // F4: the same amplification, seen through the dew point (K).
    Exception {
        row: "t_dew_point_from_t_wet_bulb/si/O/0030",
        bound: 2.1e-11,
        finding: "F4",
    },
    Exception {
        row: "t_dew_point_from_t_wet_bulb/si/O/0084",
        bound: 1.1e-9,
        finding: "F4",
    },
    Exception {
        row: "t_dew_point_from_t_wet_bulb/ip/O/0030",
        bound: 1.2e-11,
        finding: "F4",
    },
    Exception {
        row: "t_dew_point_from_t_wet_bulb/ip/O/0084",
        bound: 9.0e-11,
        finding: "F4",
    },
    // F5: a vapour pressure deficit of zero in a state that is saturated to within rounding.
    Exception {
        row: "vapor_pressure_deficit/si/L/0069",
        bound: 2.2e-6,
        finding: "F5",
    },
    Exception {
        row: "vapor_pressure_deficit/si/L/0070",
        bound: 2.4e-6,
        finding: "F5",
    },
    Exception {
        row: "vapor_pressure_deficit/si/L/0071",
        bound: 2.5e-6,
        finding: "F5",
    },
];

/// The measured bound for a row id, if the row is in the list.
pub(crate) fn bound_for(id: &str) -> Option<&'static Exception> {
    let short = id.strip_prefix("thermo.psychro.").unwrap_or(id);
    EXCEPTIONS.iter().find(|e| e.row == short)
}
