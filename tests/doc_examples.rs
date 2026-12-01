//! Executable README and how-to guide examples using only the public crate API.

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

#[test]
fn dew_point_from_relative_humidity_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let t_dry_bulb = 25.0; // degC
    let rel_hum = 0.5; // fraction, not percent
    let dew_point = si::t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)?;
    println!("Dew point: {dew_point} degC");
    assert!(dew_point < t_dry_bulb);
    let error = si::t_dew_point_from_rel_hum(t_dry_bulb, 0.0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    assert_eq!(error.input(), "rel_hum");
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
fn wet_bulb_from_relative_humidity_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let t_dry_bulb = 25.0; // degC
    let rel_hum = 0.5; // fraction
    let pressure = 101_325.0; // Pa, total pressure
    let wet_bulb = si::t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
    let dew_point = si::t_dew_point_from_rel_hum(t_dry_bulb, rel_hum)?;
    println!("Wet bulb: {wet_bulb} degC");
    assert!(dew_point <= wet_bulb && wet_bulb <= t_dry_bulb);
    let error = si::t_wet_bulb_from_rel_hum(t_dry_bulb, rel_hum, 0.0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    assert_eq!(error.input(), "pressure");
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
fn humidity_and_vapour_pressure_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let t_dry_bulb = 25.0; // degC
    let rel_hum = 0.5; // fraction
    let pressure = 101_325.0; // Pa
    let w = si::hum_ratio_from_rel_hum(t_dry_bulb, rel_hum, pressure)?;
    let q = si::specific_hum_from_hum_ratio(w)?;
    let vap_pres = si::vap_pres_from_rel_hum(t_dry_bulb, rel_hum)?;
    let vpd = si::vapor_pressure_deficit(t_dry_bulb, w, pressure)?;
    let saturated = si::sat_hum_ratio(t_dry_bulb, pressure)?;
    println!("Humidity ratio: {w} kg/kg dry air; specific humidity: {q} kg/kg moist air");
    println!("Vapour pressure: {vap_pres} Pa; VPD: {vpd} Pa; saturated ratio: {saturated} kg/kg");
    assert!(q < w && w < saturated && vpd > 0.0);
    let error = si::hum_ratio_from_vap_pres(pressure, pressure).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InconsistentInputs);
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
fn moist_air_enthalpy_density_volume_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let t_dry_bulb = 25.0; // degC
    let pressure = 101_325.0; // Pa
    let w = si::hum_ratio_from_rel_hum(t_dry_bulb, 0.5, pressure)?; // kg/kg dry air
    let enthalpy = si::moist_air_enthalpy(t_dry_bulb, w)?;
    let density = si::moist_air_density(t_dry_bulb, w, pressure)?;
    let volume = si::moist_air_volume(t_dry_bulb, w, pressure)?;
    let recovered = si::t_dry_bulb_from_enthalpy_and_hum_ratio(enthalpy, w)?;
    println!("Enthalpy: {enthalpy} J/kg dry air; density: {density} kg/m3");
    println!("Specific volume: {volume} m3/kg dry air; recovered dry bulb: {recovered} degC");
    assert!(enthalpy > 0.0 && density > 0.0 && volume > 0.0);
    let error = si::moist_air_volume(t_dry_bulb, w, 0.0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
fn moist_air_state_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let air = si::calc_from_rel_hum(25.0, 0.5, 101_325.0)?; // degC, fraction, Pa
    println!(
        "Humidity ratio: {} kg/kg dry air; vapour pressure: {} Pa",
        air.hum_ratio, air.vap_pres
    );
    println!(
        "Dew point: {} degC; wet bulb: {} degC",
        air.t_dew_point, air.t_wet_bulb
    );
    println!(
        "Enthalpy: {} J/kg dry air; volume: {} m3/kg dry air",
        air.moist_air_enthalpy, air.moist_air_volume
    );
    println!(
        "Relative humidity: {}; degree of saturation: {}",
        air.rel_hum, air.degree_of_saturation
    );
    assert!(air.t_dew_point <= air.t_wet_bulb && air.t_wet_bulb <= 25.0);
    let error = si::calc_from_t_dew_point(25.0, 50.0, 101_325.0).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::InconsistentInputs);
    assert_eq!(error.input(), "t_dew_point");
    Ok::<(), ricemath_psychro::Error>(())
}
