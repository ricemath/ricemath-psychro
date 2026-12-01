//! Writes the fixture rows as a plain text table for the C replay (`capi/tests/replay.c`, which
//! describes the line formats). Arguments: the replay config that `examples/validation_report.rs`
//! writes, and the table to write (the gate uses `target/gate/`).
//!
//! f64: every row of every fixture file, with the tolerances and exceptions of the replay config.
//! f32: the rows of the f32 check of the wasm build (`wasm/examples/f32_contract.rs`), expected
//! bit for bit. Numbers have 17 (f64) or 9 (f32) digits: `strtod` reads back the same bits.

#![expect(
    clippy::expect_used,
    clippy::format_push_string,
    clippy::indexing_slicing,
    clippy::panic,
    clippy::print_stdout,
    clippy::unwrap_used,
    reason = "lint standard v1 baseline: refactory clears it"
)]
#[path = "../../tests/common/mod.rs"]
#[expect(
    dead_code,
    reason = "lint standard v1 baseline: shared helpers are only partially used by each target"
)]
mod common;
#[expect(dead_code, reason = "lint standard v1 baseline: refactory clears it")]
#[path = "../../wasm/src/table.rs"]
mod table;

use common::{FIXTURE_KINDS, args_of, dim_of, outputs_of, parse_f64, read_rows, scale_of};
use serde_json::Value;
use std::{collections::BTreeMap, fs, path::Path};
use table::{Entry, TABLE};

type Specs = BTreeMap<String, Value>;

fn entry(name: &str) -> &'static Entry {
    TABLE.iter().find(|e| e.name == name).expect("table entry")
}

fn pos(list: &[&str], name: &str) -> usize {
    list.iter().position(|n| *n == name).expect("known name")
}

/// The outputs of the C function: those of the spec, in its order.
fn outs<'a>(specs: &'a Specs, name: &str, variant: &str) -> Vec<&'a str> {
    let list = specs[name]["variants"][variant]["outputs"].as_array();
    let list = list.expect("spec outputs").iter();
    list.map(|o| o["name"].as_str().expect("name")).collect()
}

fn g(x: f64) -> String {
    format!("{x:.16e}")
}

/// The inputs of a row in the order of the C signature.
fn ins(e: &Entry, v: &Value) -> String {
    let a = args_of(v);
    assert_eq!(a.len(), e.inputs.len(), "{}: inputs", e.name);
    let text: Vec<String> = e.inputs.iter().map(|n| g(a[*n])).collect();
    text.join(" ")
}

/// `a s` of the error rule: K for a solver output (degF divided by 1.8), else relative.
fn rule(solver: bool, variant: &str, q: &str) -> String {
    if solver && matches!(q, "t_dew_point" | "t_wet_bulb") {
        (if variant == "ip" { "0 1.8" } else { "0 1" }).to_string()
    } else {
        format!("1 {}", g(scale_of(q)))
    }
}

/// `n {k want a s}` for the expected outputs of a row.
fn expect(outs: &[&str], v: &Value, rule: impl Fn(&str) -> String) -> String {
    let want = outputs_of(v);
    let mut text = want.len().to_string();
    for (q, w) in &want {
        text += &format!(" {} {} {}", pos(outs, q), g(*w), rule(q));
    }
    text
}

fn line(config: &Value, specs: &Specs, name: &str, row: &Value) -> String {
    let (e, f) = (entry(name), &config["functions"][name]);
    let solver = f["solver"].as_bool().expect("solver");
    let tol = |route: &str| f["tol"][route].as_f64().expect("route tolerance");
    let s = |key: &str| row[key].as_str().expect(key);
    let (id, route, variant) = (s("id"), s("route"), s("variant"));
    let out = outs(specs, name, variant);
    let head = |k: &str| format!("{k} {id} {name} {variant} f64 {}", ins(e, &row["inputs"]));
    if let Some(err) = row.get("error") {
        let kinds = "out_of_range inconsistent_inputs no_convergence non_finite";
        let kinds: Vec<&str> = kinds.split(' ').collect();
        let kind = 1 + pos(&kinds, err["kind"].as_str().expect("kind"));
        let k = e.inputs.iter().position(|n| err["input"] == *n);
        return format!("{} {}", head("E"), kind + k.map_or(0, |k| 256 * (k + 1)));
    }
    match route {
        "O" | "L" | "X" | "M" => {
            let short = id.trim_start_matches("thermo.psychro.");
            let t = config["exceptions"][short].as_f64();
            let exp = expect(&out, &row["expected"], |q| rule(solver, variant, q));
            format!("{} {} {exp}", head("V"), g(t.unwrap_or_else(|| tol(route))))
        }
        "T" => {
            let (a, t) = match row["tolerance"]["rel"].as_f64() {
                Some(rel) => ("1 0", rel),
                None => ("0 1", row["tolerance"]["abs"].as_f64().expect("abs")),
            };
            // d <= rel |want| equals the rule only for a nonzero table value.
            assert!(a == "0 1" || outputs_of(&row["expected"]).values().all(|w| *w != 0.0));
            let exp = expect(&out, &row["expected"], |_| a.to_string());
            format!("{} {} {exp}", head("V"), g(t))
        }
        "I" => {
            let rt = &row["round_trip"];
            let via = rt["via"].as_str().expect("via");
            let mut text = format!("{} {} {via}", head("I"), g(tol("I")));
            for n in entry(via).inputs {
                text += &match rt["args"][*n].as_str().and_then(|s| s.strip_prefix('@')) {
                    Some(q) => format!(" @{}", pos(&out, q)),
                    None => format!(" {}", g(parse_f64(&rt["args"][*n]))),
                };
            }
            if rt["relation"] == "reciprocal" {
                assert!(out.len() == 1 && outs(specs, via, variant).len() == 1);
                return text + " R";
            }
            let q = rt["output"].as_str().expect("output");
            let (_, want) = rt["recovers"].as_object().unwrap().iter().next().unwrap();
            let solver = solver || config["functions"][via]["solver"] == true;
            let k = pos(&outs(specs, via, variant), q);
            text + &format!(" {k} {} {}", g(parse_f64(want)), rule(solver, variant, q))
        }
        "U" => {
            // The letters of the variants of `Dim`, in their order.
            let dims = out.iter().map(|q| b"TPVDS"[dim_of(q) as usize] as char);
            let (ip, dims): (String, String) = (ins(e, &row["ip"]["inputs"]), dims.collect());
            format!("{} {} {ip} {dims}", head("U"), g(tol("U")))
        }
        other => panic!("{id}: unknown route {other}"),
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let [_, config, table] = &args[..] else {
        panic!("usage: fixture_table <replay-config.json> <table.txt>")
    };
    let config: Value = serde_json::from_str(&fs::read_to_string(config).unwrap()).unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixtures = root.join("tests/fixtures");
    let mut specs = Specs::new();
    for e in TABLE {
        let text = fs::read_to_string(root.join(format!("spec/psychro/{}.yaml", e.name)));
        let spec = serde_yaml_ng::from_str(&text.expect("spec")).expect("spec yaml");
        specs.insert(e.name.to_string(), spec);
    }
    let (mut lines, mut rows64) = (Vec::new(), 0);
    for kind in FIXTURE_KINDS {
        let dir = fs::read_dir(fixtures.join(kind)).expect("fixture dir");
        let mut files: Vec<_> = dir.map(|f| f.expect("entry").path()).collect();
        files.retain(|p| p.extension().is_some_and(|x| x == "jsonl"));
        files.sort();
        for path in files {
            let name = path.file_stem().unwrap().to_string_lossy().to_string();
            for row in read_rows(&path) {
                lines.push(line(&config, &specs, &name, &row));
                rows64 += 1;
            }
        }
    }
    let totals = fs::read_to_string(fixtures.join("measurements.json")).unwrap();
    let totals: Value = serde_json::from_str(&totals).unwrap();
    let want = totals["totals"]["rows"].as_u64();
    assert_eq!(Some(rows64), want, "fixture rows");
    let mut rows32 = 0;
    for e in TABLE {
        let text = fs::read_to_string(fixtures.join(format!("oracle/{}.jsonl", e.name))).unwrap();
        for (unit, run) in [("si", e.si32), ("ip", e.ip32)] {
            let Some(run) = run else { continue };
            let sample = text.lines().skip(1).find_map(|l| {
                let row: Value = serde_json::from_str(l).expect("row");
                if row["variant"] != unit {
                    return None;
                }
                let a: Vec<f32> = (e.inputs.iter())
                    .map(|n| row["inputs"][n].as_str().unwrap().parse().unwrap())
                    .collect();
                let (out, _) = run(&a).ok()?;
                let a: Vec<String> = a.iter().map(|x| format!("{x:.8e}")).collect();
                let (id, names) = (row["id"].as_str()?, outs(&specs, e.name, unit));
                let mut l = format!("V {id} {} {unit} f32 {} 0", e.name, a.join(" "));
                l += &format!(" {}", names.len());
                for (k, q) in names.iter().enumerate() {
                    l += &format!(" {k} {:.8e} 0 1", out[pos(e.outputs, q)]);
                }
                Some(l)
            });
            lines.push(sample.expect("successful sample for every supported variant"));
            rows32 += 1;
        }
    }
    fs::write(table, lines.join("\n") + "\n").expect("write table");
    println!("fixture table: {rows64} f64 rows, {rows32} f32 rows");
}
