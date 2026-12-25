//! Bindings B: the C header lists the comfort and air process functions; MATLAB and Octave, R,
//! Fortran and COBOL each bind every one. The list is read from the header at run time.

mod tool_present;
use tool_present::tool_present;

use std::fs;
use std::process::Command;

fn read(path: &str) -> String {
    fs::read_to_string(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).expect(path)
}

fn header_functions() -> Vec<String> {
    read("capi/generated/ricemath_psychro_comfort.h")
        .lines()
        .filter_map(|l| l.strip_prefix("int32_t rm_psychro_"))
        .map(|rest| rest.split('(').next().unwrap().to_string())
        .collect()
}

fn missing(file: &str, key: impl Fn(&str) -> String) -> Vec<String> {
    let text = read(file);
    header_functions()
        .into_iter()
        .filter(|n| !text.contains(&key(n)))
        .collect()
}

fn run_generator(args: &[&str]) {
    if !tool_present("python3", "--version") {
        return;
    }
    let out = Command::new("python3")
        .arg("-I")
        .args(args)
        .current_dir(env!("CARGO_MANIFEST_DIR"))
        .output()
        .expect("python3");
    assert!(
        out.status.success(),
        "{args:?}: {}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn header_lists_functions() {
    assert!(header_functions().len() >= 40);
}

#[test]
fn matlab_binds_every_function() {
    for n in header_functions() {
        let path = format!("matlab/generated/+ricemath/+psychro/{n}.m");
        assert!(
            fs::metadata(format!("{}/{path}", env!("CARGO_MANIFEST_DIR"))).is_ok(),
            "{path}"
        );
    }
    let m = missing("matlab/generated/ricemath_psychro_mex_table.h", |n| {
        format!("rm_psychro_{n}(")
    });
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn r_binds_every_function() {
    let m = missing("r/R/comfort.R", |n| format!("\n{n} <- function("));
    assert!(m.is_empty(), "{m:?}");
    let m = missing("r/NAMESPACE", |n| format!("export({n})\n"));
    assert!(m.is_empty(), "{m:?}");
    let m = missing("r/src/comfort_table.h", |n| format!("rm_psychro_{n}("));
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn fortran_binds_every_function() {
    let m = missing("fortran/src/ricemath_psychro_comfort.f90", |n| {
        format!("bind(C, name=\"rm_psychro_{n}\")")
    });
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn cobol_binds_every_function() {
    let m = missing("cobol/test/callcomfort.cob", |n| {
        format!("CALL \"rm_psychro_{n}\"")
    });
    assert!(m.is_empty(), "{m:?}");
    let m = missing("cobol/copy/RMPSYCF.cpy", |n| format!("VALUE \"{n}\""));
    assert!(m.is_empty(), "{m:?}");
}

#[test]
fn replay_tests_use_reference_rows() {
    for (f, k) in [
        (
            "matlab/tests/test_comfort.m",
            "tests/fixtures/comfort/comfort.tsv",
        ),
        ("r/tests/testthat/test-comfort.R", "comfort.tsv"),
    ] {
        assert!(read(f).contains(k), "{f}");
    }
}

#[test]
fn generators_are_stable() {
    run_generator(&["tools/gen_comfort_bindings_b.py", "--check"]);
    run_generator(&["tools/matlab/gen_mex.py", "--check"]);
    run_generator(&["r/tools/gen_r.py", "--check"]);
}
