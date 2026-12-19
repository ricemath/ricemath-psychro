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
