//! Derive named f32 exports from the existing dispatcher table, preserving its index order.
use core::{error::Error, fmt::Write as _};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=src/table.rs");
    let table = fs::read_to_string("src/table.rs")?;
    let mut exports = String::new();
    for (index, name) in table
        .lines()
        .filter_map(|line| line.trim().strip_prefix("name: \"")?.split('"').next())
        .enumerate()
    {
        write!(
            exports,
            "#[doc = \"Calls `{name}` using the f32 buffers (0 SI, 1 IP).\"]\n\
             #[unsafe(no_mangle)]\n\
             pub extern \"C\" fn {name}_f32(variant: u32) -> i32 {{ psy_call_f32({index}, variant) }}\n"
        )?;
    }
    let out_dir = env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    fs::write(PathBuf::from(out_dir).join("exports.rs"), exports)?;
    Ok(())
}
