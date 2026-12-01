//! Executable README examples using only the public crate API.

#[test]
fn readme_quick_start_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::si;

    // Dry-bulb temperature in degC; relative humidity as a fraction.
    let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
    let air = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?;
    assert!(dew_point < 25.0);
    assert!(air.t_dew_point <= air.t_wet_bulb);
    assert!(air.t_wet_bulb <= 25.0);
    assert!(air.hum_ratio > 0.0); // kg water / kg dry air
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
#[expect(
    clippy::panic,
    reason = "an unexpectedly successful invalid input fails this example"
)]
fn readme_errors_block_2() {
    use ricemath_psychro::{ErrorKind, si};

    let Err(error) = si::t_dew_point_from_rel_hum(25.0, 1.5) else {
        panic!("relative humidity above one must fail");
    };
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    assert_eq!(error.input(), "rel_hum");
}

#[test]
fn readme_f32_block_3() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::si32;

    let air = si32::calc_from_rel_hum(25.0_f32, 0.5, 101_325.0)?;
    assert!(air.t_dew_point <= air.t_wet_bulb);
    Ok::<(), ricemath_psychro::Error>(())
}
