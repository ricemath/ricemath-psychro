//! Checks that release-ci.yml tests the crate package as the user gets it.
#![cfg(test)]

use std::fs;

fn read(rel: &str) -> Result<String, String> {
    let path = format!("{}/../{}", env!("CARGO_MANIFEST_DIR"), rel);
    fs::read_to_string(&path).map_err(|e| format!("cannot read {path}: {e}"))
}

/// The text of one job: from its header line to the next header at the same depth.
fn job<'a>(text: &'a str, name: &str) -> Result<&'a str, String> {
    let head = format!("\n  {name}:\n");
    let start = text.find(&head).ok_or_else(|| format!("no job {name}"))?;
    let rest = &text[start + 1..];
    let end = rest[head.len() - 1..]
        .find("\n  ")
        .map_or(rest.len(), |_| {
            rest[head.len() - 1..]
                .lines()
                .skip(1)
                .scan(head.len() - 1, |pos, line| {
                    let at = *pos;
                    *pos += line.len() + 1;
                    Some((at, line))
                })
                .find(|(_, l)| l.starts_with("  ") && !l.starts_with("   ") && l.ends_with(':'))
                .map_or(rest.len(), |(at, _)| at + head.len() - 1)
        });
    Ok(&rest[..end.min(rest.len())])
}

fn need(ok: bool, msg: &str) -> Result<(), String> {
    if ok { Ok(()) } else { Err(msg.to_string()) }
}

const PATCH: &str = "patch.crates-io.ricemath-core.path=\\\"vendor/generated/num-core\\\"";

fn check_common(name: &str, text: &str) -> Result<(), String> {
    let plain = text.replace("\\\"", "\"");
    need(
        plain.contains("patch.crates-io.ricemath-core.path=\"vendor/generated/num-core\""),
        &format!("{name}: the core patch is not set with --config"),
    )?;
    need(
        text.contains("cargo package --no-verify --allow-dirty --locked --config"),
        &format!("{name}: cargo package needs --locked and the core patch"),
    )?;
    need(
        text.contains("expected exactly one .crate file"),
        &format!("{name}: no check for exactly one .crate file"),
    )?;
    need(
        text.contains("cp -R vendor/generated/num-core"),
        &format!("{name}: the core is not copied into the unpacked folder"),
    )?;
    need(
        text.contains("for this test only"),
        &format!("{name}: no line that says the copy is for the test only"),
    )?;
    need(
        text.contains("--release") && text.contains("--config \"$cfg\""),
        &format!("{name}: the test of the package needs --release and the patch"),
    )
}

#[test]
fn native_alpine_and_emulated_jobs_test_the_unpacked_package() -> Result<(), String> {
    let _ = PATCH;
    let text = read(".github/workflows/release-ci.yml")?;
    let native = job(&text, "native")?;
    check_common("native", native)?;
    need(
        native.contains("cygpath -u"),
        "native: the Windows folder must go through cygpath -u",
    )?;
    need(
        native.contains("--workspace --exclude \"$LIB_CRATE\""),
        "native: the other crates keep their tests",
    )?;
    let musl = job(&text, "musl")?;
    check_common("alpine", musl)?;
    need(
        musl.contains("\"${CARGO_TARGET_DIR:-target}/package/"),
        "alpine: package folder is ${CARGO_TARGET_DIR:-target}/package",
    )?;
    need(
        musl.contains("--workspace --exclude \"$LIB_CRATE\""),
        "alpine: the other crates keep their tests",
    )?;
    let emulated = job(&text, "emulated")?;
    check_common("emulated", emulated)?;
    need(
        emulated.contains("cross test --release --target ${{ matrix.target }}"),
        "emulated: cross test --release --target in the unpacked folder",
    )?;
    need(
        emulated.contains("CROSS_CONFIG=\"$GITHUB_WORKSPACE/.github/cross.toml\""),
        "emulated: CROSS_CONFIG must be the full path of .github/cross.toml",
    )
}

#[test]
fn cross_config_has_one_table_for_each_matrix_target() -> Result<(), String> {
    let text = read(".github/workflows/release-ci.yml")?;
    let emulated = job(&text, "emulated")?;
    let cross = read(".github/cross.toml")?;
    let mut targets = 0;
    for line in emulated.lines() {
        let Some(target) = line.trim().strip_prefix("- ") else {
            continue;
        };
        if !target.contains("-unknown-linux-") {
            continue;
        }
        targets += 1;
        need(
            cross.contains(&format!("[target.{target}]")),
            &format!("cross.toml has no table for {target}"),
        )?;
    }
    need(targets == 5, "expected 5 emulated targets")?;
    for native in ["s390x-unknown-linux-gnu", "powerpc64le-unknown-linux-gnu"] {
        let at = cross
            .find(&format!("[target.{native}]"))
            .ok_or("missing table")?;
        let table = cross[at..].split("\n\n").next().unwrap_or("");
        need(
            table.contains("runner = \"native\""),
            &format!("{native} needs runner = \"native\""),
        )?;
    }
    Ok(())
}
