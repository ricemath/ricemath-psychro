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
            let base = "https://github.com/ricemath/ricemath-psychro/blob/main/";
            if target.starts_with("https://justanyone.com")
                || target.starts_with("https://ricemath.com/psychro/")
                || target.starts_with("https://github.com/ricemath/ricemath-psychro/issues")
            {
                continue;
            }
            // Pages for crates.io use absolute links; map each one to its file in this checkout.
            let local = target.strip_prefix(base);
            assert!(
                local.is_some() || !target.contains("://"),
                "external link in {}: {target}",
                page.display()
            );
            let file = local
                .unwrap_or(target)
                .split(['#', '?'])
                .next()
                .ok_or("missing target")?;
            if local.is_some() {
                assert!(
                    root.join(file).exists(),
                    "broken link in {}: {target}",
                    page.display()
                );
                continue;
            }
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
        .split("For tasks, see ")
        .nth(1)
        .and_then(|section| section.split("\n### Index").next())
        .ok_or("missing task groups")?;
    let mut groups = 0;
    for line in tasks.lines().filter(|line| line.starts_with("- [")) {
        let target = line
            .split("](https://github.com/ricemath/ricemath-psychro/blob/main/docs/guide/")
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

    let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
    println!("dew point: {dew_point} degC");
    Ok(())
}

#[test]
fn readme_quick_start_block_2() {
    use ricemath_psychro::si;

    let Err(error) = si::t_dew_point_from_rel_hum(25.0, 1.5) else {
        panic!("relative humidity above one must fail");
    };
    println!("{:?} {}", error.kind(), error.input());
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

fn readme_text() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join("README.md")).expect("README.md")
}

fn compact(source: &str) -> String {
    source.chars().filter(|c| !c.is_whitespace()).collect()
}

/// The body of a test function in this file, found by its name.
fn test_body(name: &str) -> String {
    let tests = include_str!("doc_examples.rs");
    let function = format!("fn {name}()");
    let test = tests.split_once(&function).expect("missing example test").1;
    let body = test.split_once('{').expect("missing test body").1;
    body.split_once("\n}")
        .expect("unclosed test body")
        .0
        .to_string()
}

/// The text of a block after a fence line, up to the closing fence, without the indent.
fn block_after<'a>(text: &'a str, fence: &str) -> Option<(String, &'a str)> {
    let (_, rest) = text.split_once(fence)?;
    let (block, tail) = rest.split_once("```")?;
    let plain = block
        .lines()
        .map(|line| line.strip_prefix("  ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    Some((plain, tail))
}

#[test]
fn readme_program_blocks_have_tested_copies() {
    // Given the Rust blocks of the README outside the function sections, when compared, then each
    // has a test with the same body.
    let readme = readme_text();
    let names = [
        "import line",
        "readme_quick_start_block_1",
        "readme_quick_start_block_2",
        "readme_batch_values",
        "readme_errors_block_2",
        "readme_f32_block_3",
    ];
    let blocks = readme
        .split("\n```rust\n")
        .skip(1)
        .map(|suffix| suffix.split_once("```").expect("closed block").0)
        .collect::<Vec<_>>();
    assert_eq!(blocks.len(), names.len(), "unexpected Rust blocks");
    for (block, name) in blocks.iter().zip(names).skip(1) {
        let inner = match block.strip_prefix("fn main() -> Result<(), ricemath_psychro::Error> {") {
            Some(inner) => inner.trim_end().trim_end_matches('}'),
            None => match block.strip_prefix("fn main() {") {
                Some(inner) => inner.trim_end().trim_end_matches('}'),
                None => block,
            },
        };
        assert_eq!(compact(inner), compact(&test_body(name)), "differs: {name}");
    }
}

#[test]
fn readme_quick_start_outputs_match() -> Result<(), ricemath_psychro::Error> {
    // Given the Quick start programs, when run, then each prints the block after it.
    use ricemath_psychro::si;
    let readme = readme_text();
    let start = readme
        .split("\n## Quick start")
        .nth(1)
        .expect("quick start");
    let (_, tail) = block_after(start, "```rust\n").expect("program 1");
    let (out1, tail) = block_after(tail, "```text\n").expect("output 1");
    let (_, tail) = block_after(tail, "```rust\n").expect("program 2");
    let (out2, _) = block_after(tail, "```text\n").expect("output 2");
    let dew_point = si::t_dew_point_from_rel_hum(25.0, 0.5)?;
    assert_eq!(out1.trim_end(), format!("dew point: {dew_point} degC"));
    let error = si::t_dew_point_from_rel_hum(25.0, 1.5).unwrap_err();
    assert_eq!(
        out2.trim_end(),
        format!("{:?} {}", error.kind(), error.input())
    );
    Ok(())
}

trait Shown {
    fn shown(&self) -> String;
}

impl Shown for f64 {
    fn shown(&self) -> String {
        format!("{self}")
    }
}

impl Shown for ricemath_psychro::MoistAir {
    fn shown(&self) -> String {
        format!("{self:#?}")
    }
}

macro_rules! case {
    ($m:ident, $f:ident($($a:expr),*)) => {
        (
            stringify!($f),
            format!(
                "{}::{}({})",
                stringify!($m),
                stringify!($f),
                [$(stringify!($a)),*].join(", ")
            ),
            ricemath_psychro::$m::$f($($a),*).unwrap().shown(),
        )
    };
}

#[test]
fn readme_function_examples_run_and_print_the_block_after_them() {
    // Given each function section of the README, when its example call is run, then the printed
    // result is the text block after the example.
    check_function_examples(&function_cases());
}

fn function_cases() -> Vec<(&'static str, String, String)> {
    vec![
        case!(si, calc_from_rel_hum(25.0, 0.5, 101_325.0)),
        case!(si, calc_from_t_dew_point(25.0, 15.0, 101_325.0)),
        case!(si, calc_from_t_wet_bulb(25.0, 18.0, 101_325.0)),
        case!(si, degree_of_saturation(25.0, 0.01, 101_325.0)),
        case!(si, dry_air_density(25.0, 101_325.0)),
        case!(si, dry_air_enthalpy(25.0)),
        case!(si, dry_air_volume(25.0, 101_325.0)),
        case!(si, hum_ratio_from_enthalpy_and_t_dry_bulb(50_000.0, 25.0)),
        case!(si, hum_ratio_from_rel_hum(25.0, 0.5, 101_325.0)),
        case!(si, hum_ratio_from_specific_hum(0.01)),
        case!(si, hum_ratio_from_t_dew_point(15.0, 101_325.0)),
        case!(si, hum_ratio_from_t_wet_bulb(25.0, 18.0, 101_325.0)),
        case!(si, hum_ratio_from_vap_pres(2_000.0, 101_325.0)),
        case!(si, moist_air_density(25.0, 0.01, 101_325.0)),
        case!(si, moist_air_enthalpy(25.0, 0.01)),
        case!(si, moist_air_volume(25.0, 0.01, 101_325.0)),
        case!(si, rel_hum_from_hum_ratio(25.0, 0.01, 101_325.0)),
        case!(si, rel_hum_from_t_dew_point(25.0, 15.0)),
        case!(si, rel_hum_from_t_wet_bulb(25.0, 18.0, 101_325.0)),
        case!(si, rel_hum_from_vap_pres(25.0, 2_000.0)),
        case!(si, sat_air_enthalpy(25.0, 101_325.0)),
        case!(si, sat_hum_ratio(25.0, 101_325.0)),
        case!(si, sat_vap_pres(25.0)),
        case!(si, sea_level_pressure(90_000.0, 1_000.0, 25.0)),
        case!(si, specific_hum_from_hum_ratio(0.01)),
        case!(si, standard_atm_pressure(1_000.0)),
        case!(si, standard_atm_temperature(1_000.0)),
        case!(si, station_pressure(101_325.0, 1_000.0, 25.0)),
        case!(si, t_celsius_from_t_kelvin(298.15)),
        case!(si, t_dew_point_from_hum_ratio(25.0, 0.01, 101_325.0)),
        case!(si, t_dew_point_from_rel_hum(25.0, 0.5)),
        case!(si, t_dew_point_from_t_wet_bulb(25.0, 18.0, 101_325.0)),
        case!(si, t_dew_point_from_vap_pres(25.0, 2_000.0)),
        case!(si, t_dry_bulb_from_enthalpy_and_hum_ratio(50_000.0, 0.01)),
        case!(
            si,
            t_dry_bulb_from_moist_air_volume_and_hum_ratio(0.86, 0.01, 101_325.0)
        ),
        case!(si, t_kelvin_from_t_celsius(25.0)),
        case!(si, t_wet_bulb_from_hum_ratio(25.0, 0.01, 101_325.0)),
        case!(si, t_wet_bulb_from_rel_hum(25.0, 0.5, 101_325.0)),
        case!(si, t_wet_bulb_from_t_dew_point(25.0, 15.0, 101_325.0)),
        case!(si, vap_pres_from_hum_ratio(0.01, 101_325.0)),
        case!(si, vap_pres_from_rel_hum(25.0, 0.5)),
        case!(si, vap_pres_from_t_dew_point(15.0)),
        case!(si, vapor_pressure_deficit(25.0, 0.01, 101_325.0)),
        case!(ip, t_fahrenheit_from_t_rankine(536.67)),
        case!(ip, t_rankine_from_t_fahrenheit(77.0)),
    ]
}

fn check_function_examples(cases: &[(&'static str, String, String)]) {
    let readme = readme_text();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut public = std::collections::BTreeSet::new();
    for file in ["src/si.rs", "src/ip.rs"] {
        let source = std::fs::read_to_string(root.join(file)).expect("source");
        for line in source.lines().filter_map(|l| l.strip_prefix("pub fn ")) {
            public.insert(line.split('(').next().expect("name").to_string());
        }
    }
    let tested = cases.iter().map(|c| c.0.to_string()).collect();
    assert_eq!(
        public, tested,
        "each public function needs a README example"
    );
    for (name, call, printed) in cases.iter().map(|c| (c.0, &c.1, &c.2)) {
        let head = format!("\n### `{name}`\n");
        let section = readme.split_once(&head).expect("section").1;
        let section = section.split("\n### ").next().expect("section end");
        let example = section.split_once("- **Example:**").expect("example").1;
        let (code, tail) = block_after(example, "```rust\n").expect("code");
        let (output, _) = block_after(tail, "```text\n").expect("output");
        let module = call.split("::").next().expect("module");
        let (var, format) = if name.starts_with("calc_from") {
            ("air", "{air:#?}")
        } else {
            ("value", "{value}")
        };
        let expected =
            format!("use ricemath_psychro::{module};let {var}={call}?;println!(\"{format}\");");
        // A wrapped call has a trailing comma, the rustfmt way.
        assert_eq!(
            compact(&code).replace(",)", ")"),
            compact(&expected),
            "example differs: {name}"
        );
        assert_eq!(output.trim_end(), printed, "printed result differs: {name}");
    }
}

/// Names of the summary list items in a README text.
fn summary_items(readme: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for line in readme.lines() {
        let Some(rest) = line.strip_prefix("- [`") else {
            continue;
        };
        let Some((name, rest)) = rest.split_once("`](#") else {
            continue;
        };
        let Some((anchor, tail)) = rest.split_once("): returns ") else {
            continue;
        };
        if tail.contains("; inputs ") {
            out.push((name.to_string(), anchor.to_string()));
        }
    }
    out
}

fn check_summary_list(readme: &str) -> Result<(), String> {
    let items = summary_items(readme);
    if items.is_empty() {
        return Err("no summary list items".into());
    }
    if readme
        .lines()
        .any(|l| l.starts_with('|') && l.matches('|').count() >= 5)
    {
        return Err("a table has four or more columns".into());
    }
    for (name, anchor) in &items {
        if name != anchor {
            return Err(format!("anchor of {name} is {anchor}"));
        }
        if !readme.contains(&format!("\n### `{name}`\n")) {
            return Err(format!("no section for {name}"));
        }
    }
    Ok(())
}

#[test]
fn readme_summary_list_links_each_function_section() {
    // Given the README summary list, when each item is read, then it links to a function section
    // and no table has four or more columns.
    assert_eq!(check_summary_list(&readme_text()), Ok(()));
}

#[test]
fn readme_summary_list_check_fails_on_a_damaged_copy() {
    // Given a README copy with a function section removed, when checked, then it fails.
    let readme = readme_text();
    let damaged = readme.replacen("\n### `sat_vap_pres`\n", "\n### `gone`\n", 1);
    assert!(check_summary_list(&damaged).is_err());
    let table = format!("{readme}\n| a | b | c | d |\n");
    assert!(check_summary_list(&table).is_err());
}

/// Parameter names, in order, of each public scalar function of the `si` and `ip` modules.
fn source_parameters() -> std::collections::BTreeMap<String, Vec<String>> {
    let mut out = std::collections::BTreeMap::new();
    for source in [include_str!("../src/si.rs"), include_str!("../src/ip.rs")] {
        for function in source.split("\npub fn ").skip(1) {
            let (name, rest) = function.split_once('(').expect("parameter list");
            let (list, _) = rest.split_once(')').expect("end of parameters");
            let names = list
                .split(',')
                .filter_map(|p| p.split_once(':'))
                .map(|(p, _)| p.trim().to_string())
                .collect();
            out.entry(name.to_string()).or_insert(names);
        }
    }
    out
}

/// The text after "- `name`: returns " as (returns, inputs, note).
fn item_facts<'a>(readme: &'a str, start: &str) -> Option<(&'a str, &'a str, &'a str)> {
    let line = readme.lines().find(|line| line.starts_with(start))?;
    let (_, tail) = line.split_once(": returns ")?;
    let (returns, tail) = tail.split_once("; inputs ")?;
    // A list of inputs ends with its last unit; "None" and "output" have no unit.
    let end = tail
        .find("). ")
        .filter(|_| tail.starts_with('`'))
        .map(|at| at + 1)
        .or_else(|| tail.find("output. ").map(|at| at + "output".len()))
        .or_else(|| tail.find(". "))?;
    Some((returns, &tail[..end], tail[end + 1..].trim()))
}

fn check_summary_facts(readme: &str) -> Result<(), String> {
    for (name, parameters) in source_parameters() {
        let start = format!("- [`{name}`](#{name}): returns ");
        let (returns, inputs, note) =
            item_facts(readme, &start).ok_or(format!("no complete item for {name}"))?;
        let listed: Vec<_> = inputs.split('`').skip(1).step_by(2).collect();
        if listed != parameters {
            return Err(format!("inputs of {name}: {listed:?}"));
        }
        if returns.is_empty() || inputs.matches('(').count() != parameters.len() {
            return Err(format!("no returns or units for {name}"));
        }
        if note.starts_with("Available in") || !note.contains(". Available in ") {
            return Err(format!("no note or availability for {name}"));
        }
    }
    for name in [
        "batch_kernel",
        "moist_air_enthalpy",
        "t_dry_bulb_from_enthalpy_and_hum_ratio",
        "moist_air_volume",
        "moist_air_density",
        "dry_air_density",
        "hum_ratio_from_vap_pres",
    ] {
        let start = format!("- `batch::{name}`: returns ");
        let (returns, inputs, note) =
            item_facts(readme, &start).ok_or(format!("no complete item for batch::{name}"))?;
        if returns.is_empty() || inputs.is_empty() || note.is_empty() {
            return Err(format!("missing fact for batch::{name}"));
        }
    }
    Ok(())
}

#[test]
fn readme_summary_items_keep_returns_inputs_and_notes() {
    // Given the README summary lists, when each item is read, then it has its returns text, the
    // inputs of the source signature with units, and its note.
    assert_eq!(check_summary_facts(&readme_text()), Ok(()));
}

#[test]
fn readme_summary_facts_check_fails_when_a_fact_is_removed() {
    // Given a README copy with one fact removed, when checked, then it fails.
    let readme = readme_text();
    for fact in [
        "returns degree of saturation (1)",
        "`hum_ratio` (kg/kg / lb/lb), ",
        " Enthalpy of dry air from dry-bulb temperature.",
        " Available in `si` / `si32`.",
        "- [`dry_air_density`](#dry_air_density)",
        " Reports the active lane kernel.",
        "- `batch::dry_air_density`",
    ] {
        let damaged = readme.replacen(fact, "", 1);
        assert_ne!(damaged, readme, "fact not in the README: {fact}");
        assert!(
            check_summary_facts(&damaged).is_err(),
            "not detected: {fact}"
        );
    }
}

#[test]
fn readme_batch_values() {
    use ricemath_psychro::batch::{self, Units};
    let (mut out, mut status) = ([0.0; 2], [-1; 2]);
    let dry_bulb_temperatures = [20.0, f64::NAN];
    let humidity_ratios = [0.01, 0.01];
    batch::moist_air_enthalpy_values(
        Units::Si,
        &dry_bulb_temperatures,
        &humidity_ratios,
        &mut out,
        &mut status,
    )
    .unwrap();
    println!("{:.2} {}", out[0], status[0]);
    println!("{} {}", out[1].is_nan(), status[1]);
}
