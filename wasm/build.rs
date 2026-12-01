//! Derive named f32 exports from the existing dispatcher table, preserving its index order.
#![expect(
    clippy::expect_used,
    clippy::format_push_string,
    reason = "lint standard v1 baseline: refactory clears it"
)]
use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=src/table.rs");
    let table = fs::read_to_string("src/table.rs").expect("dispatcher table");
    let mut exports = String::new();
    for (index, name) in table
        .lines()
        .filter_map(|line| line.trim().strip_prefix("name: \"")?.split('"').next())
        .enumerate()
    {
        exports.push_str(&format!(
            "#[doc = \"Calls `{name}` using the f32 buffers (0 SI, 1 IP).\"]\n\
             #[unsafe(no_mangle)]\n\
             pub extern \"C\" fn {name}_f32(variant: u32) -> i32 {{ psy_call_f32({index}, variant) }}\n"
        ));
    }
    let path = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR")).join("exports.rs");
    fs::write(path, exports).expect("write named exports");
}
