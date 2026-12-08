//! Executable README and how-to guide examples using only the public crate API.

#[test]
fn readme_and_guide_links_resolve() -> Result<(), Box<dyn core::error::Error>> {
    // Given the README and guides, when local links are resolved, then all targets exist.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let source = std::fs::read_to_string(&page)?;
        for suffix in source.split("](").skip(1) {
            let (target, _) = suffix.split_once(')').ok_or("unclosed Markdown link")?;
            assert!(
                !target.contains("://"),
                "external link in {}: {target}",
                page.display()
            );
            let file = target.split(['#', '?']).next().ok_or("missing target")?;
            let resolved = page
                .parent()
                .ok_or("missing parent")?
                .join(file)
                .canonicalize()?;
            assert!(
                resolved.starts_with(root) && resolved.exists(),
                "broken link in {}: {target}",
                page.display()
            );
        }
    }
    Ok(())
}

#[test]
fn readme_task_groups_have_indexed_guides() -> Result<(), Box<dyn core::error::Error>> {
    // Given README task groups, when the index is read, then each group has an indexed page.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let readme = std::fs::read_to_string(root.join("README.md"))?;
    let index = std::fs::read_to_string(root.join("docs/guide/index.md"))?;
    let tasks = readme
        .split("## What you can calculate")
        .nth(1)
        .and_then(|section| section.split("\n## ").next())
        .ok_or("missing task groups")?;
    let mut groups = 0;
    for line in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = line
            .split("](docs/guide/")
            .nth(1)
            .and_then(|suffix| suffix.split(')').next())
            .ok_or("task has no guide")?;
        assert!(
            root.join("docs/guide").join(target).is_file(),
            "missing guide: {target}"
        );
        assert!(
            index.contains(&format!("]({target})")),
            "guide absent from index: {target}"
        );
        groups += 1;
    }
    assert!(groups > 0, "no README task groups checked");
    assert!(index.contains("## Which function do I need?"));
    Ok(())
}

#[test]
fn guide_rust_blocks_match_executable_tests() -> Result<(), Box<dyn core::error::Error>> {
    // Given guide Rust blocks, when compared with this module, then each body has a runnable test.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let tests = include_str!("doc_examples.rs");
    let compact = |source: &str| {
        source
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect::<String>()
    };
    for entry in std::fs::read_dir(root.join("docs/guide"))? {
        let path = entry?.path();
        if path.extension().is_none_or(|extension| extension != "md") {
            continue;
        }
        let source = std::fs::read_to_string(&path)?;
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .ok_or("invalid guide name")?
            .replace('-', "_");
        for (number, suffix) in source.split("```rust\n").skip(1).enumerate() {
            let body = suffix.split_once("```").ok_or("unclosed Rust block")?.0;
            let function = format!("fn {name}_block_{}()", number + 1);
            let test = tests.split_once(&function).ok_or("missing example test")?.1;
            let test_body = test
                .split_once('{')
                .ok_or("missing test body")?
                .1
                .split_once("\n}")
                .ok_or("unclosed test body")?
                .0;
            assert_eq!(
                compact(body),
                compact(test_body),
                "example differs: {function}"
            );
        }
    }
    Ok(())
}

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

#[test]
fn standard_atmosphere_and_station_pressure_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, si};

    let altitude = -500.0; // m above sea level; negative below sea level
    let t_dry_bulb = -60.0; // degC
    let observed = 90_000.0; // Pa at the station
    let standard = si::standard_atm_pressure(altitude)?;
    let standard_temperature = si::standard_atm_temperature(altitude)?;
    let reduced = si::sea_level_pressure(observed, altitude, t_dry_bulb)?;
    let recovered = si::station_pressure(reduced, altitude, t_dry_bulb)?;
    println!("Standard atmosphere: {standard} Pa, {standard_temperature} degC");
    println!("Sea-level pressure: {reduced} Pa; station pressure: {recovered} Pa");
    assert!(standard > si::standard_atm_pressure(0.0)?);
    assert!(reduced < observed && recovered > reduced);
    let error = si::sea_level_pressure(observed, 0.0, -273.15).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::OutOfRange);
    assert_eq!(error.input(), "t_dry_bulb");
    Ok::<(), ricemath_psychro::Error>(())
}

#[test]
fn temperature_conversions_block_1() -> Result<(), ricemath_psychro::Error> {
    use ricemath_psychro::{ErrorKind, ip, si};

    let celsius = -40.0; // degC
    let kelvin = si::t_kelvin_from_t_celsius(celsius)?;
    let recovered_celsius = si::t_celsius_from_t_kelvin(kelvin)?;
    let fahrenheit = -40.0; // degF
    let rankine = ip::t_rankine_from_t_fahrenheit(fahrenheit)?;
    let recovered_fahrenheit = ip::t_fahrenheit_from_t_rankine(rankine)?;
    println!("{celsius} degC = {kelvin} K; inverse: {recovered_celsius} degC");
    println!("{fahrenheit} degF = {rankine} degR; inverse: {recovered_fahrenheit} degF");
    assert!(kelvin > celsius && rankine > fahrenheit);
    assert!(recovered_celsius.is_finite() && recovered_fahrenheit.is_finite());
    let error = si::t_kelvin_from_t_celsius(f64::NAN).unwrap_err();
    assert_eq!(error.kind(), ErrorKind::NonFinite);
    assert_eq!(error.input(), "t_celsius");
    Ok::<(), ricemath_psychro::Error>(())
}
