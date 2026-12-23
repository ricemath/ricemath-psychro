//! The batch ABI preserves scalar bits and statuses in both precisions and units.
use ricemath_psychro_capi::*;

macro_rules! compare {
    ($scalar:ident, $batch:ident, $typ:ty, $($input:expr),+) => {{
        fn verify(inputs: Vec<Vec<$typ>>) {
        let n = inputs[0].len();
        let mut values = vec![0.0; n];
        let mut status = vec![-1; n];
        let mut columns = inputs.iter();
        // SAFETY: all columns are aligned, disjoint and valid for n elements.
        let result = unsafe { $batch(n, $( { let _ = stringify!($input); columns.next().unwrap().as_ptr() }, )+ values.as_mut_ptr(), status.as_mut_ptr()) };
        assert_eq!(result, 0);
        for lane in 0..n {
            let mut value = 0.0;
            let mut columns = inputs.iter();
            // SAFETY: value is a valid writable scalar.
            let code = unsafe { $scalar($( { let _ = stringify!($input); columns.next().unwrap()[lane] }, )+ &mut value) };
            assert_eq!(status[lane], code, "{} lane {lane}", stringify!($batch));
            if code == 0 { assert_eq!(values[lane].to_bits(), value.to_bits()); }
            else { assert!(values[lane].is_nan()); }
        }
        // SAFETY: count zero requires no storage.
        assert_eq!(unsafe { $batch(0, $({let _ = stringify!($input); core::ptr::null()},)+ core::ptr::null_mut(), core::ptr::null_mut()) }, 0);
        let sentinel: $typ = 99.0;
        values.fill(sentinel);
        // SAFETY: null input is rejected before reading any column or writing outputs.
        assert_eq!(unsafe { $batch(n, $({let _ = stringify!($input); core::ptr::null()},)+ values.as_mut_ptr(), status.as_mut_ptr()) }, 5);
        assert!(values.iter().all(|v| v.to_bits() == sentinel.to_bits()));
        }
        verify(vec![$($input.to_vec()),+]);
    }};
}

#[test]
fn pilot_c_columns_match_scalar() {
    // Given good and bad lanes across chunk boundaries, when C batches run,
    // then their values and encoded errors equal independent scalar C calls.
    let a: Vec<f64> = (0..129)
        .map(|i| [20.0, 0.0, -300.0, f64::NAN, f64::MAX][i % 5])
        .collect();
    let b: Vec<f64> = (0..129)
        .map(|i| [0.01, -1.0, 0.0, f64::INFINITY, 100.0][i % 5])
        .collect();
    let p: Vec<f64> = (0..129)
        .map(|i| [101_325.0, 0.0, -1.0, f64::NAN, 1.0][i % 5])
        .collect();
    macro_rules! run { ($a:ident, $b:ident; $($s:ident, $batch:ident, $typ:ty $(,$p:ident)?);+ $(;)?) => { $(compare!($s, $batch, $typ, &$a, &$b $(,&$p)?);)+ }; }
    run!(a, b;
        rm_psychro_moist_air_enthalpy_si, rm_psychro_moist_air_enthalpy_si_batch, f64;
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si, rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_batch, f64;
        rm_psychro_moist_air_volume_si, rm_psychro_moist_air_volume_si_batch, f64,p;
        rm_psychro_moist_air_density_si, rm_psychro_moist_air_density_si_batch, f64,p;
        rm_psychro_dry_air_density_si, rm_psychro_dry_air_density_si_batch, f64;
        rm_psychro_hum_ratio_from_vap_pres_si, rm_psychro_hum_ratio_from_vap_pres_si_batch, f64;
        rm_psychro_moist_air_enthalpy_ip, rm_psychro_moist_air_enthalpy_ip_batch, f64;
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip, rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_batch, f64;
        rm_psychro_moist_air_volume_ip, rm_psychro_moist_air_volume_ip_batch, f64,p;
        rm_psychro_moist_air_density_ip, rm_psychro_moist_air_density_ip_batch, f64,p;
        rm_psychro_dry_air_density_ip, rm_psychro_dry_air_density_ip_batch, f64;
        rm_psychro_hum_ratio_from_vap_pres_ip, rm_psychro_hum_ratio_from_vap_pres_ip_batch, f64;
    );
    let a: Vec<f32> = (0..129)
        .map(|i| [20.0, 0.0, -300.0, f32::NAN, f32::MAX][i % 5])
        .collect();
    let b: Vec<f32> = (0..129)
        .map(|i| [0.01, -1.0, 0.0, f32::INFINITY, 100.0][i % 5])
        .collect();
    let p: Vec<f32> = (0..129)
        .map(|i| [101_325.0, 0.0, -1.0, f32::NAN, 1.0][i % 5])
        .collect();
    run!(a, b;
        rm_psychro_moist_air_enthalpy_si_f32, rm_psychro_moist_air_enthalpy_si_f32_batch, f32;
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32, rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_si_f32_batch, f32;
        rm_psychro_moist_air_volume_si_f32, rm_psychro_moist_air_volume_si_f32_batch, f32,p;
        rm_psychro_moist_air_density_si_f32, rm_psychro_moist_air_density_si_f32_batch, f32,p;
        rm_psychro_dry_air_density_si_f32, rm_psychro_dry_air_density_si_f32_batch, f32;
        rm_psychro_hum_ratio_from_vap_pres_si_f32, rm_psychro_hum_ratio_from_vap_pres_si_f32_batch, f32;
        rm_psychro_moist_air_enthalpy_ip_f32, rm_psychro_moist_air_enthalpy_ip_f32_batch, f32;
        rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32, rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_batch, f32;
        rm_psychro_moist_air_volume_ip_f32, rm_psychro_moist_air_volume_ip_f32_batch, f32,p;
        rm_psychro_moist_air_density_ip_f32, rm_psychro_moist_air_density_ip_f32_batch, f32,p;
        rm_psychro_dry_air_density_ip_f32, rm_psychro_dry_air_density_ip_f32_batch, f32;
        rm_psychro_hum_ratio_from_vap_pres_ip_f32, rm_psychro_hum_ratio_from_vap_pres_ip_f32_batch, f32;
    );
}
