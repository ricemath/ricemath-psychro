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

/// Round a completed f64 result once using the native f32 conversion.
/// Overflow, subnormals and signed zero follow Rust's native cast semantics.
#[expect(
    clippy::cast_possible_truncation,
    reason = "the f32 API intentionally rounds each completed f64 result once using the native cast"
)]
pub(crate) fn round_to_f32(value: f64) -> f32 {
    value as f32
}
