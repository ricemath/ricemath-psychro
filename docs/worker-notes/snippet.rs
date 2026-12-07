
fn read_pinned_upstream(root: &std::path::Path) -> String {
    let git = |args: &[&str]| {
        std::process::Command::new("/usr/bin/git")
            .args(args)
            .current_dir(root)
            .output()
            .expect("git runs")
            .stdout
    };
    let head = String::from_utf8(git(&["rev-parse", "HEAD"])).expect("utf8");
    assert_eq!(head.trim(), "3066345dc8cf91bf59134147cf917f982c1fce13");
    let file = "src/python/psychrolib/__init__.py";
    let committed = git(&["show", &format!("HEAD:{file}")]);
    let disk = std::fs::read(root.join(file)).expect("upstream source");
    assert_eq!(disk, committed, "upstream source differs from the pinned commit");
    String::from_utf8(disk).expect("utf8 source")
}

/// Given the pinned upstream checkout (RICEMATH_PSYCHROLIB_SRC), when public upstream
/// functions are compared with the spec mappings, then the set difference is complete.
#[test]
fn upstream_inventory_set_difference() {
    let Some(root) = std::env::var_os("RICEMATH_PSYCHROLIB_SRC") else {
        eprintln!("upstream inventory unavailable: set RICEMATH_PSYCHROLIB_SRC to the pinned checkout");
        return;
    };
    let source = read_pinned_upstream(std::path::Path::new(&root));
    let upstream: std::collections::BTreeSet<String> = source
        .lines()
        .filter_map(|l| l.strip_prefix("def "))
        .filter_map(|l| l.split('(').next())
        .filter(|n| !n.starts_with('_'))
        .map(str::to_string)
        .collect();
    let mapped: std::collections::BTreeSet<String> = common::spec_names()
        .into_iter()
        .map(|n| {
            load_spec(&n).raw["upstream"]["name"]
                .as_str()
                .expect("upstream name")
                .to_string()
        })
        .collect();
    let missing: Vec<_> = mapped.difference(&upstream).collect();
    assert!(missing.is_empty(), "mapped names absent upstream: {missing:?}");
    let excluded: Vec<_> = upstream.difference(&mapped).collect();
    eprintln!("upstream public functions not mapped to a spec: {excluded:?}");
}

/// Given the recorded table, when X cells are read, then each is a number or an explicit reason.
#[test]
fn fresh_x_cells_are_numbers_or_explicit_reasons() {
    let known = [
        "unavailable:no-upstream",
        "unavailable:upstream-rejected",
        "unavailable:upstream-nonfinite",
    ];
    let header = FRESH.lines().next().expect("header");
    let pinned = header.contains("upstream 3066345dc8cf91bf59134147cf917f982c1fce13");
    for c in fresh_rows() {
        let x = c[9];
        let ok = x == "-" || known.contains(&x) || x.parse::<f64>().is_ok_and(f64::is_finite);
        assert!(ok, "X cell is neither a number nor a named reason: {}", c.join(" "));
        if !pinned {
            assert!(x == "-" || x.starts_with("unavailable:"), "X without pin: {}", c.join(" "));
        }
    }
}
