//! Checks that the public C header carries no note about who read a source or when.
//! Offline: reads the generated header and runs the cite_text function of tools/spec_read.py
//! through python3 -I (a fixed argument list, no shell).

use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn header_has_no_reader_or_session_text() {
    let header = std::fs::read_to_string(root().join("capi/generated/ricemath_psychro.h"))
        .expect("read ricemath_psychro.h");
    for bad in ["Read: direct", "agent session", "row PSY"] {
        assert!(
            !header.contains(bad),
            "header still contains {bad:?}"
        );
    }
}

#[test]
fn cite_text_adds_no_reader_or_date() {
    // Direct reads: the citation ends after the source, doi and note; no reader name, no date.
    let script = r#"
import sys
sys.path.insert(0, sys.argv[1])
import spec_read
c = {"source": "Test Source.", "locator": "p. 1", "doi": "10.0/x",
     "read": "direct", "read_by": "NAMEX", "read_on": "2026-01-02", "note": "a note"}
out = spec_read.cite_text(c)
assert "NAMEX" not in out and "2026" not in out and "Read:" not in out, out
assert out.endswith("."), out
v = {"source": "Other Source", "read": "via", "via": "Main Source"}
out2 = spec_read.cite_text(v)
assert "(as given in Main Source)" in out2, out2
assert "Read:" not in out2, out2
"#;
    let tools = root().join("tools");
    let status = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(script)
        .arg(tools)
        .status()
        .expect("run python3");
    assert!(status.success(), "cite_text adds a reader name or a date");
}
