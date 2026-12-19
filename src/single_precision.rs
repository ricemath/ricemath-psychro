//! Single-precision moist-air state.

/// A moist-air state returned by the single-precision bundle functions.
///
/// Fields and units match [`crate::MoistAir`]. Each field is computed in f64
/// and rounded once to f32 after the complete bundle succeeds. Valid ranges and
/// source locators are inherited from the constructing function, for example
/// [`crate::si32::calc_from_rel_hum`] and its linked f64 specification.
///
/// # Examples
///
/// ```
/// let state = ricemath_psychro::si32::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
/// assert_eq!(state.rel_hum, 0.5);
/// # Ok::<(), ricemath_psychro::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MoistAir32 {
    /// Humidity ratio (kg/kg in SI, lb/lb in IP).
    pub hum_ratio: f32,
    /// Wet-bulb temperature (degC in SI, degF in IP).
    pub t_wet_bulb: f32,
    /// Dew-point temperature (degC in SI, degF in IP).
    pub t_dew_point: f32,
    /// Relative humidity (a fraction from 0 to 1).
    pub rel_hum: f32,
    /// Partial pressure of water vapour (Pa in SI, psi in IP).
    pub vap_pres: f32,
    /// Enthalpy of the moist air per mass of dry air (J/kg in SI, Btu/lb in IP).
    pub moist_air_enthalpy: f32,
    /// Specific volume of the moist air per mass of dry air (m3/kg in SI, ft3/lb in IP).
    pub moist_air_volume: f32,
    /// Degree of saturation (the humidity ratio over the saturated humidity ratio).
    pub degree_of_saturation: f32,
}

impl From<crate::MoistAir> for MoistAir32 {
    fn from(state: crate::MoistAir) -> Self {
        Self {
            hum_ratio: round_to_f32(state.hum_ratio),
            t_wet_bulb: round_to_f32(state.t_wet_bulb),
            t_dew_point: round_to_f32(state.t_dew_point),
            rel_hum: round_to_f32(state.rel_hum),
            vap_pres: round_to_f32(state.vap_pres),
            moist_air_enthalpy: round_to_f32(state.moist_air_enthalpy),
            moist_air_volume: round_to_f32(state.moist_air_volume),
            degree_of_saturation: round_to_f32(state.degree_of_saturation),
        }
    }
}

/// Round a completed f64 result once to binary32 (round to nearest, ties to even).
/// Overflow, subnormals, signed zero and NaN match IEEE 754 binary64-to-binary32 conversion.
pub(crate) fn round_to_f32(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = (bits >> 32) & 0x8000_0000;
    let exp = (bits >> 52) & 0x7ff;
    let frac = bits & 0x000f_ffff_ffff_ffff;

    let res = if exp == 0x7ff {
        if frac == 0 {
            sign | 0x7f80_0000
        } else {
            sign | 0x7fc0_0000 | (frac >> 29)
        }
    } else if exp > 1150 {
        sign | 0x7f80_0000
    } else if exp >= 897 {
        let exp32 = exp - 896;
        let mant = frac >> 29;
        let rem = frac & 0x1fff_ffff;
        let round_up = rem > 0x1000_0000 || (rem == 0x1000_0000 && (mant & 1) == 1);
        sign | (((exp32 << 23) | mant) + u64::from(round_up))
    } else if exp >= 873 {
        let sig = (1u64 << 52) | frac;
        let shift = 926 - exp;
        let mant = sig >> shift;
        let half = 1u64 << (shift - 1);
        let rem = sig & ((1u64 << shift) - 1);
        let round_up = rem > half || (rem == half && (mant & 1) == 1);
        sign | (mant + u64::from(round_up))
    } else {
        sign
    };

    let [b0, b1, b2, b3, ..] = res.to_le_bytes();
    f32::from_bits(u32::from_le_bytes([b0, b1, b2, b3]))
}

#[cfg(test)]
mod tests {
    use super::round_to_f32;

    #[test]
    fn round_to_f32_matches_ieee754_edge_cases() {
        let cases: &[(f64, u32)] = &[
            // Signed zeros
            (0.0, 0x0000_0000),
            (-0.0, 0x8000_0000),
            // Exact normal values
            (1.0, 0x3f80_0000),
            (-1.0, 0xbf80_0000),
            (f64::from(f32::MAX), f32::MAX.to_bits()),
            (f64::from(f32::MIN_POSITIVE), f32::MIN_POSITIVE.to_bits()),
            // Normal ties-to-even: even mantissa stays, odd mantissa rounds up
            (f64::from_bits(0x3ff0_0000_1000_0000), 0x3f80_0000),
            (f64::from_bits(0x3ff0_0000_3000_0000), 0x3f80_0002),
            // Just above halfway rounds up even for even mantissa
            (f64::from_bits(0x3ff0_0000_1000_0001), 0x3f80_0001),
            // Overflow boundary: halfway above f32::MAX rounds to +Inf, just below stays f32::MAX
            (
                f64::from_bits(0x47ef_ffff_f000_0000),
                f32::INFINITY.to_bits(),
            ),
            (f64::from_bits(0x47ef_ffff_efff_ffff), f32::MAX.to_bits()),
            (
                f64::from_bits(0xc7ef_ffff_f000_0000),
                f32::NEG_INFINITY.to_bits(),
            ),
            (1e300, f32::INFINITY.to_bits()),
            (-1e300, f32::NEG_INFINITY.to_bits()),
            // Subnormal to normal transition
            (
                f64::from_bits(0x380f_ffff_e000_0000),
                f32::MIN_POSITIVE.to_bits(),
            ),
            (f64::from_bits(0x380f_ffff_dfff_ffff), 0x007f_ffff),
            // Smallest subnormal (2^-149) and half-way underflow (2^-150)
            (f64::from_bits(0x3690_0000_0000_0000), 0x0000_0000),
            (f64::from_bits(0x3690_0000_0000_0001), 0x0000_0001),
            (f64::from_bits(0xb690_0000_0000_0000), 0x8000_0000),
            (f64::from_bits(0xb690_0000_0000_0001), 0x8000_0001),
            (f64::from_bits(0x36a0_0000_0000_0000), 0x0000_0001),
            // Deep underflow preserves sign
            (1e-300, 0x0000_0000),
            (-1e-300, 0x8000_0000),
            // Infinities
            (f64::INFINITY, f32::INFINITY.to_bits()),
            (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
        ];

        for &(input, expected_bits) in cases {
            assert_eq!(
                round_to_f32(input).to_bits(),
                expected_bits,
                "input={input:?} (0x{:016x})",
                input.to_bits()
            );
        }

        assert!(round_to_f32(f64::NAN).is_nan());
    }
}
