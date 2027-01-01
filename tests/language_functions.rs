//! Compare the language surfaces with declarations read from the C headers at run time.
//! C storage, diagnostic and conversion entry points have different host-language interfaces;
//! those differences are reported separately from missing scalar calculations.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const LANGUAGES: [&str; 13] = [
    "python",
    "go",
    "ada",
    "r",
    "java",
    "csharp",
    "fortran",
    "cobol",
    "perl",
    "matlab",
    "excel",
    "excel-xll",
    "wasm",
];

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn repo_present() -> bool {
    if !root().join("capi").is_dir() {
        eprintln!("SKIP: language coverage needs the repository's capi/ folder");
        return false;
    }
    true
}

#[test]
fn given_xll_uncertainty_wrappers_when_checked_then_only_core_propagation_is_used() {
    if !repo_present() {
        return;
    }
    let inventory = fs::read_to_string(root().join("excel-xll/src/udf_list.h")).unwrap();
    let core = inventory
        .split_once("#define XLL_CORE_UDF_LIST(X)")
        .unwrap()
        .1
        .split("\n#define ")
        .next()
        .unwrap();
    let expected: BTreeSet<_> = core
        .lines()
        .filter_map(|line| line.trim().strip_prefix("X("))
        .map(|line| format!("rm_psychro_{}_propagate", line.split(',').next().unwrap()))
        .collect();
    let generated = fs::read_to_string(root().join("excel-xll/src/uncertain_generated.h")).unwrap();
    let actual: BTreeSet<_> = generated
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .filter(|name| name.starts_with("rm_psychro_") && name.ends_with("_propagate"))
        .map(str::to_owned)
        .collect();
    assert!(!expected.is_empty());
    assert_eq!(actual, expected);
    let abi =
        fs::read_to_string(root().join("capi/generated/ricemath_psychro_uncertain.h")).unwrap();
    for name in actual {
        assert!(
            abi.contains(&format!("{name}(")),
            "missing core ABI: {name}"
        );
    }
}

fn normal(name: &str) -> String {
    name.chars()
        .filter(|c| *c != '_')
        .flat_map(char::to_lowercase)
        .collect()
}

fn tokens(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter(|l| {
            let s = l.trim_start();
            !["//", "--", "#", "*", "!", "%"]
                .iter()
                .any(|prefix| s.starts_with(prefix))
        })
        .flat_map(|l| l.split(|c: char| !c.is_ascii_alphanumeric() && c != '_'))
        .filter(|s| !s.is_empty())
        .map(normal)
        .collect()
}

fn sources(path: &Path) -> String {
    let mut text = String::new();
    for item in fs::read_dir(path).expect("language source folder") {
        let path = item.expect("source entry").path();
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.starts_with('.')
            || name.contains("test")
            || matches!(name, "internal" | "examples" | "target" | "node_modules")
        {
            continue;
        }
        if path.is_dir() {
            text.push_str(&sources(&path));
        } else if matches!(
            path.extension().and_then(|s| s.to_str()),
            Some(
                "js" | "py"
                    | "go"
                    | "ads"
                    | "adb"
                    | "R"
                    | "c"
                    | "h"
                    | "java"
                    | "cs"
                    | "f90"
                    | "cpy"
                    | "pm"
                    | "m"
                    | "ts"
                    | "rs"
            )
        ) {
            text.push('\n');
            text.push_str(&fs::read_to_string(path).expect("source text"));
        }
    }
    text
}

fn language_text(language: &str) -> String {
    let folder = match language {
        "python" => "python/pyrmathpsychro",
        "ada" => "ada/src",
        "java" => "java/src/main",
        "csharp" => "csharp/src",
        "fortran" => "fortran/src",
        "cobol" => "cobol/copy",
        "perl" => "perl/lib",
        "excel" => "excel/src",
        "excel-xll" => "excel-xll/src",
        "wasm" => "wasm/src",
        other => other,
    };
    if language == "python" {
        // The dispatcher table, rather than generated help text, defines the scalar surface.
        return [
            "generated/table.py",
            "comfort.py",
            "comfort_u.py",
            "whole_task.py",
            "generated/forms.py",
        ]
        .iter()
        .map(|file| fs::read_to_string(root().join(folder).join(file)).expect("Python dispatcher"))
        .collect::<Vec<_>>()
        .join("\n");
    }
    let mut text = sources(&root().join(folder));
    if language == "wasm" {
        text.push_str(
            &fs::read_to_string(root().join("wasm/js/forms-table.js"))
                .expect("JavaScript number forms"),
        );
    }
    text
}

fn declarations(header: &str) -> Vec<String> {
    fs::read_to_string(root().join("capi/generated").join(header))
        .expect("C header")
        .lines()
        .filter_map(|line| {
            line.strip_prefix("int32_t rm_psychro_")
                .or_else(|| line.strip_prefix("const char *rm_psychro_"))
        })
        .map(|line| {
            line.split_once('(')
                .expect("function declaration")
                .0
                .to_owned()
        })
        .collect()
}

fn scalar_parts(name: &str) -> (&str, &str, bool) {
    let (name, single) = name
        .strip_suffix("_f32")
        .map_or((name, false), |s| (s, true));
    for unit in ["si", "ip"] {
        if let Some(base) = name.strip_suffix(&format!("_{unit}")) {
            return (base, unit, single);
        }
    }
    (name, "", single)
}

fn has(names: &BTreeSet<String>, name: &str) -> bool {
    names.contains(&normal(name))
        || names.contains(&normal(&format!("rm_psychro_{name}")))
        || names.contains(&normal(&format!("psychro_{name}")))
}

fn mapped_name(language: &str, name: &str) -> String {
    let (base, unit, single) = scalar_parts(name);
    match language {
        "excel" => match (unit, single) {
            ("si", true) => format!("si32_{base}"),
            ("ip", true) => format!("ip32_{base}"),
            ("si", false) => format!("si_{base}"),
            _ => base.to_owned(),
        },
        "go" if base == "humidex_band" => if single {
            "HumidexBand32"
        } else {
            "HumidexBandOf"
        }
        .to_owned(),
        "go" if single && unit.is_empty() => format!("{base}32"),
        "go" | "ada" | "python" | "r" | "perl" | "wasm" | "cobol" => base.to_owned(),
        _ => name.to_owned(),
    }
}

const ADA_MISSING_SI: &[&str] = &[
    "calc_from_rel_hum",
    "calc_from_t_dew_point",
    "calc_from_t_wet_bulb",
    "degree_of_saturation",
    "dry_air_density",
    "dry_air_enthalpy",
    "dry_air_volume",
    "hum_ratio_from_enthalpy_and_t_dry_bulb",
    "hum_ratio_from_specific_hum",
    "hum_ratio_from_t_wet_bulb",
    "moist_air_density",
    "moist_air_enthalpy",
    "moist_air_volume",
    "rel_hum_from_t_dew_point",
    "rel_hum_from_t_wet_bulb",
    "sat_air_enthalpy",
    "sat_hum_ratio",
    "sea_level_pressure",
    "specific_hum_from_hum_ratio",
    "standard_atm_pressure",
    "standard_atm_temperature",
    "station_pressure",
    "t_celsius_from_t_kelvin",
    "t_kelvin_from_t_celsius",
    "t_dew_point_from_hum_ratio",
    "t_dew_point_from_rel_hum",
    "t_dew_point_from_t_wet_bulb",
    "t_dew_point_from_vap_pres",
    "t_dry_bulb_from_enthalpy_and_hum_ratio",
    "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
    "t_wet_bulb_from_hum_ratio",
    "t_wet_bulb_from_rel_hum",
    "t_wet_bulb_from_t_dew_point",
    "vapor_pressure_deficit",
    "mix_streams",
    "mix_fraction_for_temperature",
    "mix_fraction_for_humidity",
    "sensible_heat",
    "coil_loads",
    "humidify_steam",
    "humidify_adiabatic",
    "coil_bypass",
    "bypass_factor_of",
    "dry_air_mass_flow",
];

fn exception(language: &str, header: &str, name: &str) -> Option<&'static str> {
    let (base, unit, single) = scalar_parts(name);
    if matches!(
        name,
        "error_kind" | "error_kind_name" | "version" | "note_text"
    ) {
        return Some("C diagnostics are translated to host errors and package version metadata");
    }
    if name.contains("_batch") || name.starts_with("stats_") {
        return Some(
            "C batch pointers and RmBatchStats are exposed through host array/statistics APIs, not scalar calls",
        );
    }
    if header.ends_with("_forms.h") && !matches!(language, "python" | "wasm") {
        return Some(
            "this binding accepts floating-point/measured inputs and has no exact rm_ratio or checked int64 conversion gateway",
        );
    }
    if header.ends_with("_whole_task.h") && !matches!(language, "python" | "wasm") {
        return Some(
            "this binding exposes the seven-output calc_from bundles, not the 13-field AirState selector/result ABI",
        );
    }

    if language == "excel-xll" && header.ends_with("_comfort.h") && single {
        return Some("XLL comfort f32 forms are absent");
    }
    if language == "excel" && single && unit.is_empty() {
        return Some(
            "comfort worksheets use double numbers; only core psychrometric calls offer an explicit f32 mode",
        );
    }
    if language == "ada" && unit == "si" && ADA_MISSING_SI.contains(&base) {
        return Some(
            "Ada Si_Units only provides the nine pressure/humidity operations; it has no SI wet/dew-bulb solver, enthalpy or volume API (docs/ada.md)",
        );
    }
    None
}

fn missing(language: &str, header: &str, names: &BTreeSet<String>) -> Vec<String> {
    declarations(header)
        .into_iter()
        .filter(|name| {
            if language == "excel-xll" && header.ends_with("_comfort_uncertain.h") {
                return !has(names, name);
            }
            let mut calculation = name.as_str();
            for suffix in ["_ratio", "_i64", "_propagate", "_u", "_f32", "_u"] {
                if let Some(base) = calculation.strip_suffix(suffix) {
                    calculation = base;
                }
            }
            if exception(language, header, name).is_some()
                || exception(language, header, calculation).is_some()
            {
                return false;
            }
            let lookup = if header.ends_with("_uncertain.h") || header.ends_with("_forms.h") {
                calculation
            } else {
                name
            };
            let mapped = if language == "ada" && lookup == "humidex_band" {
                "Band".to_owned()
            } else {
                mapped_name(language, lookup)
            };
            !(has(names, name)
                || has(names, lookup)
                || has(names, &mapped)
                || (language == "wasm" && lookup == "air_state_si" && has(names, "air_state")))
        })
        .collect()
}

#[test]
fn given_all_languages_when_compared_with_c_headers_then_each_name_is_present_or_explained() {
    if !repo_present() {
        return;
    }
    let headers = [
        "ricemath_psychro.h",
        "ricemath_psychro_comfort.h",
        "ricemath_psychro_uncertain.h",
        "ricemath_psychro_comfort_uncertain.h",
        "ricemath_psychro_whole_task.h",
        "ricemath_psychro_forms.h",
    ];
    let mut failures = Vec::new();
    for language in LANGUAGES {
        let names = tokens(&language_text(language));
        for header in headers {
            for name in missing(language, header, &names) {
                failures.push(format!("{language}: {header}: rm_psychro_{name}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "missing functions without a reason:\n{}",
        failures.join("\n")
    );
}

#[test]
fn given_removed_scalar_when_each_language_is_checked_then_the_c_name_is_reported() {
    if !repo_present() {
        return;
    }
    for language in LANGUAGES {
        let mut names = tokens(&language_text(language));
        let name = "sat_vap_pres_si";
        for key in [name.to_owned(), mapped_name(language, name)] {
            names.remove(&normal(&key));
            names.remove(&normal(&format!("rm_psychro_{key}")));
            names.remove(&normal(&format!("psychro_{key}")));
        }
        assert!(
            missing(language, "ricemath_psychro.h", &names).contains(&name.to_owned()),
            "{language}"
        );
    }
}

#[test]
fn given_new_scalar_when_not_in_a_binding_then_no_general_exception_hides_it() {
    for language in LANGUAGES {
        assert_eq!(
            exception(language, "ricemath_psychro.h", "new_calculation_si"),
            None
        );
        assert!(!has(
            &BTreeSet::new(),
            &mapped_name(language, "new_calculation_si")
        ));
    }
}

#[test]
fn given_xll_comfort_names_when_removed_then_no_exception_hides_them() {
    let names = [
        "heat_index_f",
        "heat_index_c",
        "heat_index_f_or_air",
        "heat_index_c_or_air",
        "wind_chill_f",
        "wind_chill_c",
        "wind_chill_f_or_air",
        "wind_chill_c_or_air",
        "humidex",
        "humidex_from_rh",
        "heat_index_in_fitted_range",
        "humidex_band",
    ];
    let mut names = names.map(str::to_owned).to_vec();
    for base in [
        "mix_streams",
        "mix_fraction_for_temperature",
        "mix_fraction_for_humidity",
        "sensible_heat",
        "coil_loads",
        "humidify_steam",
        "humidify_adiabatic",
        "coil_bypass",
        "bypass_factor_of",
        "dry_air_mass_flow",
    ] {
        for unit in ["si", "ip"] {
            names.push(format!("{base}_{unit}"));
        }
    }
    for name in &names {
        assert_eq!(
            exception("excel-xll", "ricemath_psychro_comfort.h", name),
            None
        );
        assert!(
            exception(
                "excel-xll",
                "ricemath_psychro_comfort.h",
                &format!("{name}_f32")
            )
            .is_some()
        );
    }
    if repo_present() {
        let absent = missing("excel-xll", "ricemath_psychro_comfort.h", &BTreeSet::new());
        assert_eq!(
            absent.into_iter().collect::<BTreeSet<_>>(),
            names.into_iter().collect()
        );
    }
}

#[test]
fn given_xll_measured_comfort_names_when_removed_then_each_missing_export_is_reported() {
    if !repo_present() {
        return;
    }
    let header = "ricemath_psychro_comfort_uncertain.h";
    let expected = declarations(header);
    assert_eq!(expected.len(), 14);
    let names = tokens(&language_text("excel-xll"));
    assert_eq!(missing("excel-xll", header, &names), Vec::<String>::new());
    for name in expected {
        assert_eq!(exception("excel-xll", header, &name), None);
        let mut removed = names.clone();
        for alias in [
            name.clone(),
            format!("rm_psychro_{name}"),
            format!("psychro_{name}"),
        ] {
            removed.remove(&normal(&alias));
        }
        assert!(
            missing("excel-xll", header, &removed).contains(&name),
            "{name}"
        );
    }
}
