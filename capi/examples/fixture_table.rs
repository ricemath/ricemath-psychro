//! Writes the fixture rows as a plain text table for the C replay (`capi/tests/replay.c`, which
//! describes the line formats). Arguments: the replay config that `examples/validation_report.rs`
//! writes, and the table to write (the gate uses `target/gate/`).
//!
//! f64: every row of every fixture file, with the tolerances and exceptions of the replay config.
//! f32: the rows of the f32 check of the wasm build (`wasm/examples/f32_contract.rs`), expected
//! bit for bit. Numbers have 17 (f64) or 9 (f32) digits: `strtod` reads back the same bits.

#[path = "../../tests/common/all_used.rs"]
mod all_used;
#[path = "../../tests/common/mod.rs"]
mod common;
#[path = "../../wasm/src/table.rs"]
mod table;

use common::{FIXTURE_KINDS, args_of, dim_of, outputs_of, parse_f64, read_rows, scale_of};
use core::fmt::Write as _;
use serde_json::Value;
use std::io::Write as _;
use std::{collections::BTreeMap, fs, path::Path};
use table::{Entry, TABLE};

/// The error of this tool: a text, or the error of a library.
type Failure = Box<dyn core::error::Error>;

// This target runs only the f32 entry points: read the other fields of the shared table.
const _: fn(&Entry) = |e| {
    let _ = (e.si, e.ip);
};

type Specs = BTreeMap<String, Value>;

/// The value of `key`, or null when `v` has none.
fn at<'a>(v: &'a Value, key: &str) -> &'a Value {
    v.get(key).unwrap_or(&Value::Null)
}

fn entry(name: &str) -> Result<&'static Entry, Failure> {
    let found = TABLE.iter().find(|e| e.name == name);
    Ok(found.ok_or("table entry")?)
}

fn pos(list: &[&str], name: &str) -> Result<usize, Failure> {
    Ok(list.iter().position(|n| *n == name).ok_or("known name")?)
}

/// The outputs of the C function: those of the spec, in its order.
fn outs<'a>(specs: &'a Specs, name: &str, variant: &str) -> Result<Vec<&'a str>, Failure> {
    let spec = specs.get(name).ok_or("spec")?;
    let list = at(at(at(spec, "variants"), variant), "outputs").as_array();
    let list = list.ok_or("spec outputs")?.iter();
    let names: Option<Vec<&str>> = list.map(|o| at(o, "name").as_str()).collect();
    Ok(names.ok_or("name")?)
}

fn g(x: f64) -> String {
    format!("{x:.16e}")
}

/// The inputs of a row in the order of the C signature.
fn ins(e: &Entry, v: &Value) -> Result<String, Failure> {
    let a = args_of(v);
    assert_eq!(a.len(), e.inputs.len(), "{}: inputs", e.name);
    let text: Option<Vec<String>> = e.inputs.iter().map(|n| a.get(*n).map(|x| g(*x))).collect();
    Ok(text.ok_or("input name")?.join(" "))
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
fn expect(outs: &[&str], v: &Value, rule: impl Fn(&str) -> String) -> Result<String, Failure> {
    let want = outputs_of(v);
    let mut text = want.len().to_string();
    for (q, w) in &want {
        write!(text, " {} {} {}", pos(outs, q)?, g(*w), rule(q))?;
    }
    Ok(text)
}

/// One fixture row with what the line formats need.
struct Row<'a> {
    config: &'a Value,
    specs: &'a Specs,
    entry: &'static Entry,
    json: &'a Value,
    id: &'a str,
    variant: &'a str,
    out: Vec<&'a str>,
    solver: bool,
}

impl Row<'_> {
    fn tol(&self, route: &str) -> Result<f64, Failure> {
        let f = at(at(self.config, "functions"), self.entry.name);
        Ok(at(at(f, "tol"), route).as_f64().ok_or("route tolerance")?)
    }

    fn head(&self, kind: &str) -> Result<String, Failure> {
        let (e, id, variant) = (self.entry, self.id, self.variant);
        let inputs = ins(e, at(self.json, "inputs"))?;
        Ok(format!("{kind} {id} {} {variant} f64 {inputs}", e.name))
    }

    fn rules(&self, q: &str) -> String {
        rule(self.solver, self.variant, q)
    }

    fn error(&self, err: &Value) -> Result<String, Failure> {
        let kinds = "out_of_range inconsistent_inputs no_convergence non_finite";
        let kinds: Vec<&str> = kinds.split(' ').collect();
        let kind = 1 + pos(&kinds, at(err, "kind").as_str().ok_or("kind")?)?;
        let k = self.entry.inputs.iter().position(|n| at(err, "input") == n);
        let code = kind + k.map_or(0, |k| 256 * (k + 1));
        Ok(format!("{} {code}", self.head("E")?))
    }

    fn values(&self, route: &str) -> Result<String, Failure> {
        let short = self.id.trim_start_matches("thermo.psychro.");
        let t = at(at(self.config, "exceptions"), short).as_f64();
        let exp = expect(&self.out, at(self.json, "expected"), |q| self.rules(q))?;
        let t = match t {
            Some(t) => t,
            None => self.tol(route)?,
        };
        Ok(format!("{} {} {exp}", self.head("V")?, g(t)))
    }

    fn table_values(&self) -> Result<String, Failure> {
        let tolerance = at(self.json, "tolerance");
        let (a, t) = match at(tolerance, "rel").as_f64() {
            Some(rel) => ("1 0", rel),
            None => ("0 1", at(tolerance, "abs").as_f64().ok_or("abs")?),
        };
        let expected = at(self.json, "expected");
        // d <= rel |want| equals the rule only for a nonzero table value.
        assert!(a == "0 1" || outputs_of(expected).values().all(|w| *w != 0.0));
        let exp = expect(&self.out, expected, |_| a.to_string())?;
        Ok(format!("{} {} {exp}", self.head("V")?, g(t)))
    }

    fn round_trip(&self) -> Result<String, Failure> {
        let rt = at(self.json, "round_trip");
        let via = at(rt, "via").as_str().ok_or("via")?;
        let mut text = format!("{} {} {via}", self.head("I")?, g(self.tol("I")?));
        for n in entry(via)?.inputs {
            let arg = at(at(rt, "args"), n);
            match arg.as_str().and_then(|s| s.strip_prefix('@')) {
                Some(q) => write!(text, " @{}", pos(&self.out, q)?)?,
                None => write!(text, " {}", g(parse_f64(arg)))?,
            }
        }
        let via_outs = outs(self.specs, via, self.variant)?;
        if at(rt, "relation") == "reciprocal" {
            assert!(self.out.len() == 1 && via_outs.len() == 1);
            return Ok(text + " R");
        }
        let q = at(rt, "output").as_str().ok_or("output")?;
        let recovers = at(rt, "recovers").as_object().ok_or("recovers")?;
        let (_, want) = recovers.iter().next().ok_or("recovers")?;
        let functions = at(self.config, "functions");
        let solver = self.solver || *at(at(functions, via), "solver") == true;
        let k = pos(&via_outs, q)?;
        write!(
            text,
            " {k} {} {}",
            g(parse_f64(want)),
            rule(solver, self.variant, q)
        )?;
        Ok(text)
    }

    fn units(&self) -> Result<String, Failure> {
        // The letters of the variants of `Dim`, in their order.
        let dim = |q: &&str| b"TPVDS".get(dim_of(q) as usize).map(|b| *b as char);
        let dims: Option<String> = self.out.iter().map(dim).collect();
        let ip = ins(self.entry, at(at(self.json, "ip"), "inputs"))?;
        let dims = dims.ok_or("dimension")?;
        Ok(format!(
            "{} {} {ip} {dims}",
            self.head("U")?,
            g(self.tol("U")?)
        ))
    }
}

fn line(config: &Value, specs: &Specs, name: &str, row: &Value) -> Result<String, Failure> {
    let (entry, f) = (entry(name)?, at(at(config, "functions"), name));
    let solver = at(f, "solver").as_bool().ok_or("solver")?;
    let s = |key: &'static str| at(row, key).as_str().ok_or(key);
    let (id, route, variant) = (s("id")?, s("route")?, s("variant")?);
    let out = outs(specs, name, variant)?;
    let row = Row {
        config,
        specs,
        entry,
        json: row,
        id,
        variant,
        out,
        solver,
    };
    if let Some(err) = row.json.get("error") {
        return row.error(err);
    }
    match route {
        "O" | "L" | "X" | "M" => row.values(route),
        "T" => row.table_values(),
        "I" => row.round_trip(),
        "U" => row.units(),
        other => Err(format!("{id}: unknown route {other}").into()),
    }
}

fn read_specs(root: &Path) -> Result<Specs, Failure> {
    let mut specs = Specs::new();
    for e in TABLE {
        let text = fs::read_to_string(root.join(format!("spec/psychro/{}.yaml", e.name)))?;
        specs.insert(e.name.to_string(), serde_yaml_ng::from_str(&text)?);
    }
    Ok(specs)
}

/// The table lines of every f64 fixture row.
fn f64_lines(config: &Value, specs: &Specs, fixtures: &Path) -> Result<Vec<String>, Failure> {
    let mut lines = Vec::new();
    for kind in FIXTURE_KINDS {
        let dir = fs::read_dir(fixtures.join(kind))?;
        let mut files = dir
            .map(|f| f.map(|f| f.path()))
            .collect::<std::io::Result<Vec<_>>>()?;
        files.retain(|p| p.extension().is_some_and(|x| x == "jsonl"));
        files.sort();
        for path in files {
            let name = path.file_stem().ok_or("file stem")?;
            let name = name.to_string_lossy().to_string();
            for row in read_rows(&path) {
                lines.push(line(config, specs, &name, &row)?);
            }
        }
    }
    Ok(lines)
}

/// The f32 line of one oracle row; `None` when the row is of the other unit system or fails.
fn f32_line(
    specs: &Specs,
    e: &Entry,
    unit: &str,
    run: table::Run32,
    text: &str,
) -> Result<Option<String>, Failure> {
    let row: Value = serde_json::from_str(text)?;
    if at(&row, "variant") != unit {
        return Ok(None);
    }
    let input = |n: &&str| {
        let value = at(at(&row, "inputs"), n).as_str().ok_or("input text")?;
        Ok::<f32, Failure>(value.parse()?)
    };
    let a = (e.inputs.iter())
        .map(input)
        .collect::<Result<Vec<f32>, _>>()?;
    let Ok((out, _)) = run(&a) else {
        return Ok(None);
    };
    let a: Vec<String> = a.iter().map(|x| format!("{x:.8e}")).collect();
    let Some(id) = at(&row, "id").as_str() else {
        return Ok(None);
    };
    let names = outs(specs, e.name, unit)?;
    let mut l = format!("V {id} {} {unit} f32 {} 0", e.name, a.join(" "));
    write!(l, " {}", names.len())?;
    for (k, q) in names.iter().enumerate() {
        let value = out.get(pos(e.outputs, q)?).ok_or("output")?;
        write!(l, " {k} {value:.8e} 0 1")?;
    }
    Ok(Some(l))
}

/// One successful f32 sample for every supported variant of every function.
fn f32_lines(specs: &Specs, fixtures: &Path) -> Result<Vec<String>, Failure> {
    let mut lines = Vec::new();
    for e in TABLE {
        let text = fs::read_to_string(fixtures.join(format!("oracle/{}.jsonl", e.name)))?;
        for (unit, run) in [("si", e.si32), ("ip", e.ip32)] {
            let Some(run) = run else { continue };
            let mut rows = text.lines().skip(1);
            let sample = rows.find_map(|l| f32_line(specs, e, unit, run, l).transpose());
            lines.push(sample.ok_or("successful sample for every supported variant")??);
        }
    }
    Ok(lines)
}

fn main() -> Result<(), Failure> {
    let args: Vec<String> = std::env::args().collect();
    let [_, config, table] = &args[..] else {
        return Err("usage: fixture_table <replay-config.json> <table.txt>".into());
    };
    let config: Value = serde_json::from_str(&fs::read_to_string(config)?)?;
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let fixtures = root.join("tests/fixtures");
    let specs = read_specs(&root)?;
    let mut lines = f64_lines(&config, &specs, &fixtures)?;
    let rows64 = lines.len();
    let totals = fs::read_to_string(fixtures.join("measurements.json"))?;
    let totals: Value = serde_json::from_str(&totals)?;
    let want = at(at(&totals, "totals"), "rows").as_u64();
    assert_eq!(u64::try_from(rows64).ok(), want, "fixture rows");
    lines.extend(f32_lines(&specs, &fixtures)?);
    let rows32 = lines.len() - rows64;
    fs::write(table, lines.join("\n") + "\n")?;
    writeln!(
        std::io::stdout(),
        "fixture table: {rows64} f64 rows, {rows32} f32 rows"
    )?;
    Ok(())
}
