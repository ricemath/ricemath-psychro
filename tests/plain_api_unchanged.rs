//! The plain (no uncertainty) API stays as it is: every public Rust signature, every function of
//! the C header and the result bits of every public scalar function at three normal points are
//! pinned in `tests/data/plain_api.txt`. A new function or field is allowed; a changed or missing
//! one fails the test and the message names the function.
//!
//! The test reads the sources (`src/**/*.rs` and `capi/generated/ricemath_psychro.h`) by itself.
//! To write the data again after a change that the owner approved, run from the repository root:
//!
//! ```sh
//! cargo test --offline --test plain_api_unchanged -- --ignored write_plain_api_data
//! ```
//!
//! The check test never writes the data file.
use core::fmt::Write as _;
use ricemath_psychro::{Error, MoistAir, MoistAir32, ip, ip32, si, si32};
use std::path::{Path, PathBuf};

type Fallible<T> = Result<T, Box<dyn core::error::Error>>;

/// A number type of the plain API (`f64` or `f32`).
trait Num: Copy {
    fn from_point(v: f64) -> Self;
    fn hex(self) -> String;
}
impl Num for f64 {
    fn from_point(v: f64) -> Self {
        v
    }
    fn hex(self) -> String {
        format!("{:016x}", self.to_bits())
    }
}
impl Num for f32 {
    fn from_point(v: f64) -> Self {
        format!("{v}").parse().unwrap_or(f32::NAN)
    }
    fn hex(self) -> String {
        format!("{:08x}", self.to_bits())
    }
}

/// A result of the plain API, written as hexadecimal bits.
trait Pack {
    fn pack(&self) -> String;
}
impl Pack for f64 {
    fn pack(&self) -> String {
        self.hex()
    }
}
impl Pack for f32 {
    fn pack(&self) -> String {
        self.hex()
    }
}
impl Pack for MoistAir {
    fn pack(&self) -> String {
        [
            self.hum_ratio,
            self.t_wet_bulb,
            self.t_dew_point,
            self.rel_hum,
            self.vap_pres,
            self.moist_air_enthalpy,
            self.moist_air_volume,
            self.degree_of_saturation,
        ]
        .map(Num::hex)
        .join(",")
    }
}
impl Pack for MoistAir32 {
    fn pack(&self) -> String {
        [
            self.hum_ratio,
            self.t_wet_bulb,
            self.t_dew_point,
            self.rel_hum,
            self.vap_pres,
            self.moist_air_enthalpy,
            self.moist_air_volume,
            self.degree_of_saturation,
        ]
        .map(Num::hex)
        .join(",")
    }
}
impl<T: Pack> Pack for Result<T, Error> {
    fn pack(&self) -> String {
        match self {
            Ok(v) => v.pack(),
            Err(e) => format!("err:{e:?}"),
        }
    }
}

type Call<T> = fn(&[T]) -> Option<String>;
type Entry<T> = (&'static str, Call<T>);

fn entry<T>(name: &'static str, call: Call<T>) -> Entry<T> {
    (name, call)
}

macro_rules! e {
    ($m:ident, $t:ty, $n:ident, 1) => {
        entry::<$t>(stringify!($n), |a| {
            let [x] = *a else { return None };
            Some($m::$n(x).pack())
        })
    };
    ($m:ident, $t:ty, $n:ident, 2) => {
        entry::<$t>(stringify!($n), |a| {
            let [x, y] = *a else { return None };
            Some($m::$n(x, y).pack())
        })
    };
    ($m:ident, $t:ty, $n:ident, 3) => {
        entry::<$t>(stringify!($n), |a| {
            let [x, y, z] = *a else { return None };
            Some($m::$n(x, y, z).pack())
        })
    };
}

/// The functions that every unit system has, plus the extra ones of that system.
macro_rules! table {
    ($m:ident, $t:ty; $( $xn:ident / $xa:tt ),*) => {
        vec![
            e!($m, $t, calc_from_rel_hum, 3),
            e!($m, $t, calc_from_t_dew_point, 3),
            e!($m, $t, calc_from_t_wet_bulb, 3),
            e!($m, $t, degree_of_saturation, 3),
            e!($m, $t, dry_air_density, 2),
            e!($m, $t, dry_air_enthalpy, 1),
            e!($m, $t, dry_air_volume, 2),
            e!($m, $t, hum_ratio_from_enthalpy_and_t_dry_bulb, 2),
            e!($m, $t, hum_ratio_from_rel_hum, 3),
            e!($m, $t, hum_ratio_from_specific_hum, 1),
            e!($m, $t, hum_ratio_from_t_dew_point, 2),
            e!($m, $t, hum_ratio_from_t_wet_bulb, 3),
            e!($m, $t, hum_ratio_from_vap_pres, 2),
            e!($m, $t, moist_air_density, 3),
            e!($m, $t, moist_air_enthalpy, 2),
            e!($m, $t, moist_air_volume, 3),
            e!($m, $t, rel_hum_from_hum_ratio, 3),
            e!($m, $t, rel_hum_from_t_dew_point, 2),
            e!($m, $t, rel_hum_from_t_wet_bulb, 3),
            e!($m, $t, rel_hum_from_vap_pres, 2),
            e!($m, $t, sat_air_enthalpy, 2),
            e!($m, $t, sat_hum_ratio, 2),
            e!($m, $t, sat_vap_pres, 1),
            e!($m, $t, sea_level_pressure, 3),
            e!($m, $t, specific_hum_from_hum_ratio, 1),
            e!($m, $t, standard_atm_pressure, 1),
            e!($m, $t, standard_atm_temperature, 1),
            e!($m, $t, station_pressure, 3),
            e!($m, $t, t_dew_point_from_hum_ratio, 3),
            e!($m, $t, t_dew_point_from_rel_hum, 2),
            e!($m, $t, t_dew_point_from_t_wet_bulb, 3),
            e!($m, $t, t_dew_point_from_vap_pres, 2),
            e!($m, $t, t_dry_bulb_from_enthalpy_and_hum_ratio, 2),
            e!($m, $t, t_dry_bulb_from_moist_air_volume_and_hum_ratio, 3),
            e!($m, $t, t_wet_bulb_from_hum_ratio, 3),
            e!($m, $t, t_wet_bulb_from_rel_hum, 3),
            e!($m, $t, t_wet_bulb_from_t_dew_point, 3),
            e!($m, $t, vap_pres_from_hum_ratio, 2),
            e!($m, $t, vap_pres_from_rel_hum, 2),
            e!($m, $t, vap_pres_from_t_dew_point, 1),
            e!($m, $t, vapor_pressure_deficit, 3),
            $( e!($m, $t, $xn, $xa), )*
        ]
    };
}

/// Parameter names of the functions, and three normal values of each in SI and in IP units.
/// These are inputs of the calls, not expected results.
fn point(is_si: bool, name: &str, i: usize) -> Option<f64> {
    let v: [f64; 3] = match (is_si, name) {
        (true, "t_dry_bulb" | "t_celsius") => [25.0, 15.0, 30.0],
        (false, "t_dry_bulb" | "t_fahrenheit") => [77.0, 59.0, 86.0],
        (true, "t_wet_bulb") => [18.0, 10.0, 22.0],
        (false, "t_wet_bulb") => [64.0, 50.0, 72.0],
        (true, "t_dew_point") => [12.0, 5.0, 20.0],
        (false, "t_dew_point") => [54.0, 41.0, 68.0],
        (_, "rel_hum") => [0.5, 0.7, 0.4],
        (true, "pressure") => [101_325.0, 95_000.0, 100_000.0],
        (false, "pressure") => [14.696, 13.8, 14.5],
        (_, "hum_ratio" | "specific_hum") => [0.008, 0.005, 0.012],
        (true, "enthalpy") => [45_000.0, 30_000.0, 60_000.0],
        (false, "enthalpy") => [30.0, 20.0, 40.0],
        (true, "vap_pres") => [1500.0, 1000.0, 2500.0],
        (false, "vap_pres") => [0.2, 0.15, 0.35],
        (true, "altitude") => [0.0, 500.0, 1500.0],
        (false, "altitude") => [0.0, 1600.0, 5000.0],
        (true, "station_pressure") => [95_000.0, 90_000.0, 85_000.0],
        (false, "station_pressure") => [14.0, 13.0, 12.0],
        (true, "sea_level_pressure") => [101_325.0, 100_000.0, 102_000.0],
        (false, "sea_level_pressure") => [14.696, 14.5, 14.7],
        (true, "volume") => [0.86, 0.83, 0.88],
        (false, "volume") => [13.7, 13.3, 14.0],
        (true, "t_kelvin") => [298.15, 288.15, 303.15],
        (false, "t_rankine") => [536.67, 518.67, 545.67],
        _ => return None,
    };
    v.get(i).copied()
}

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) -> Fallible<()> {
    for item in std::fs::read_dir(dir)? {
        let path = item?.path();
        if path.is_dir() {
            collect_rs(&path, out)?;
        } else if path.extension().is_some_and(|x| x == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

fn normalize(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .replace("( ", "(")
        .replace(", )", ")")
}

/// Every line of a source that starts with `pub ` (a function is read up to its body).
fn public_items(source: &str) -> Vec<String> {
    let mut items = Vec::new();
    let mut lines = source.lines();
    while let Some(line) = lines.next() {
        let t = line.trim();
        if !t.starts_with("pub ") {
            continue;
        }
        let head = t.split('(').next().unwrap_or(t);
        if !head.contains(" fn ") {
            items.push(normalize(t));
            continue;
        }
        let mut text = t.to_owned();
        while !text.contains('{') && !text.trim_end().ends_with(';') {
            let Some(next) = lines.next() else { break };
            text.push(' ');
            text.push_str(next.trim());
        }
        let cut = text.split('{').next().unwrap_or(&text);
        items.push(normalize(cut.trim_end().trim_end_matches(';')));
    }
    items
}

fn build() -> Fallible<String> {
    let root = root();
    let mut out = String::from(
        "# plain_api.txt: pinned plain API of ricemath-psychro. Written by the ignored test\n\
         # write_plain_api_data of tests/plain_api_unchanged.rs (command in its header).\n\
         # Lines: sig<TAB>file<TAB>text; c<TAB>text; bits<TAB>module<TAB>function<TAB>point<TAB>args<TAB>result.\n",
    );
    let mut files = Vec::new();
    collect_rs(&root.join("src"), &mut files)?;
    files.sort();
    for file in &files {
        let rel = file
            .strip_prefix(&root)?
            .to_string_lossy()
            .replace('\\', "/");
        for item in public_items(&std::fs::read_to_string(file)?) {
            writeln!(out, "sig\t{rel}\t{item}")?;
        }
    }
    let header = std::fs::read_to_string(root.join("capi/generated/ricemath_psychro.h"))?;
    for line in header.lines() {
        let starts_plain = line.chars().next().is_some_and(|c| c.is_ascii_alphabetic());
        if starts_plain && line.contains("rm_psychro_") && line.contains('(') {
            writeln!(out, "c\t{}", normalize(line))?;
        }
    }
    bits_si_f64(&mut out)?;
    bits_si_f32(&mut out)?;
    bits_ip_f64(&mut out)?;
    bits_ip_f32(&mut out)?;
    Ok(out)
}

/// Parameter names of the public function `name` of the source file `file`.
fn params(file: &str, name: &str) -> Fallible<Vec<String>> {
    let source = std::fs::read_to_string(root().join(file))?;
    let prefix = format!("pub fn {name}(");
    for item in public_items(&source) {
        if let Some(rest) = item.strip_prefix(&prefix) {
            let list = rest.split(')').next().unwrap_or("");
            return Ok(list
                .split(',')
                .filter_map(|p| p.split(':').next())
                .map(|p| p.trim().to_owned())
                .filter(|p| !p.is_empty())
                .collect());
        }
    }
    Err(format!("no public function {name} in {file}").into())
}

fn bits_for<T: Num>(
    out: &mut String,
    module: &str,
    file: &str,
    is_si: bool,
    table: Vec<Entry<T>>,
) -> Fallible<()> {
    for (name, call) in table {
        let names = params(file, name)?;
        for i in 0..3 {
            let mut args = Vec::new();
            for p in &names {
                let v = point(is_si, p, i)
                    .ok_or_else(|| format!("no point for parameter {p} of {module}::{name}"))?;
                args.push(T::from_point(v));
            }
            let result = call(&args).ok_or_else(|| format!("arity of {module}::{name}"))?;
            let shown = args.iter().map(|a| a.hex()).collect::<Vec<_>>().join(",");
            writeln!(out, "bits\t{module}\t{name}\t{i}\t{shown}\t{result}")?;
        }
    }
    Ok(())
}

fn bits_si_f64(out: &mut String) -> Fallible<()> {
    let t = table!(si, f64; t_celsius_from_t_kelvin / 1, t_kelvin_from_t_celsius / 1);
    bits_for(out, "si", "src/si.rs", true, t)
}
fn bits_si_f32(out: &mut String) -> Fallible<()> {
    let t = table!(si32, f32; t_celsius_from_t_kelvin / 1, t_kelvin_from_t_celsius / 1);
    bits_for(out, "si32", "src/si32.rs", true, t)
}
fn bits_ip_f64(out: &mut String) -> Fallible<()> {
    let t = table!(ip, f64; t_fahrenheit_from_t_rankine / 1, t_rankine_from_t_fahrenheit / 1);
    bits_for(out, "ip", "src/ip.rs", false, t)
}
fn bits_ip_f32(out: &mut String) -> Fallible<()> {
    let t = table!(ip32, f32; t_fahrenheit_from_t_rankine / 1, t_rankine_from_t_fahrenheit / 1);
    bits_for(out, "ip32", "src/ip32.rs", false, t)
}

/// Problems of `current` against `pinned`; empty when every pinned line still holds.
/// Lines only in `current` (a new function) are allowed.
fn differences(pinned: &str, current: &str) -> Vec<String> {
    let mut problems = Vec::new();
    let mut rest: Vec<&str> = current
        .lines()
        .filter(|l| !l.starts_with("bits\t") && !l.starts_with('#'))
        .collect();
    let now_bits: std::collections::HashMap<String, &str> = current
        .lines()
        .filter(|l| l.starts_with("bits\t"))
        .filter_map(|l| {
            let f: Vec<&str> = l.splitn(5, '\t').collect();
            Some((f.get(..4)?.join("\t"), *f.get(4)?))
        })
        .collect();
    for line in pinned.lines().filter(|l| !l.starts_with('#')) {
        if line.starts_with("bits\t") {
            let f: Vec<&str> = line.splitn(5, '\t').collect();
            let (Some(key), Some(value)) = (f.get(..4).map(|k| k.join("\t")), f.get(4)) else {
                problems.push(format!("malformed pinned line: {line}"));
                continue;
            };
            let label = key.replacen("bits\t", "", 1).replace('\t', " point ");
            match now_bits.get(&key) {
                None => problems.push(format!("function missing: {label}")),
                Some(now) if now != value => problems.push(format!(
                    "result or argument bits changed: {label}: pinned {value}, now {now}"
                )),
                Some(_) => {}
            }
        } else if let Some(at) = rest.iter().position(|l| *l == line) {
            rest.swap_remove(at);
        } else {
            problems.push(format!("signature changed or missing: {line}"));
        }
    }
    problems
}

#[test]
fn plain_api_agrees_with_pinned_data() -> Fallible<()> {
    // Given the head, when the sources are read and the functions called, then every pinned
    // signature and result bit of tests/data/plain_api.txt is still there.
    let pinned = std::fs::read_to_string(root().join("tests/data/plain_api.txt"))?;
    let problems = differences(&pinned, &build()?);
    assert!(
        problems.is_empty(),
        "plain API changed:\n{}",
        problems.join("\n")
    );
    Ok(())
}

#[test]
fn pinned_data_is_not_trivial() -> Fallible<()> {
    // Given the data, when counted, then all four modules, the C header and 3 points are pinned.
    let pinned = std::fs::read_to_string(root().join("tests/data/plain_api.txt"))?;
    for module in ["si", "si32", "ip", "ip32"] {
        let n = pinned
            .lines()
            .filter(|l| l.starts_with(&format!("bits\t{module}\t")))
            .count();
        assert!(n >= 43 * 3, "module {module} has {n} pinned results");
    }
    assert!(pinned.lines().filter(|l| l.starts_with("c\t")).count() >= 100);
    Ok(())
}

#[test]
fn changed_argument_type_is_reported_by_name() -> Fallible<()> {
    // Given a pinned signature with another argument type, when compared, then it fails and
    // names the function.
    let current = build()?;
    let pinned = current.replace(
        "pub fn sat_vap_pres(t_dry_bulb: f64)",
        "pub fn sat_vap_pres(t_dry_bulb: f32)",
    );
    assert_ne!(
        pinned, current,
        "the signature of sat_vap_pres was not found"
    );
    let problems = differences(&pinned, &current);
    assert!(
        problems.iter().any(|p| p.contains("sat_vap_pres")),
        "{problems:?}"
    );
    Ok(())
}

#[test]
fn changed_result_bit_is_reported_by_name() -> Fallible<()> {
    // Given a pinned result with one bit changed, when compared, then it fails and names the
    // function.
    let current = build()?;
    let line = current
        .lines()
        .find(|l| l.starts_with("bits\tsi\tcalc_from_rel_hum\t0\t"))
        .ok_or("no pinned point")?;
    let (head, last) = line.split_at(line.len() - 1);
    let flipped = format!("{head}{}", if last == "0" { '1' } else { '0' });
    let pinned = current.replace(line, &flipped);
    let problems = differences(&pinned, &current);
    assert!(
        problems.iter().any(|p| p.contains("calc_from_rel_hum")),
        "{problems:?}"
    );
    Ok(())
}

#[test]
fn missing_function_fails_and_new_function_is_allowed() -> Fallible<()> {
    // Given a pinned function that the head lacks, when compared, then it fails; given a new
    // function at the head, then it passes.
    let current = build()?;
    let with_extra = format!("{current}sig\tsrc/si.rs\tpub fn removed_function(x: f64) -> f64\n");
    let problems = differences(&with_extra, &current);
    assert!(
        problems.iter().any(|p| p.contains("removed_function")),
        "{problems:?}"
    );
    let kept: Vec<&str> = current
        .lines()
        .filter(|l| !l.contains("pub fn sat_vap_pres("))
        .collect();
    let without = kept.join("\n");
    assert_eq!(differences(&without, &current), Vec::<String>::new());
    Ok(())
}

#[test]
#[ignore = "writes tests/data/plain_api.txt; run by hand, see the header of this file"]
fn write_plain_api_data() -> Fallible<()> {
    std::fs::write(root().join("tests/data/plain_api.txt"), build()?)?;
    Ok(())
}
