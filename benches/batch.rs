//! Bitwise-checked SI batch measurements; no external benchmark framework.
use core::error::Error as StdError;
use core::hint::black_box;
use ricemath_psychro::batch::{self, Units};
use ricemath_psychro::{Error, si};
use std::io::{self, Write};
use std::process::Command;
use std::time::Instant;

type Fallible<T> = Result<T, Box<dyn StdError>>;
type Value = Result<f64, Error>;
const KERNEL_ENV: &str = "RICEMATH_PSYCHRO_BATCH_KERNEL";
const HEADER: &str = "| function | lanes | scalar loop ns/lane | batch scalar kernel ns/lane | batch SIMD kernel ns/lane | SIMD speed-up |";
const RERUN: &str = "cargo bench --offline --locked --features simd --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"";

#[derive(Clone, Copy)]
enum Function {
    Enthalpy,
    Volume,
    Humidity,
}
const FUNCTIONS: [Function; 3] = [Function::Enthalpy, Function::Volume, Function::Humidity];
impl Function {
    fn name(self) -> &'static str {
        match self {
            Self::Enthalpy => "moist_air_enthalpy",
            Self::Volume => "moist_air_volume",
            Self::Humidity => "hum_ratio_from_vap_pres",
        }
    }
    fn scalar(self, input: &Inputs, out: &mut [Value]) {
        for ((((&t, &w), &p), &v), out) in input
            .t
            .iter()
            .zip(&input.w)
            .zip(&input.p)
            .zip(&input.v)
            .zip(out)
        {
            *out = match self {
                Self::Enthalpy => si::moist_air_enthalpy(t, w),
                Self::Volume => si::moist_air_volume(t, w, p),
                Self::Humidity => si::hum_ratio_from_vap_pres(v, p),
            };
        }
    }
    fn batch(self, input: &Inputs, out: &mut [Value]) -> Result<(), batch::BatchError> {
        match self {
            Self::Enthalpy => batch::moist_air_enthalpy(Units::Si, &input.t, &input.w, out),
            Self::Volume => batch::moist_air_volume(Units::Si, &input.t, &input.w, &input.p, out),
            Self::Humidity => batch::hum_ratio_from_vap_pres(Units::Si, &input.v, &input.p, out),
        }
    }
}
struct Inputs {
    t: Vec<f64>,
    w: Vec<f64>,
    p: Vec<f64>,
    v: Vec<f64>,
}
impl Inputs {
    fn new(n: u32) -> Self {
        let lanes = || (0..n).map(f64::from);
        let n = f64::from(n);
        Self {
            t: lanes().map(|k| -20.0 + 60.0 * k / n).collect(),
            w: lanes().map(|k| 0.001 + 0.02 * k / n).collect(),
            p: lanes().map(|_| 101_325.0).collect(),
            v: lanes().map(|k| 100.0 + 3000.0 * k / n).collect(),
        }
    }
}
fn measure(function: Function, n: u32, quick: bool, batch: bool) -> Fallible<f64> {
    let input = Inputs::new(n);
    let mut reference = vec![Ok(0.0); input.t.len()];
    function.scalar(&input, &mut reference);
    let mut out = reference.clone();
    let run = |out: &mut [Value]| -> Fallible<()> {
        if batch {
            function.batch(black_box(&input), black_box(out))?;
        } else {
            function.scalar(black_box(&input), black_box(out));
        }
        Ok(())
    };
    run(&mut out)?;
    for (lane, (got, expected)) in out.iter().zip(&reference).enumerate() {
        match (got, expected) {
            (Ok(a), Ok(b)) if a.to_bits() == b.to_bits() => (),
            _ => {
                return Err(format!(
                    "{}: mismatch at lane {lane}: {got:?} != {expected:?}",
                    function.name()
                )
                .into());
            }
        }
    }
    let repeats = (if quick { 10_000 } else { 1_000_000 } / n).max(1);
    let mut samples = Vec::new();
    for _ in 0..if quick { 3 } else { 7 } {
        let start = Instant::now();
        for _ in 0..repeats {
            run(&mut out)?;
            black_box(&out);
        }
        samples.push(start.elapsed().as_secs_f64() * 1e9 / f64::from(n) / f64::from(repeats));
    }
    samples.sort_by(f64::total_cmp);
    samples
        .get(samples.len() / 2)
        .copied()
        .ok_or_else(|| "no samples".into())
}
fn counts(quick: bool) -> [u32; 2] {
    if quick { [100, 1000] } else { [1000, 100_000] }
}
fn child(quick: bool) -> Fallible<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "{}", batch::batch_kernel())?;
    for function in FUNCTIONS {
        for n in counts(quick) {
            writeln!(stdout, "{}", measure(function, n, quick, true)?)?;
        }
    }
    Ok(())
}
fn batch_measurements(quick: bool, scalar: bool) -> Fallible<(String, Vec<f64>)> {
    let mut command = Command::new(std::env::current_exe()?);
    command.arg("--child");
    if quick {
        command.arg("--quick");
    }
    if scalar {
        command.env(KERNEL_ENV, "scalar");
    } else {
        command.env_remove(KERNEL_ENV);
    }
    let output = command.output()?;
    if !output.status.success() {
        return Err(format!(
            "batch child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        )
        .into());
    }
    let output = String::from_utf8(output.stdout)?;
    let mut lines = output.lines();
    let kernel = lines.next().ok_or("missing kernel")?.to_owned();
    let numbers = lines.map(str::parse).collect::<Result<Vec<f64>, _>>()?;
    if numbers.len() != 6 || numbers.iter().any(|n| !n.is_finite() || *n <= 0.0) {
        return Err("invalid child measurements".into());
    }
    Ok((kernel, numbers))
}
fn features() -> String {
    let mut features = Vec::new();
    #[cfg(target_arch = "x86_64")]
    {
        if std::is_x86_feature_detected!("avx2") {
            features.push("avx2");
        }
        if std::is_x86_feature_detected!("fma") {
            features.push("fma");
        }
    }
    #[cfg(target_arch = "aarch64")]
    if std::arch::is_aarch64_feature_detected!("neon") {
        features.push("neon");
    }
    if features.is_empty() {
        features.push("none");
    }
    features.join(", ")
}
fn report(quick: bool, note: &str) -> Fallible<String> {
    use core::fmt::Write as _;
    let (scalar_kernel, scalar) = batch_measurements(quick, true)?;
    let (simd_kernel, simd) = batch_measurements(quick, false)?;
    let mut text = format!(
        "# Benchmarks of the batch API\n\nRerun from the repository root:\n\n```sh\n{RERUN}\n```\n\n"
    );
    text.push_str("To measure the scalar-only default build, use:\n\n```sh\ncargo bench --offline --locked --bench batch -- --write docs/benchmarks.md --note \"$(rustc -V)\"\n```\n\n");
    text.push_str("SIMD timings require `--features simd`; without it, both batch columns use scalar kernels.\n\n");
    text.push_str("Measures the SI functions `moist_air_enthalpy`, `moist_air_volume` and `hum_ratio_from_vap_pres` using a scalar loop (one `si::` call per lane), batch with the scalar kernel, and batch with the SIMD kernel. The other functions outside the six-function batch API are not batched because they call the soft-float `libm` or a solver.\n\n");
    text.push_str("Lane k of n uses t_dry_bulb = -20 + 60 * k / n degC, hum_ratio = 0.001 + 0.02 * k / n, pressure = 101325 Pa, and vap_pres = 100 + 3000 * k / n Pa, with separate multiplies and adds. Inputs and output storage are allocated before timing. Each way checks every lane against the scalar loop bit for bit before timing. Batch kernels run in separate child processes because selection happens once per process.\n\n");
    writeln!(
        text,
        "Reports median nanoseconds per lane over {} runs; each run repeats the call to process at least {} lanes. Speed-up is batch scalar kernel time divided by batch SIMD kernel time.\n",
        if quick { 3 } else { 7 },
        if quick { "10,000" } else { "1,000,000" }
    )?;
    writeln!(
        text,
        "Machine: {}, {} logical CPUs, features: {}, kernel: {simd_kernel}, {}\n",
        std::env::consts::ARCH,
        std::thread::available_parallelism()?,
        features(),
        note.replace(['\n', '\r'], " ")
    )?;
    writeln!(
        text,
        "Batch scalar kernel: {scalar_kernel}; batch SIMD kernel: {simd_kernel}. On targets without SIMD, the latter uses scalar fallback.\n\n{HEADER}\n|---|---:|---:|---:|---:|---:|"
    )?;
    let mut slower = Vec::new();
    let cases = FUNCTIONS
        .into_iter()
        .flat_map(|f| counts(quick).map(|n| (f, n)));
    for (((function, n), scalar), simd) in cases.zip(scalar).zip(simd) {
        let baseline = measure(function, n, quick, false)?;
        writeln!(
            text,
            "| {} | {n} | {baseline:.3} | {scalar:.3} | {simd:.3} | {:.3} |",
            function.name(),
            scalar / simd
        )?;
        if simd > scalar {
            slower.push(format!("`{}` at {n} lanes", function.name()));
        }
    }
    if !slower.is_empty() {
        writeln!(
            text,
            "\nThe SIMD kernel is slower than the scalar kernel for {}.",
            slower.join(", ")
        )?;
    }
    text.push_str("\nNumbers vary per machine; the gate does not compare them. Every batch result equals the scalar function bit for bit on every target.\n");
    Ok(text)
}
fn main() -> Fallible<()> {
    let (mut quick, mut is_child, mut path, mut note) = (false, false, None, String::new());
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--quick" => quick = true,
            "--child" => is_child = true,
            "--bench" => (),
            "--write" => path = Some(args.next().ok_or("--write needs a path")?),
            "--note" => note = args.next().ok_or("--note needs text")?,
            _ => return Err(format!("unknown argument: {arg}").into()),
        }
    }
    if is_child {
        return child(quick);
    }
    let text = report(quick, &note)?;
    if let Some(path) = path {
        std::fs::write(path, &text)?;
    }
    writeln!(io::stdout().lock(), "{text}")?;
    Ok(())
}
