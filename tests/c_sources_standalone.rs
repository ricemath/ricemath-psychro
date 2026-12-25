//! The hand-written C sources find the generated headers with no `-I` flag, so a lint run
//! without compile flags reports no missing header (and no error that follows from it).
#![cfg(unix)]

use std::process::Command;

mod tool_present;
use tool_present::tool_present;

#[test]
fn c_sources_compile_without_include_flags() {
    if !tool_present("cc", "--version") {
        return;
    }
    let files = [
        "capi/tests/smoke.c",
        "capi/examples/example.c",
        "capi/tests/replay.c",
        "capi/tests/threads.c",
    ];
    for file in files {
        let status = Command::new("cc")
            .args(["-std=c99", "-Werror", "-fsyntax-only", file])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .status();
        assert!(status.is_ok_and(|s| s.success()), "{file} does not compile");
    }
}
