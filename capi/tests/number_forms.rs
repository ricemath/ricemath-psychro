//! The number forms of the C library: the coverage of docs/number-forms.tsv and the edge inputs.
//! The call of each form with its example is in `number_forms_generated.rs`.

use core::error::Error;
use ricemath_psychro_capi::*;
use std::fs;
use std::path::PathBuf;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> Result<String, Box<dyn Error>> {
    Ok(fs::read_to_string(root().join(path))?)
}

fn number_types_section() -> Result<String, Box<dyn Error>> {
    let page = read("docs/c-api.md")?;
    let start = page
        .find("## Number types")
        .ok_or("docs/c-api.md has no `## Number types`")?;
    let rest = &page[start + 3..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    Ok(rest[..end].to_string())
}

#[test]
fn every_form_of_the_list_is_in_the_header_or_the_page_says_why_not() -> Result<(), Box<dyn Error>>
{
    // Given a form in docs/number-forms.tsv, when the coverage runs, then C has it or its page says why not.
    let headers: String = [
        "ricemath_psychro.h",
        "ricemath_psychro_comfort.h",
        "ricemath_psychro_whole_task.h",
        "ricemath_psychro_forms.h",
    ]
    .iter()
    .map(|h| read(&format!("capi/generated/{h}")))
    .collect::<Result<_, _>>()?;
    let section = number_types_section()?;
    let list = read("docs/number-forms.tsv")?;
    let mut checked = 0;
    for line in list.lines().skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        let (module, name) = (c[0], c[1]);
        let names: Vec<String> = match module {
            "si" | "whole_task" => vec![format!("rm_psychro_{name}_si")],
            "ip" => vec![format!("rm_psychro_{name}_ip")],
            "process" => vec![
                format!("rm_psychro_{name}_si"),
                format!("rm_psychro_{name}_ip"),
            ],
            "comfort" => vec![format!("rm_psychro_{name}")],
            _ => continue,
        };
        for cname in names {
            for (column, ending) in [(2, "_f32"), (5, "_ratio"), (6, "_i64")] {
                if c[column] == "-" {
                    continue;
                }
                checked += 1;
                let wanted = format!("{cname}{ending}(");
                assert!(
                    headers.contains(&wanted) || section.contains(name),
                    "{wanted} is not in the headers and the page does not name {name}"
                );
            }
        }
    }
    assert!(checked > 300, "only {checked} forms checked");
    Ok(())
}

fn ratio(num: i64, den: i64) -> RmRatio {
    RmRatio { num, den }
}

#[test]
fn an_integer_above_2_pow_53_is_an_error() {
    // Given 2^53 + 1, when a function with a rounded form gets it, then the result is an error.
    let big = 9_007_199_254_740_993_i64;
    let mut out = 7.0_f64;
    // SAFETY: `out` is a local number.
    let a = unsafe { rm_psychro_heat_index_f_i64(big, 1, &raw mut out) };
    // SAFETY: `out` is a local number.
    let b = unsafe { rm_psychro_heat_index_f_ratio(ratio(big, 1), ratio(1, 2), &raw mut out) };
    assert_eq!((a & 255, a >> 8), (1, 1));
    assert_eq!((b & 255, b >> 8), (1, 1));
    assert_eq!(out.to_bits(), 7.0_f64.to_bits(), "no output on error");
    // 2^53 itself is exact: the form gives what the plain function gives.
    let mut plain = 0.0_f64;
    // SAFETY: `out` and `plain` are local numbers.
    let c = unsafe { rm_psychro_heat_index_f_i64(1 << 53, 1, &raw mut out) };
    // SAFETY: `plain` is a local number.
    let d = unsafe { rm_psychro_heat_index_f(9_007_199_254_740_992.0, 1.0, &raw mut plain) };
    assert_eq!(c, d);
}

#[test]
fn an_exact_result_that_cannot_be_exact_is_an_error_or_exact() {
    // Given 2^53 + 1 and an exact function, when it runs, then the result is exact or an error.
    let big = 9_007_199_254_740_993_i64;
    let mut out = ratio(0, 1);
    // SAFETY: `out` is a local structure.
    let code = unsafe { rm_psychro_bypass_factor_of_si_i64(big, 2, 1, &raw mut out) };
    assert_eq!(
        (code & 255, code >> 8),
        (1, 1),
        "the integer is refused, not rounded"
    );
    let mut out = ratio(0, 1);
    // SAFETY: `out` is a local structure.
    let code = unsafe {
        rm_psychro_mix_fraction_for_humidity_si_ratio(
            ratio(1, 100),
            ratio(1, 250),
            ratio(1, 125),
            &raw mut out,
        )
    };
    assert_eq!((code, out.num, out.den), (0, 2, 3));
}

#[test]
fn a_denominator_of_0_is_an_error() {
    // Given a ratio with the denominator 0, when a function gets it, then the code names the input.
    let mut out = 0.0_f64;
    // SAFETY: `out` is a local number.
    let code = unsafe { rm_psychro_heat_index_f_ratio(ratio(90, 1), ratio(1, 0), &raw mut out) };
    assert_eq!((code & 255, code >> 8), (1, 2));
    let mut exact = ratio(0, 1);
    // SAFETY: `exact` is a local structure.
    let code = unsafe {
        rm_psychro_mix_fraction_for_humidity_si_ratio(
            ratio(1, 0),
            ratio(1, 250),
            ratio(1, 125),
            &raw mut exact,
        )
    };
    assert_eq!((code & 255, code >> 8), (1, 1));
}

#[test]
fn a_result_above_the_range_of_f32_is_an_error() {
    // Given inputs whose result is above the range of `f32`, when the `_f32` form runs, then it is an error.
    let mut out = 5.0_f32;
    // SAFETY: `out` is a local number.
    let code = unsafe {
        rm_psychro_dry_air_mass_flow_si_f32(3.0e38, 20.0, 0.005, 101_325.0, &raw mut out)
    };
    assert_ne!(code, 0);
    assert_eq!(out.to_bits(), 5.0_f32.to_bits(), "no output on error");
}
