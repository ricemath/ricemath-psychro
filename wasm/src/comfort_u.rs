//! The comfort indices and the air processes for numbers with an uncertainty, for the WebAssembly
//! build: 8 functions in a table of their own (`psy_cu_*`), so the other tables keep their indices.
//! The values are at `psy_args_ptr()` and the standard deviations at `psy_std_ptr()`; the last input
//! of a comfort function is `fit_uncertainty` and the last input of `mix_streams_u` is the
//! pressure; both are plain numbers and their standard deviation slot is not read. The outputs are
//! at `psy_u_value_ptr()` and `psy_u_std_ptr()`. The inputs count as independent.

use ricemath_psychro::{Measured, Uncertain, UncertainError, comfort, process};

use crate::uncertain::{IN, UOut, URun};

type Run = fn(&[f64; IN], &[f64; IN]) -> URun;

pub(crate) struct Entry {
    pub name: &'static str,
    pub inputs: &'static [&'static str],
    pub outputs: &'static [&'static str],
    pub run: Run,
}

fn m(v: &[f64; IN], s: &[f64; IN], k: usize) -> Result<Measured<f64>, UncertainError> {
    Ok(Measured::new(
        v.get(k).copied().unwrap_or(f64::NAN),
        s.get(k).copied().unwrap_or(f64::NAN),
    )?)
}

fn single(r: Result<Uncertain<f64>, UncertainError>) -> URun {
    let u = r?;
    let mut out = UOut::new();
    out.put(0, Ok(u), &[]);
    Ok(out)
}

type Comfort = fn(Measured<f64>, Measured<f64>, f64) -> Result<Uncertain<f64>, UncertainError>;

fn comfort_run(f: Comfort, v: &[f64; IN], s: &[f64; IN]) -> URun {
    single(f(m(v, s, 0)?, m(v, s, 1)?, v[2]))
}

macro_rules! cu {
    ($name:ident, $a:literal, $b:literal) => {
        Entry {
            name: stringify!($name),
            inputs: &[$a, $b, "fit_uncertainty"],
            outputs: &["value"],
            run: |v, s| comfort_run(comfort::$name, v, s),
        }
    };
}

pub(crate) static COMFORT_U: &[Entry] = &[
    cu!(heat_index_f_u, "t_f", "rel_hum"),
    cu!(heat_index_c_u, "t_c", "rel_hum"),
    cu!(wind_chill_f_u, "t_f", "v_mph"),
    cu!(wind_chill_c_u, "t_c", "v_kmh"),
    cu!(humidex_u, "t_c", "dew_point_c"),
    cu!(humidex_from_rh_u, "t_c", "rel_hum"),
    Entry {
        name: "mix_streams_u",
        inputs: &["m1", "t1", "w1", "m2", "t2", "w2", "pressure"],
        outputs: &[
            "dry_air_flow",
            "t_dry_bulb",
            "hum_ratio",
            "enthalpy",
            "rel_hum",
            "fog",
        ],
        run: |v, s| {
            let r = process::mix_streams_u(
                m(v, s, 0)?,
                m(v, s, 1)?,
                m(v, s, 2)?,
                m(v, s, 3)?,
                m(v, s, 4)?,
                m(v, s, 5)?,
                v[6],
            )?;
            let mut out = UOut::new();
            for (k, u) in [
                r.dry_air_flow,
                r.t_dry_bulb,
                r.hum_ratio,
                r.enthalpy,
                r.rel_hum,
            ]
            .into_iter()
            .enumerate()
            {
                out.put(k, Ok(u), &[]);
            }
            // The fog flag is 1.0 or 0.0 and has no uncertainty.
            let fog = Uncertain {
                value: f64::from(u8::from(r.fog)),
                std_dev: 0.0,
                warning: None,
            };
            out.put(5, Ok(fog), &[]);
            Ok(out)
        },
    },
    Entry {
        name: "coil_loads_u",
        inputs: &["m", "t_in", "w_in", "t_out", "w_out", "t_condensate"],
        outputs: &[
            "condensate_flow",
            "total",
            "sensible",
            "latent",
            "sensible_heat_ratio",
        ],
        run: |v, s| {
            let c = process::coil_loads_u(
                m(v, s, 0)?,
                m(v, s, 1)?,
                m(v, s, 2)?,
                m(v, s, 3)?,
                m(v, s, 4)?,
                m(v, s, 5)?,
            )?;
            let mut out = UOut::new();
            for (k, u) in [
                c.condensate_flow,
                c.total,
                c.sensible,
                c.latent,
                c.sensible_heat_ratio,
            ]
            .into_iter()
            .enumerate()
            {
                out.put(k, Ok(u), &[]);
            }
            Ok(out)
        },
    },
];
