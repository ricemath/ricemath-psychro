//! Kernel selection seen through `batch_kernel`. The choice is made once per process, so the
//! override cases run in a child process: this test binary, started again with the variable set.
use ricemath_psychro::batch::batch_kernel;
use std::process::Command;

const VAR: &str = "RICEMATH_PSYCHRO_BATCH_KERNEL";

fn detected_name() -> &'static str {
    if cfg!(all(
        feature = "simd",
        target_arch = "aarch64",
        target_feature = "neon"
    )) {
        return "aarch64 neon";
    }
    #[cfg(all(feature = "simd", feature = "std", target_arch = "x86_64"))]
    if std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma") {
        return "x86-64-v3 avx2";
    }
    "scalar"
}

fn child_reports(value: Option<&str>) -> String {
    let exe = std::env::current_exe().unwrap();
    let mut cmd = Command::new(exe);
    cmd.args([
        "--exact",
        "child_prints_kernel",
        "--nocapture",
        "--test-threads=1",
    ]);
    cmd.env_remove(VAR);
    if let Some(v) = value {
        cmd.env(VAR, v);
    }
    cmd.env("MUTANTS_12_CHILD", "1");
    let out = cmd.output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    text.lines()
        .find_map(|l| l.split_once("KERNEL=").map(|(_, k)| k.trim().to_owned()))
        .expect("child printed no kernel")
}

#[test]
fn child_prints_kernel() {
    if std::env::var_os("MUTANTS_12_CHILD").is_some() {
        println!("KERNEL={}", batch_kernel());
    }
}

#[test]
fn default_selection_matches_the_cpu() {
    assert_eq!(child_reports(None), detected_name());
}

#[test]
fn scalar_override_selects_scalar() {
    assert_eq!(child_reports(Some("scalar")), "scalar");
}

#[test]
fn other_override_value_keeps_the_detected_kernel() {
    assert_eq!(child_reports(Some("avx2")), detected_name());
}
