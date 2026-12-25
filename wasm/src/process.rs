//! Air-conditioning processes for the WebAssembly build: the 20 functions of the C header
//! (`rm_psychro_<name>_si` and `_ip`). A table of its own, so the 45 `PsychroLib` functions and
//! the comfort functions keep their indices. The inputs go through `psy_args_ptr()` in the order
//! of the C signature; the outputs are `out[0..output_count]`. The `fog` output is 1.0 or 0.0.

use ricemath_psychro::{Error, process};

use crate::table::MAX_OUT;

type Run = fn(&[f64; 8]) -> Result<([f64; MAX_OUT], usize), Error>;

pub(crate) struct Entry {
    pub name: &'static str,
    pub inputs: &'static [&'static str],
    pub outputs: &'static [&'static str],
    pub run: Run,
}

fn one(v: f64) -> ([f64; MAX_OUT], usize) {
    let mut o = [0.0; MAX_OUT];
    o[0] = v;
    (o, 1)
}

fn mix(r: process::MixResult) -> ([f64; MAX_OUT], usize) {
    let mut o = [0.0; MAX_OUT];
    o[..6].copy_from_slice(&[
        r.dry_air_flow,
        r.t_dry_bulb,
        r.hum_ratio,
        r.enthalpy,
        r.rel_hum,
        f64::from(u8::from(r.fog)),
    ]);
    (o, 6)
}

fn state(r: process::ProcessState) -> ([f64; MAX_OUT], usize) {
    let mut o = [0.0; MAX_OUT];
    o[..4].copy_from_slice(&[r.t_dry_bulb, r.hum_ratio, r.enthalpy, r.rel_hum]);
    (o, 4)
}

fn coil(r: process::CoilLoads) -> ([f64; MAX_OUT], usize) {
    let mut o = [0.0; MAX_OUT];
    o[..5].copy_from_slice(&[
        r.condensate_flow,
        r.total,
        r.sensible,
        r.latent,
        r.sensible_heat_ratio,
    ]);
    (o, 5)
}

const NUM: &[&str] = &["value"];
const MIX: &[&str] = &["dry_air_flow", "t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum", "fog"];
const STATE: &[&str] = &["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"];
const COIL: &[&str] = &[
    "condensate_flow",
    "total",
    "sensible",
    "latent",
    "sensible_heat_ratio",
];

// One entry for each unit system: `$m` is the module path, `$f` the function, `$conv` the output
// converter. The argument list is written once and used for both.
macro_rules! both {
    ($f:ident, $si:ident, $ip:ident, $out:expr, $conv:expr, [$($arg:literal),+], $call:expr) => {
        [
            Entry {
                name: stringify!($si),
                inputs: &[$($arg),+],
                outputs: $out,
                run: |x| {
                    let f = process::$f;
                    $call(f, x).map($conv)
                },
            },
            Entry {
                name: stringify!($ip),
                inputs: &[$($arg),+],
                outputs: $out,
                run: |x| {
                    let f = process::ip::$f;
                    $call(f, x).map($conv)
                },
            },
        ]
    };
}

pub(crate) static PROCESS: [Entry; 20] = {
    let pairs = [
        both!(
            mix_streams,
            mix_streams_si,
            mix_streams_ip,
            MIX,
            mix,
            ["m1", "t1", "w1", "m2", "t2", "w2", "pressure"],
            |f: fn(f64, f64, f64, f64, f64, f64, f64) -> Result<process::MixResult, Error>,
             x: &[f64; 8]| f(x[0], x[1], x[2], x[3], x[4], x[5], x[6])
        ),
        both!(
            mix_fraction_for_temperature,
            mix_fraction_for_temperature_si,
            mix_fraction_for_temperature_ip,
            NUM,
            one,
            ["t1", "w1", "t2", "w2", "t_target", "pressure"],
            |f: fn(f64, f64, f64, f64, f64, f64) -> Result<f64, Error>, x: &[f64; 8]| f(
                x[0], x[1], x[2], x[3], x[4], x[5]
            )
        ),
        both!(
            mix_fraction_for_humidity,
            mix_fraction_for_humidity_si,
            mix_fraction_for_humidity_ip,
            NUM,
            one,
            ["w1", "w2", "w_target"],
            |f: fn(f64, f64, f64) -> Result<f64, Error>, x: &[f64; 8]| f(x[0], x[1], x[2])
        ),
        both!(
            sensible_heat,
            sensible_heat_si,
            sensible_heat_ip,
            NUM,
            one,
            ["m", "t_in", "t_out", "w", "pressure"],
            |f: fn(f64, f64, f64, f64, f64) -> Result<f64, Error>, x: &[f64; 8]| f(
                x[0], x[1], x[2], x[3], x[4]
            )
        ),
        both!(
            coil_loads,
            coil_loads_si,
            coil_loads_ip,
            COIL,
            coil,
            ["m", "t_in", "w_in", "t_out", "w_out", "t_condensate"],
            |f: fn(f64, f64, f64, f64, f64, f64) -> Result<process::CoilLoads, Error>,
             x: &[f64; 8]| f(x[0], x[1], x[2], x[3], x[4], x[5])
        ),
        both!(
            humidify_steam,
            humidify_steam_si,
            humidify_steam_ip,
            STATE,
            state,
            ["m", "t_in", "w_in", "steam_flow", "steam_enthalpy", "pressure"],
            |f: fn(f64, f64, f64, f64, f64, f64) -> Result<process::ProcessState, Error>,
             x: &[f64; 8]| f(x[0], x[1], x[2], x[3], x[4], x[5])
        ),
        both!(
            humidify_adiabatic,
            humidify_adiabatic_si,
            humidify_adiabatic_ip,
            STATE,
            state,
            ["t_in", "w_in", "effectiveness", "pressure"],
            |f: fn(f64, f64, f64, f64) -> Result<process::ProcessState, Error>, x: &[f64; 8]| f(
                x[0], x[1], x[2], x[3]
            )
        ),
        both!(
            coil_bypass,
            coil_bypass_si,
            coil_bypass_ip,
            STATE,
            state,
            ["t_in", "w_in", "t_apparatus_dew_point", "bypass_factor", "pressure"],
            |f: fn(f64, f64, f64, f64, f64) -> Result<process::ProcessState, Error>,
             x: &[f64; 8]| f(x[0], x[1], x[2], x[3], x[4])
        ),
        both!(
            bypass_factor_of,
            bypass_factor_of_si,
            bypass_factor_of_ip,
            NUM,
            one,
            ["h_in", "h_out", "h_adp"],
            |f: fn(f64, f64, f64) -> Result<f64, Error>, x: &[f64; 8]| f(x[0], x[1], x[2])
        ),
        both!(
            dry_air_mass_flow,
            dry_air_mass_flow_si,
            dry_air_mass_flow_ip,
            NUM,
            one,
            ["volume_flow", "t", "w", "pressure"],
            |f: fn(f64, f64, f64, f64) -> Result<f64, Error>, x: &[f64; 8]| f(
                x[0], x[1], x[2], x[3]
            )
        ),
    ];
    // Flatten the ten pairs in a const context.
    let mut out = [const { None }; 20];
    let mut i = 0;
    let mut it = pairs.into_iter();
    while let Some([a, b]) = it.next() {
        out[i] = Some(a);
        out[i + 1] = Some(b);
        i += 2;
    }
    out.map(|e| e.unwrap())
};
