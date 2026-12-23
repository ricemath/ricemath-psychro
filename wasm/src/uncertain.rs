//! Uncertain calls of the wasm module: `psy_call_u` over the same table order as `psy_call`.
//!
//! Inputs are the values at `psy_args_ptr()` and the standard deviations at `psy_std_ptr()`.
//! The inputs count as independent (no correlation matrix); the gradient is returned for callers
//! that need to apply their own correlations.
use ricemath_psychro::{Field, UncertainError, WarningKind};

/// Number of output slots.
pub(crate) const SLOTS: usize = 8;
/// Largest number of inputs.
pub(crate) const IN: usize = 8;

/// The outputs of one uncertain call.
pub(crate) struct UOut {
    pub value: [f64; SLOTS],
    pub std_dev: [f64; SLOTS],
    /// 0 none, 1 near_limit, 2 unavailable.
    pub note: [i32; SLOTS],
    /// The input named by a warning, or the reason of an unavailable output.
    pub text: [&'static str; SLOTS],
    pub gradient: [[f64; IN]; SLOTS],
    pub count: usize,
}

impl UOut {
    pub(crate) fn new() -> Self {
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
        if k >= SLOTS {
            return;
        }
        match field {
            Ok(u) => {
                self.value[k] = u.value;
                self.std_dev[k] = u.std_dev;
                if let Some(w) = u.warning {
                    let WarningKind::NearLimit = w.kind;
                    self.note[k] = 1;
                    self.text[k] = w.input;
                }
                for (d, g) in self.gradient[k].iter_mut().zip(gradient) {
                    *d = *g;
                }
            }
            Err(e) => {
                self.note[k] = 2;
                self.text[k] = e.reason;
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
