//! Single-precision moist-air state.

#![expect(
    clippy::cast_possible_truncation,
    reason = "lint standard v1 baseline: refactory clears it"
)]
/// A moist-air state returned by the single-precision bundle functions.
///
/// Fields and units match [`crate::MoistAir`]. Each field is computed in f64
/// and rounded once to f32 after the complete bundle succeeds.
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
            hum_ratio: state.hum_ratio as f32,
            t_wet_bulb: state.t_wet_bulb as f32,
            t_dew_point: state.t_dew_point as f32,
            rel_hum: state.rel_hum as f32,
            vap_pres: state.vap_pres as f32,
            moist_air_enthalpy: state.moist_air_enthalpy as f32,
            moist_air_volume: state.moist_air_volume as f32,
            degree_of_saturation: state.degree_of_saturation as f32,
        }
    }
}
