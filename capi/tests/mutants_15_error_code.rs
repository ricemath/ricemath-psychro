//! Solver checks supporting the unreachable error-code arm analysis.

use ricemath_psychro::Error;
use ricemath_psychro_capi as capi;

macro_rules! solver_brackets {
    ($test:ident, $units:ident, $dew:ident, $wet:ident, $lo:expr, $hi:expr) => {
        #[test]
        fn $test() -> Result<(), Error> {
            // Given full-range brackets and roots near zero, when the C solvers
            // run, then both return success and the exact core output bits.
            let dry = $hi;
            let pressure = ricemath_psychro::$units::sat_vap_pres(dry)? * 2.0;
            for temperature in [$lo, -1.0e-12, 0.0, 1.0e-12, $hi] {
                let vap_pres = ricemath_psychro::$units::sat_vap_pres(temperature)?;
                let ratio =
                    ricemath_psychro::$units::hum_ratio_from_vap_pres(vap_pres, pressure)?;
                let expected_dew =
                    ricemath_psychro::$units::t_dew_point_from_vap_pres(dry, vap_pres)?;
                let expected_wet =
                    ricemath_psychro::$units::t_wet_bulb_from_hum_ratio(dry, ratio, pressure)?;
                let mut dew = f64::NAN;
                let mut wet = f64::NAN;
                // SAFETY: dew is aligned, writable storage for one f64.
                let dew_code = unsafe { capi::$dew(dry, vap_pres, &raw mut dew) };
                // SAFETY: wet is aligned, writable storage for one f64.
                let wet_code = unsafe { capi::$wet(dry, ratio, pressure, &raw mut wet) };
                assert_eq!(dew_code, 0);
                assert_eq!(wet_code, 0);
                assert_eq!(dew.to_bits(), expected_dew.to_bits());
                assert_eq!(wet.to_bits(), expected_wet.to_bits());
            }
            Ok(())
        }
    };
}

solver_brackets!(
    si_full_brackets_and_near_zero_roots_match_core,
    si,
    rm_psychro_t_dew_point_from_vap_pres_si,
    rm_psychro_t_wet_bulb_from_hum_ratio_si,
    -100.0,
    200.0
);
solver_brackets!(
    ip_full_brackets_and_near_zero_roots_match_core,
    ip,
    rm_psychro_t_dew_point_from_vap_pres_ip,
    rm_psychro_t_wet_bulb_from_hum_ratio_ip,
    -148.0,
    392.0
);
