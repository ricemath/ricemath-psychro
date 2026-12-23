//! Uncertain calls of the wasm module: `psy_call_u` over the same table order as `psy_call`.
//!
//! Inputs are the values at `psy_args_ptr()` and the standard deviations at `psy_std_ptr()`.
//! The inputs count as independent (no correlation matrix); the gradient is returned for callers
//! that need to apply their own correlations.
use ricemath_psychro::{Field, UncertainError};

/// Number of output slots.
pub(crate) const SLOTS: usize = 8;
/// Largest number of inputs.
pub(crate) const IN: usize = 8;

/// The outputs of one uncertain call.
pub(crate) struct UOut {
    pub value: [f64; SLOTS],
    pub std_dev: [f64; SLOTS],
    /// 0 none, 1 `near_limit`, 2 unavailable.
    pub note: [i32; SLOTS],
    /// The input named by a warning, or the reason of an unavailable output.
    pub text: [&'static str; SLOTS],
    pub gradient: [[f64; IN]; SLOTS],
    pub count: usize,
}

impl UOut {
    pub(crate) const fn new() -> Self {
        Self {
            value: [f64::NAN; SLOTS],
            std_dev: [f64::NAN; SLOTS],
            note: [0; SLOTS],
            text: [""; SLOTS],
            gradient: [[0.0; IN]; SLOTS],
            count: 0,
        }
    }

    pub(crate) fn put(&mut self, k: usize, field: Field<f64>, gradient: &[f64]) {
        let (Some(value), Some(std_dev), Some(note), Some(text), Some(derivatives)) = (
            self.value.get_mut(k),
            self.std_dev.get_mut(k),
            self.note.get_mut(k),
            self.text.get_mut(k),
            self.gradient.get_mut(k),
        ) else {
            return;
        };
        match field {
            Ok(u) => {
                *value = u.value;
                *std_dev = u.std_dev;
                if let Some(w) = u.warning {
                    *note = 1;
                    *text = w.input;
                }
                for (d, g) in derivatives.iter_mut().zip(gradient) {
                    *d = *g;
                }
            }
            Err(e) => {
                *note = 2;
                *text = e.reason;
            }
        }
        self.count = self.count.max(k + 1);
    }
}

pub(crate) type URun = Result<UOut, UncertainError>;

/// Copy `n` leading values of a slice into a fixed array (missing values are NaN).
pub(crate) fn take<const N: usize>(v: &[f64]) -> [f64; N] {
    core::array::from_fn(|i| v.get(i).copied().unwrap_or(f64::NAN))
}

macro_rules! scalar {
    ($m:ident, $f:ident, $n:literal, $v:expr, $s:expr) => {{
        let value = $crate::uncertain::take::<$n>($v);
        let sd = $crate::uncertain::take::<$n>($s);
        ricemath_psychro::$m::$f(&value, &sd, None).map(|p| {
            let mut out = $crate::uncertain::UOut::new();
            out.put(0, Ok(p.output), &p.gradient);
            out
        })
    }};
}

macro_rules! bundle {
    ($m:ident, $f:ident, $n:literal, [$($k:literal),+], $v:expr, $s:expr) => {{
        let value = $crate::uncertain::take::<$n>($v);
        let sd = $crate::uncertain::take::<$n>($s);
        ricemath_psychro::$m::$f(&value, &sd, None).map(|p| {
            let mut out = $crate::uncertain::UOut::new();
            let fields = [
                p.state.hum_ratio,
                p.state.t_wet_bulb,
                p.state.t_dew_point,
                p.state.rel_hum,
                p.state.vap_pres,
                p.state.moist_air_enthalpy,
                p.state.moist_air_volume,
                p.state.degree_of_saturation,
            ];
            let mut slot = 0;
            $(
                out.put(slot, fields[$k], &p.gradient[$k]);
                slot += 1;
            )+
            let _ = slot;
            out
        })
    }};
}

include!("uncertain_arms.rs");

/// Run the uncertain function `name` in the unit system `sys` (0 SI, 1 IP).
pub(crate) fn run(name: &str, sys: u32, v: &[f64], s: &[f64]) -> Option<URun> {
    uncertain_arms!(name, sys, v, s)
}
