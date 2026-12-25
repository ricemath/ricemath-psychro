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
const MIX: &[&str] = &[
    "dry_air_flow",
    "t_dry_bulb",
    "hum_ratio",
    "enthalpy",
    "rel_hum",
    "fog",
];
const STATE: &[&str] = &["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"];
const COIL: &[&str] = &[
    "condensate_flow",
    "total",
    "sensible",
    "latent",
    "sensible_heat_ratio",
];

// One table entry: `$path` is the Rust function, `$conv` turns its result into outputs.
macro_rules! entry {
    ($name:literal, $path:path, $out:expr, $conv:expr, [$($arg:literal => $i:literal),+]) => {
        Entry {
            name: $name,
            inputs: &[$($arg),+],
            outputs: $out,
            run: |x| $path($(x[$i]),+).map($conv),
        }
    };
}

pub(crate) static PROCESS: [Entry; 20] = [
    entry!("mix_streams_si", process::mix_streams, MIX, mix, ["m1" => 0, "t1" => 1, "w1" => 2, "m2" => 3, "t2" => 4, "w2" => 5, "pressure" => 6]),
    entry!("mix_streams_ip", process::ip::mix_streams, MIX, mix, ["m1" => 0, "t1" => 1, "w1" => 2, "m2" => 3, "t2" => 4, "w2" => 5, "pressure" => 6]),
    entry!("mix_fraction_for_temperature_si", process::mix_fraction_for_temperature, NUM, one, ["t1" => 0, "w1" => 1, "t2" => 2, "w2" => 3, "t_target" => 4, "pressure" => 5]),
    entry!("mix_fraction_for_temperature_ip", process::ip::mix_fraction_for_temperature, NUM, one, ["t1" => 0, "w1" => 1, "t2" => 2, "w2" => 3, "t_target" => 4, "pressure" => 5]),
    entry!("mix_fraction_for_humidity_si", process::mix_fraction_for_humidity, NUM, one, ["w1" => 0, "w2" => 1, "w_target" => 2]),
    entry!("mix_fraction_for_humidity_ip", process::ip::mix_fraction_for_humidity, NUM, one, ["w1" => 0, "w2" => 1, "w_target" => 2]),
    entry!("sensible_heat_si", process::sensible_heat, NUM, one, ["m" => 0, "t_in" => 1, "t_out" => 2, "w" => 3, "pressure" => 4]),
    entry!("sensible_heat_ip", process::ip::sensible_heat, NUM, one, ["m" => 0, "t_in" => 1, "t_out" => 2, "w" => 3, "pressure" => 4]),
    entry!("coil_loads_si", process::coil_loads, COIL, coil, ["m" => 0, "t_in" => 1, "w_in" => 2, "t_out" => 3, "w_out" => 4, "t_condensate" => 5]),
    entry!("coil_loads_ip", process::ip::coil_loads, COIL, coil, ["m" => 0, "t_in" => 1, "w_in" => 2, "t_out" => 3, "w_out" => 4, "t_condensate" => 5]),
    entry!("humidify_steam_si", process::humidify_steam, STATE, state, ["m" => 0, "t_in" => 1, "w_in" => 2, "steam_flow" => 3, "steam_enthalpy" => 4, "pressure" => 5]),
    entry!("humidify_steam_ip", process::ip::humidify_steam, STATE, state, ["m" => 0, "t_in" => 1, "w_in" => 2, "steam_flow" => 3, "steam_enthalpy" => 4, "pressure" => 5]),
    entry!("humidify_adiabatic_si", process::humidify_adiabatic, STATE, state, ["t_in" => 0, "w_in" => 1, "effectiveness" => 2, "pressure" => 3]),
    entry!("humidify_adiabatic_ip", process::ip::humidify_adiabatic, STATE, state, ["t_in" => 0, "w_in" => 1, "effectiveness" => 2, "pressure" => 3]),
    entry!("coil_bypass_si", process::coil_bypass, STATE, state, ["t_in" => 0, "w_in" => 1, "t_apparatus_dew_point" => 2, "bypass_factor" => 3, "pressure" => 4]),
    entry!("coil_bypass_ip", process::ip::coil_bypass, STATE, state, ["t_in" => 0, "w_in" => 1, "t_apparatus_dew_point" => 2, "bypass_factor" => 3, "pressure" => 4]),
    entry!("bypass_factor_of_si", process::bypass_factor_of, NUM, one, ["h_in" => 0, "h_out" => 1, "h_adp" => 2]),
    entry!("bypass_factor_of_ip", process::ip::bypass_factor_of, NUM, one, ["h_in" => 0, "h_out" => 1, "h_adp" => 2]),
    entry!("dry_air_mass_flow_si", process::dry_air_mass_flow, NUM, one, ["volume_flow" => 0, "t" => 1, "w" => 2, "pressure" => 3]),
    entry!("dry_air_mass_flow_ip", process::ip::dry_air_mass_flow, NUM, one, ["volume_flow" => 0, "t" => 1, "w" => 2, "pressure" => 3]),
];
