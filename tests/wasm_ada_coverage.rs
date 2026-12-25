//! Coverage: every function of the C header `capi/generated/ricemath_psychro_comfort.h` is in
//! `wasm/`, in `ada/` and in `excel/`, or has an exception with a reason below.
//! Given a copy of a folder without one function, when the check runs, then it fails and names it.

use std::fs;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn header_functions() -> Vec<String> {
    read("capi/generated/ricemath_psychro_comfort.h")
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_psychro_"))
        .map(|r| r.split('(').next().unwrap().to_string())
        .collect()
}

/// Names of the header that `text` does not have, as `is_in(text, name)` decides. A name that
/// `except` explains is not counted.
fn missing(
    text: &str,
    is_in: impl Fn(&str, &str) -> bool,
    except: impl Fn(&str) -> bool,
) -> Vec<String> {
    header_functions()
        .into_iter()
        .filter(|n| !except(n) && !is_in(text, n))
        .collect()
}

// wasm: the tables name each function as a string or as the first argument of a macro. The
// `_f32` names of the header are the f32 call of the function with the same name.
fn wasm_has(text: &str, name: &str) -> bool {
    let n = name.strip_suffix("_f32").unwrap_or(name);
    text.contains(&format!("\"{n}\"")) || text.contains(&format!("two!({n},"))
}

fn wasm_text() -> String {
    read("wasm/src/comfort.rs") + &read("wasm/src/process.rs")
}

// Ada: `Heat_Index_F` for `heat_index_f`; `Band` for `humidex_band`; the IP process forms are in `Process` without suffix.
fn ada_name(name: &str) -> String {
    // Another name: the band of a humidex value is `Comfort.Band`.
    if name == "humidex_band" {
        return "Band".to_string();
    }
    let base = name.strip_suffix("_ip").unwrap_or(name);
    base.split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next().map_or(String::new(), |f| {
                f.to_uppercase().collect::<String>() + c.as_str()
            })
        })
        .collect::<Vec<_>>()
        .join("_")
}

fn ada_has(text: &str, name: &str) -> bool {
    text.contains(&format!("function {} ", ada_name(name)))
        || text.contains(&format!("function {}\n", ada_name(name)))
}

fn ada_text() -> String {
    read("ada/src/ricemath_psychro-comfort.ads") + &read("ada/src/ricemath_psychro-process.ads")
}

// Reasons: the 32-bit forms are the Float instance of the generic packages; the Ada SI package
// has no enthalpy, wet-bulb or volume function, which the SI process forms need.
fn ada_exception(name: &str) -> bool {
    name.ends_with("_f32")
        || (name.ends_with("_si")
            && !name.starts_with("heat_")
            && !name.starts_with("wind_")
            && !name.starts_with("humidex"))
}

#[test]
fn wasm_has_every_function_of_the_header() {
    assert_eq!(
        missing(&wasm_text(), wasm_has, |_| false),
        Vec::<String>::new()
    );
}

#[test]
fn ada_has_every_function_of_the_header() {
    assert_eq!(
        missing(&ada_text(), ada_has, ada_exception),
        Vec::<String>::new()
    );
}

// Excel: IP is the plain name, SI has the prefix `si_` (`mix_streams_si` is `si_mix_streams`).
// Reason for the exception: the `_f32` forms of the comfort indices are not offered, because a
// worksheet number is a double; the double function is the one to call.
fn excel_has(text: &str, name: &str) -> bool {
    let id = match name.strip_suffix("_si") {
        Some(base) => format!("si_{base}"),
        None => name.strip_suffix("_ip").unwrap_or(name).to_string(),
    };
    text.contains(&format!("export function {id}("))
}

fn excel_text() -> String {
    read("excel/src/comfort.ts") + &read("excel/src/process.ts")
}

#[test]
fn excel_has_every_function_of_the_header() {
    assert_eq!(
        missing(&excel_text(), excel_has, |n| n.ends_with("_f32")),
        Vec::<String>::new()
    );
}

#[test]
fn the_check_names_an_excel_function_that_a_copy_does_not_have() {
    let e = excel_text().replace("export function si_coil_bypass(", "export function gone(");
    assert_eq!(
        missing(&e, excel_has, |n| n.ends_with("_f32")),
        ["coil_bypass_si"]
    );
}

#[test]
fn the_check_names_a_function_that_a_copy_does_not_have() {
    let w = wasm_text().replace("\"coil_bypass_si\"", "\"gone\"");
    assert_eq!(missing(&w, wasm_has, |_| false), ["coil_bypass_si"]);
    let a = ada_text().replace("function Humidex_From_Rh ", "function Humidex_Gone ");
    assert_eq!(missing(&a, ada_has, ada_exception), ["humidex_from_rh"]);
}
