//! Batch calls over Python buffers.
use crate::call::{Mapping, check_keys, find, table};
use crate::errors;
use pyo3::{
    buffer::Element,
    buffer::{PyBuffer, PyUntypedBuffer},
    exceptions::PyBufferError,
    exceptions::PyRuntimeError,
    prelude::*,
};
use ricemath_psychro::Error;
use ricemath_psychro::batch::{self, BatchError, Units};

type Lane<T> = Result<([T; table::MAX_OUT], usize), Error>;
type Columns<T> = (Vec<Vec<T>>, Vec<i32>);
type Ctx<'a> = (&'a str, &'a str);

/// Empty Python arrays may have a null data pointer, so need no typed view.
struct Buffer<T: Element>(Option<PyBuffer<T>>);
impl<T: Element> Buffer<T> {
    fn item_count(&self) -> usize {
        self.0.as_ref().map_or(0, |b| b.item_count())
    }
    fn to_vec(&self, py: Python<'_>) -> PyResult<Vec<T>> {
        self.0
            .as_ref()
            .map_or_else(|| Ok(Vec::new()), |b| b.to_vec(py))
    }
    fn copy_from_slice(&self, py: Python<'_>, values: &[T]) -> PyResult<()> {
        self.0
            .as_ref()
            .map_or(Ok(()), |b| b.copy_from_slice(py, values))
    }
}

/// Get a checked C-contiguous buffer of the wanted element type.
fn buffer<T: Element>(item: &Bound<'_, PyAny>, writable: bool, what: &str) -> PyResult<Buffer<T>> {
    let buf = PyUntypedBuffer::get(item)?;
    if !buf.is_c_contiguous() {
        return Err(PyBufferError::new_err(format!(
            "`{what}` is not C-contiguous"
        )));
    }
    if writable && buf.readonly() {
        return Err(PyBufferError::new_err(format!("`{what}` is read-only")));
    }
    if buf.item_size() != size_of::<T>() || !T::is_compatible_format(buf.format()) {
        return Err(PyBufferError::new_err(format!(
            "`{what}` has the wrong format"
        )));
    }
    if buf.item_count() == 0 {
        Ok(Buffer(None))
    } else {
        PyBuffer::get(item).map(|b| Buffer(Some(b)))
    }
}

/// Buffers of one call, checked for names, format, access and equal lengths.
struct Args<T: Element> {
    inputs: Vec<Buffer<T>>,
    outputs: Vec<Buffer<T>>,
    status: Buffer<i32>,
    count: usize,
}

fn prepare<T: Element>(
    ctx: Ctx<'_>,
    entry: &table::Entry,
    maps: (&Mapping<'_>, &Mapping<'_>, &Bound<'_, PyAny>),
) -> PyResult<Args<T>> {
    let (inputs, out, status) = maps;
    let py = inputs.py();
    check_keys(inputs, entry.inputs, "inputs")?;
    check_keys(out, entry.outputs, "outputs")?;
    let get = |map: &Mapping<'_>, keys: &[&str], writable| {
        keys.iter()
            .map(|key| buffer::<T>(&map.get_item(key)?, writable, key))
            .collect::<PyResult<Vec<_>>>()
    };
    let args = Args {
        inputs: get(inputs, entry.inputs, false)?,
        outputs: get(out, entry.outputs, true)?,
        status: buffer(status, true, "out_status")?,
        count: 0,
    };
    let names = entry
        .inputs
        .iter()
        .chain(entry.outputs)
        .chain(&["out_status"]);
    let sizes = args
        .inputs
        .iter()
        .map(Buffer::item_count)
        .chain(args.outputs.iter().map(Buffer::item_count))
        .chain([args.status.item_count()]);
    let mut expected = None;
    for (name, found) in names.zip(sizes) {
        let wanted = *expected.get_or_insert(found);
        if found != wanted {
            return Err(errors::mismatch(py, ctx, (name, wanted, found)));
        }
    }
    Ok(Args {
        count: expected.unwrap_or(0),
        ..args
    })
}

/// Turn lanes into one column per output and a status column; error lanes hold NaN.
fn columns<T: Copy>(
    entry: &table::Entry,
    nan: T,
    lanes: impl Iterator<Item = Lane<T>>,
) -> Columns<T> {
    let mut cols: Vec<Vec<T>> = entry.outputs.iter().map(|_| Vec::new()).collect();
    let mut codes = Vec::new();
    for lane in lanes {
        let (values, code) = match lane {
            Ok((values, _)) => (values, 0),
            Err(e) => ([nan; table::MAX_OUT], errors::status(entry.inputs, &e)),
        };
        for (col, value) in cols.iter_mut().zip(values) {
            col.push(if code == 0 { value } else { nan });
        }
        codes.push(i32::try_from(code).unwrap_or(4));
    }
    (cols, codes)
}

/// Run one of the six SIMD functions; `None` for any other name.
fn simd(name: &str, units: Units, ins: &[Vec<f64>]) -> Option<Result<Columns<f64>, BatchError>> {
    let mut o = vec![0.0; ins.first()?.len()];
    let mut codes = vec![0; o.len()];
    let r = match (name, ins) {
        ("moist_air_enthalpy", [a, b]) => {
            batch::moist_air_enthalpy_values(units, a, b, &mut o, &mut codes)
        }
        ("t_dry_bulb_from_enthalpy_and_hum_ratio", [a, b]) => {
            batch::t_dry_bulb_from_enthalpy_and_hum_ratio_values(units, a, b, &mut o, &mut codes)
        }
        ("moist_air_volume", [a, b, c]) => {
            batch::moist_air_volume_values(units, a, b, c, &mut o, &mut codes)
        }
        ("moist_air_density", [a, b, c]) => {
            batch::moist_air_density_values(units, a, b, c, &mut o, &mut codes)
        }
        ("dry_air_density", [a, b]) => {
            batch::dry_air_density_values(units, a, b, &mut o, &mut codes)
        }
        ("hum_ratio_from_vap_pres", [a, b]) => {
            batch::hum_ratio_from_vap_pres_values(units, a, b, &mut o, &mut codes)
        }
        _ => return None,
    };
    Some(r.map(|()| (vec![o], codes)))
}

fn lanes<T: Copy>(ins: &[Vec<T>], count: usize) -> impl Iterator<Item = Vec<T>> {
    (0..count).map(move |i| ins.iter().filter_map(|col| col.get(i).copied()).collect())
}

fn compute64(
    entry: &table::Entry,
    name: &str,
    metric: bool,
    ins: &[Vec<f64>],
    count: usize,
) -> Result<Columns<f64>, BatchError> {
    let units = if metric { Units::Si } else { Units::Ip };
    if let Some(done) = simd(name, units, ins) {
        return done;
    }
    let run = if metric { entry.si } else { entry.ip };
    let done =
        lanes(ins, count).map(|lane| run.map_or(Ok(([0.0; table::MAX_OUT], 0)), |f| f(&lane)));
    Ok(columns(entry, f64::NAN, done))
}

/// Round a binary64 value to binary32 with ties to even, including subnormals.
fn round32(value: f64) -> [f32; table::MAX_OUT] {
    let bits = value.to_bits();
    let sign = u32::try_from(bits >> 32).unwrap_or(0) & 0x8000_0000;
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0x7ff {
        0x7f80_0000 | if fraction == 0 { 0 } else { 0x0040_0000 }
    } else if exponent > 1150 {
        0x7f80_0000
    } else if exponent < 873 {
        0
    } else {
        let shift = if exponent < 897 { 926 - exponent } else { 29 };
        let significand = fraction | (1 << 52);
        let truncated = significand >> shift;
        let remainder = significand & ((1 << shift) - 1);
        let halfway = 1 << (shift - 1);
        let rounded = truncated
            + u64::from(remainder > halfway || (remainder == halfway && truncated & 1 != 0));
        let encoded = if exponent < 897 {
            rounded
        } else {
            ((exponent - 897) << 23) + rounded
        };
        u32::try_from(encoded).unwrap_or(0x7f80_0000)
    };
    [f32::from_bits(sign | magnitude); table::MAX_OUT]
}

fn compute32(
    entry: &table::Entry,
    name: &str,
    metric: bool,
    ins: &[Vec<f32>],
    count: usize,
) -> Result<Columns<f32>, BatchError> {
    let units = if metric { Units::Si } else { Units::Ip };
    let wide: Vec<Vec<f64>> = ins
        .iter()
        .map(|c| c.iter().map(|&v| f64::from(v)).collect())
        .collect();
    if let Some(done) = simd(name, units, &wide) {
        let (cols, codes) = done?;
        let cols = cols
            .into_iter()
            .map(|col| col.into_iter().map(|v| round32(v)[0]).collect())
            .collect();
        return Ok((cols, codes));
    }
    let run = if metric { entry.si32 } else { entry.ip32 };
    let done =
        lanes(ins, count).map(|lane| run.map_or(Ok(([0.0; table::MAX_OUT], 0)), |f| f(&lane)));
    Ok(columns(entry, f32::NAN, done))
}

fn write<T: Element + Copy>(py: Python<'_>, args: &Args<T>, result: &Columns<T>) -> PyResult<()> {
    for (buf, col) in args.outputs.iter().zip(&result.0) {
        buf.copy_from_slice(py, col)?;
    }
    args.status.copy_from_slice(py, &result.1)
}

macro_rules! batches {
    ($fun:ident, $t:ty, $compute:ident, $doc:literal) => {
        #[doc = $doc]
        #[pyfunction]
        fn $fun(
            name: &str,
            variant: &str,
            inputs: &Mapping<'_>,
            out: &Mapping<'_>,
            out_status: &Bound<'_, PyAny>,
        ) -> PyResult<()> {
            let py = inputs.py();
            let entry = find(py, name, variant)?;
            let args = prepare::<$t>((name, variant), entry, (inputs, out, out_status))?;
            let ins = args
                .inputs
                .iter()
                .map(|b| b.to_vec(py))
                .collect::<PyResult<Vec<_>>>()?;
            let count = args.count;
            let result = py
                .detach(|| $compute(entry, name, variant == "si", &ins, count))
                .map_err(|e| PyRuntimeError::new_err(e.to_string()))?;
            write(py, &args, &result)
        }
    };
}
batches!(
    call_batch,
    f64,
    compute64,
    "Evaluate a function over equal-length binary64 buffers."
);
batches!(
    call32_batch,
    f32,
    compute32,
    "Evaluate a function over equal-length binary32 buffers."
);

/// Name of the active lane kernel.
#[pyfunction]
fn batch_kernel() -> &'static str {
    batch::batch_kernel()
}

pub(crate) fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(call_batch, m)?)?;
    m.add_function(wrap_pyfunction!(call32_batch, m)?)?;
    m.add_function(wrap_pyfunction!(batch_kernel, m)?)
}

#[cfg(test)]
mod tests {
    use super::round32;

    #[test]
    fn binary32_rounding_boundaries() {
        for sign in [0, 0x8000_0000] {
            for exponent in 0..255_u32 {
                for fraction in [0, 1, 2, 0x003f_ffff, 0x007f_fffe, 0x007f_ffff] {
                    let bits = sign | (exponent << 23) | fraction;
                    let value = f32::from_bits(bits);
                    assert_eq!(round32(f64::from(value))[0].to_bits(), bits);
                    if sign == 0 {
                        let next = f32::from_bits(bits + 1);
                        let halfway = f64::midpoint(f64::from(value), f64::from(next));
                        let expected = if next.is_infinite() {
                            bits + 1
                        } else {
                            bits + (bits & 1)
                        };
                        assert_eq!(round32(halfway)[0].to_bits(), expected);
                    }
                }
            }
        }
        for value in [f64::MAX, f64::INFINITY, -f64::MAX, f64::NEG_INFINITY] {
            assert!(round32(value)[0].is_infinite());
            assert_eq!(
                round32(value)[0].is_sign_negative(),
                value.is_sign_negative()
            );
        }
        assert!(round32(f64::NAN)[0].is_nan());
    }
}
