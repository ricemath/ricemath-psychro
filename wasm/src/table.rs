//! The table of exported functions: name, input names in the order of the Rust signature, output
//! names, and the SI and IP entry points. Same list as the dispatcher in `tests/common/mod.rs`.

use ricemath_psychro::{Error, MoistAir, MoistAir32, ip, ip32, si, si32};

/// Largest number of outputs of one function (the bundles).
pub(crate) const MAX_OUT: usize = 8;

pub(crate) type Out = ([f64; MAX_OUT], usize);
pub(crate) type Run32 = fn(&[f32]) -> Result<([f32; MAX_OUT], usize), Error>;

pub(crate) type Run = fn(&[f64]) -> Result<Out, Error>;

pub(crate) struct Entry {
    pub name: &'static str,
    pub inputs: &'static [&'static str],
    pub outputs: &'static [&'static str],
    pub si: Option<Run>,
    pub ip: Option<Run>,
    pub si32: Option<Run32>,
    pub ip32: Option<Run32>,
}

// Preserve slice callers while giving each delegate a fixed-size argument array.
// Missing inputs follow the core API's non-finite input error path.
macro_rules! with_args {
    ($a:ident, $body:expr) => {
        |inputs| {
            let $a: [_; 8] = core::array::from_fn(|index| {
                inputs
                    .get(index)
                    .copied()
                    .unwrap_or_else(|| f32::NAN.into())
            });
            $body
        }
    };
}

fn one<T: Default + Copy>(r: Result<T, Error>) -> Result<([T; MAX_OUT], usize), Error> {
    r.map(|v| {
        let mut o = [T::default(); MAX_OUT];
        o[0] = v;
        (o, 1)
    })
}

macro_rules! bundle_output {
    ($name:ident, $air:ty, $num:ty) => {
        fn $name(r: Result<$air, Error>) -> Result<([$num; MAX_OUT], usize), Error> {
            r.map(|s| {
                (
                    [
                        s.hum_ratio,
                        s.t_wet_bulb,
                        s.t_dew_point,
                        s.rel_hum,
                        s.vap_pres,
                        s.moist_air_enthalpy,
                        s.moist_air_volume,
                        s.degree_of_saturation,
                    ],
                    8,
                )
            })
        }
    };
}
bundle_output!(bundle, MoistAir, f64);
bundle_output!(bundle32, MoistAir32, f32);

pub(crate) static TABLE: &[Entry] = &[
    Entry {
        name: "calc_from_rel_hum",
        inputs: &["t_dry_bulb", "rel_hum", "pressure"],
        outputs: &[
            "hum_ratio",
            "t_wet_bulb",
            "t_dew_point",
            "rel_hum",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        si: Some(with_args!(
            a,
            bundle(si::calc_from_rel_hum(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(
            a,
            bundle32(si32::calc_from_rel_hum(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(
            a,
            bundle(ip::calc_from_rel_hum(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(
            a,
            bundle32(ip32::calc_from_rel_hum(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "calc_from_t_dew_point",
        inputs: &["t_dry_bulb", "t_dew_point", "pressure"],
        outputs: &[
            "hum_ratio",
            "t_wet_bulb",
            "t_dew_point",
            "rel_hum",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        si: Some(with_args!(
            a,
            bundle(si::calc_from_t_dew_point(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(
            a,
            bundle32(si32::calc_from_t_dew_point(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(
            a,
            bundle(ip::calc_from_t_dew_point(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(
            a,
            bundle32(ip32::calc_from_t_dew_point(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "calc_from_t_wet_bulb",
        inputs: &["t_dry_bulb", "t_wet_bulb", "pressure"],
        outputs: &[
            "hum_ratio",
            "t_wet_bulb",
            "t_dew_point",
            "rel_hum",
            "vap_pres",
            "moist_air_enthalpy",
            "moist_air_volume",
            "degree_of_saturation",
        ],
        si: Some(with_args!(
            a,
            bundle(si::calc_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(
            a,
            bundle32(si32::calc_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(
            a,
            bundle(ip::calc_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(
            a,
            bundle32(ip32::calc_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "degree_of_saturation",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["degree_of_saturation"],
        si: Some(with_args!(
            a,
            one(si::degree_of_saturation(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(
            a,
            one(si32::degree_of_saturation(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(
            a,
            one(ip::degree_of_saturation(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(
            a,
            one(ip32::degree_of_saturation(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "dry_air_density",
        inputs: &["t_dry_bulb", "pressure"],
        outputs: &["dry_air_density"],
        si: Some(with_args!(a, one(si::dry_air_density(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::dry_air_density(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::dry_air_density(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::dry_air_density(a[0], a[1])))),
    },
    Entry {
        name: "dry_air_enthalpy",
        inputs: &["t_dry_bulb"],
        outputs: &["dry_air_enthalpy"],
        si: Some(with_args!(a, one(si::dry_air_enthalpy(a[0])))),
        si32: Some(with_args!(a, one(si32::dry_air_enthalpy(a[0])))),
        ip: Some(with_args!(a, one(ip::dry_air_enthalpy(a[0])))),
        ip32: Some(with_args!(a, one(ip32::dry_air_enthalpy(a[0])))),
    },
    Entry {
        name: "dry_air_volume",
        inputs: &["t_dry_bulb", "pressure"],
        outputs: &["dry_air_volume"],
        si: Some(with_args!(a, one(si::dry_air_volume(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::dry_air_volume(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::dry_air_volume(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::dry_air_volume(a[0], a[1])))),
    },
    Entry {
        name: "hum_ratio_from_enthalpy_and_t_dry_bulb",
        inputs: &["enthalpy", "t_dry_bulb"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(a, {
            one(si::hum_ratio_from_enthalpy_and_t_dry_bulb(a[0], a[1]))
        })),
        si32: Some(with_args!(a, {
            one(si32::hum_ratio_from_enthalpy_and_t_dry_bulb(a[0], a[1]))
        })),
        ip: Some(with_args!(a, {
            one(ip::hum_ratio_from_enthalpy_and_t_dry_bulb(a[0], a[1]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::hum_ratio_from_enthalpy_and_t_dry_bulb(a[0], a[1]))
        })),
    },
    Entry {
        name: "hum_ratio_from_rel_hum",
        inputs: &["t_dry_bulb", "rel_hum", "pressure"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(
            a,
            one(si::hum_ratio_from_rel_hum(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(a, {
            one(si32::hum_ratio_from_rel_hum(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(
            a,
            one(ip::hum_ratio_from_rel_hum(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(a, {
            one(ip32::hum_ratio_from_rel_hum(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "hum_ratio_from_specific_hum",
        inputs: &["specific_hum"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(a, one(si::hum_ratio_from_specific_hum(a[0])))),
        si32: Some(with_args!(a, one(si32::hum_ratio_from_specific_hum(a[0])))),
        ip: Some(with_args!(a, one(ip::hum_ratio_from_specific_hum(a[0])))),
        ip32: Some(with_args!(a, one(ip32::hum_ratio_from_specific_hum(a[0])))),
    },
    Entry {
        name: "hum_ratio_from_t_dew_point",
        inputs: &["t_dew_point", "pressure"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(
            a,
            one(si::hum_ratio_from_t_dew_point(a[0], a[1]))
        )),
        si32: Some(with_args!(
            a,
            one(si32::hum_ratio_from_t_dew_point(a[0], a[1]))
        )),
        ip: Some(with_args!(
            a,
            one(ip::hum_ratio_from_t_dew_point(a[0], a[1]))
        )),
        ip32: Some(with_args!(
            a,
            one(ip32::hum_ratio_from_t_dew_point(a[0], a[1]))
        )),
    },
    Entry {
        name: "hum_ratio_from_t_wet_bulb",
        inputs: &["t_dry_bulb", "t_wet_bulb", "pressure"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(a, {
            one(si::hum_ratio_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        si32: Some(with_args!(a, {
            one(si32::hum_ratio_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(a, {
            one(ip::hum_ratio_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::hum_ratio_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "hum_ratio_from_vap_pres",
        inputs: &["vap_pres", "pressure"],
        outputs: &["hum_ratio"],
        si: Some(with_args!(a, one(si::hum_ratio_from_vap_pres(a[0], a[1])))),
        si32: Some(with_args!(
            a,
            one(si32::hum_ratio_from_vap_pres(a[0], a[1]))
        )),
        ip: Some(with_args!(a, one(ip::hum_ratio_from_vap_pres(a[0], a[1])))),
        ip32: Some(with_args!(
            a,
            one(ip32::hum_ratio_from_vap_pres(a[0], a[1]))
        )),
    },
    Entry {
        name: "moist_air_density",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["moist_air_density"],
        si: Some(with_args!(a, one(si::moist_air_density(a[0], a[1], a[2])))),
        si32: Some(with_args!(
            a,
            one(si32::moist_air_density(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(a, one(ip::moist_air_density(a[0], a[1], a[2])))),
        ip32: Some(with_args!(
            a,
            one(ip32::moist_air_density(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "moist_air_enthalpy",
        inputs: &["t_dry_bulb", "hum_ratio"],
        outputs: &["moist_air_enthalpy"],
        si: Some(with_args!(a, one(si::moist_air_enthalpy(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::moist_air_enthalpy(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::moist_air_enthalpy(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::moist_air_enthalpy(a[0], a[1])))),
    },
    Entry {
        name: "moist_air_volume",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["moist_air_volume"],
        si: Some(with_args!(a, one(si::moist_air_volume(a[0], a[1], a[2])))),
        si32: Some(with_args!(a, one(si32::moist_air_volume(a[0], a[1], a[2])))),
        ip: Some(with_args!(a, one(ip::moist_air_volume(a[0], a[1], a[2])))),
        ip32: Some(with_args!(a, one(ip32::moist_air_volume(a[0], a[1], a[2])))),
    },
    Entry {
        name: "rel_hum_from_hum_ratio",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["rel_hum"],
        si: Some(with_args!(
            a,
            one(si::rel_hum_from_hum_ratio(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(a, {
            one(si32::rel_hum_from_hum_ratio(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(
            a,
            one(ip::rel_hum_from_hum_ratio(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(a, {
            one(ip32::rel_hum_from_hum_ratio(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "rel_hum_from_t_dew_point",
        inputs: &["t_dry_bulb", "t_dew_point"],
        outputs: &["rel_hum"],
        si: Some(with_args!(a, one(si::rel_hum_from_t_dew_point(a[0], a[1])))),
        si32: Some(with_args!(
            a,
            one(si32::rel_hum_from_t_dew_point(a[0], a[1]))
        )),
        ip: Some(with_args!(a, one(ip::rel_hum_from_t_dew_point(a[0], a[1])))),
        ip32: Some(with_args!(
            a,
            one(ip32::rel_hum_from_t_dew_point(a[0], a[1]))
        )),
    },
    Entry {
        name: "rel_hum_from_t_wet_bulb",
        inputs: &["t_dry_bulb", "t_wet_bulb", "pressure"],
        outputs: &["rel_hum"],
        si: Some(with_args!(
            a,
            one(si::rel_hum_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(a, {
            one(si32::rel_hum_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(
            a,
            one(ip::rel_hum_from_t_wet_bulb(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(a, {
            one(ip32::rel_hum_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "rel_hum_from_vap_pres",
        inputs: &["t_dry_bulb", "vap_pres"],
        outputs: &["rel_hum"],
        si: Some(with_args!(a, one(si::rel_hum_from_vap_pres(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::rel_hum_from_vap_pres(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::rel_hum_from_vap_pres(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::rel_hum_from_vap_pres(a[0], a[1])))),
    },
    Entry {
        name: "sat_air_enthalpy",
        inputs: &["t_dry_bulb", "pressure"],
        outputs: &["sat_air_enthalpy"],
        si: Some(with_args!(a, one(si::sat_air_enthalpy(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::sat_air_enthalpy(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::sat_air_enthalpy(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::sat_air_enthalpy(a[0], a[1])))),
    },
    Entry {
        name: "sat_hum_ratio",
        inputs: &["t_dry_bulb", "pressure"],
        outputs: &["sat_hum_ratio"],
        si: Some(with_args!(a, one(si::sat_hum_ratio(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::sat_hum_ratio(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::sat_hum_ratio(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::sat_hum_ratio(a[0], a[1])))),
    },
    Entry {
        name: "sat_vap_pres",
        inputs: &["t_dry_bulb"],
        outputs: &["sat_vap_pres"],
        si: Some(with_args!(a, one(si::sat_vap_pres(a[0])))),
        si32: Some(with_args!(a, one(si32::sat_vap_pres(a[0])))),
        ip: Some(with_args!(a, one(ip::sat_vap_pres(a[0])))),
        ip32: Some(with_args!(a, one(ip32::sat_vap_pres(a[0])))),
    },
    Entry {
        name: "sea_level_pressure",
        inputs: &["station_pressure", "altitude", "t_dry_bulb"],
        outputs: &["sea_level_pressure"],
        si: Some(with_args!(a, one(si::sea_level_pressure(a[0], a[1], a[2])))),
        si32: Some(with_args!(
            a,
            one(si32::sea_level_pressure(a[0], a[1], a[2]))
        )),
        ip: Some(with_args!(a, one(ip::sea_level_pressure(a[0], a[1], a[2])))),
        ip32: Some(with_args!(
            a,
            one(ip32::sea_level_pressure(a[0], a[1], a[2]))
        )),
    },
    Entry {
        name: "specific_hum_from_hum_ratio",
        inputs: &["hum_ratio"],
        outputs: &["specific_hum"],
        si: Some(with_args!(a, one(si::specific_hum_from_hum_ratio(a[0])))),
        si32: Some(with_args!(a, one(si32::specific_hum_from_hum_ratio(a[0])))),
        ip: Some(with_args!(a, one(ip::specific_hum_from_hum_ratio(a[0])))),
        ip32: Some(with_args!(a, one(ip32::specific_hum_from_hum_ratio(a[0])))),
    },
    Entry {
        name: "standard_atm_pressure",
        inputs: &["altitude"],
        outputs: &["standard_atm_pressure"],
        si: Some(with_args!(a, one(si::standard_atm_pressure(a[0])))),
        si32: Some(with_args!(a, one(si32::standard_atm_pressure(a[0])))),
        ip: Some(with_args!(a, one(ip::standard_atm_pressure(a[0])))),
        ip32: Some(with_args!(a, one(ip32::standard_atm_pressure(a[0])))),
    },
    Entry {
        name: "standard_atm_temperature",
        inputs: &["altitude"],
        outputs: &["standard_atm_temperature"],
        si: Some(with_args!(a, one(si::standard_atm_temperature(a[0])))),
        si32: Some(with_args!(a, one(si32::standard_atm_temperature(a[0])))),
        ip: Some(with_args!(a, one(ip::standard_atm_temperature(a[0])))),
        ip32: Some(with_args!(a, one(ip32::standard_atm_temperature(a[0])))),
    },
    Entry {
        name: "station_pressure",
        inputs: &["sea_level_pressure", "altitude", "t_dry_bulb"],
        outputs: &["station_pressure"],
        si: Some(with_args!(a, one(si::station_pressure(a[0], a[1], a[2])))),
        si32: Some(with_args!(a, one(si32::station_pressure(a[0], a[1], a[2])))),
        ip: Some(with_args!(a, one(ip::station_pressure(a[0], a[1], a[2])))),
        ip32: Some(with_args!(a, one(ip32::station_pressure(a[0], a[1], a[2])))),
    },
    Entry {
        name: "t_celsius_from_t_kelvin",
        inputs: &["t_kelvin"],
        outputs: &["t_celsius"],
        si: Some(with_args!(a, one(si::t_celsius_from_t_kelvin(a[0])))),
        si32: Some(with_args!(a, one(si32::t_celsius_from_t_kelvin(a[0])))),
        ip: None,
        ip32: None,
    },
    Entry {
        name: "t_dew_point_from_hum_ratio",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["t_dew_point"],
        si: Some(with_args!(a, {
            one(si::t_dew_point_from_hum_ratio(a[0], a[1], a[2]))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_dew_point_from_hum_ratio(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_dew_point_from_hum_ratio(a[0], a[1], a[2]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_dew_point_from_hum_ratio(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "t_dew_point_from_rel_hum",
        inputs: &["t_dry_bulb", "rel_hum"],
        outputs: &["t_dew_point"],
        si: Some(with_args!(a, one(si::t_dew_point_from_rel_hum(a[0], a[1])))),
        si32: Some(with_args!(
            a,
            one(si32::t_dew_point_from_rel_hum(a[0], a[1]))
        )),
        ip: Some(with_args!(a, one(ip::t_dew_point_from_rel_hum(a[0], a[1])))),
        ip32: Some(with_args!(
            a,
            one(ip32::t_dew_point_from_rel_hum(a[0], a[1]))
        )),
    },
    Entry {
        name: "t_dew_point_from_t_wet_bulb",
        inputs: &["t_dry_bulb", "t_wet_bulb", "pressure"],
        outputs: &["t_dew_point"],
        si: Some(with_args!(a, {
            one(si::t_dew_point_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_dew_point_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_dew_point_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_dew_point_from_t_wet_bulb(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "t_dew_point_from_vap_pres",
        inputs: &["t_dry_bulb", "vap_pres"],
        outputs: &["t_dew_point"],
        si: Some(with_args!(
            a,
            one(si::t_dew_point_from_vap_pres(a[0], a[1]))
        )),
        si32: Some(with_args!(
            a,
            one(si32::t_dew_point_from_vap_pres(a[0], a[1]))
        )),
        ip: Some(with_args!(
            a,
            one(ip::t_dew_point_from_vap_pres(a[0], a[1]))
        )),
        ip32: Some(with_args!(
            a,
            one(ip32::t_dew_point_from_vap_pres(a[0], a[1]))
        )),
    },
    Entry {
        name: "t_dry_bulb_from_enthalpy_and_hum_ratio",
        inputs: &["enthalpy", "hum_ratio"],
        outputs: &["t_dry_bulb"],
        si: Some(with_args!(a, {
            one(si::t_dry_bulb_from_enthalpy_and_hum_ratio(a[0], a[1]))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_dry_bulb_from_enthalpy_and_hum_ratio(a[0], a[1]))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_dry_bulb_from_enthalpy_and_hum_ratio(a[0], a[1]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_dry_bulb_from_enthalpy_and_hum_ratio(a[0], a[1]))
        })),
    },
    Entry {
        name: "t_dry_bulb_from_moist_air_volume_and_hum_ratio",
        inputs: &["volume", "hum_ratio", "pressure"],
        outputs: &["t_dry_bulb"],
        si: Some(with_args!(a, {
            one(si::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a[0], a[1], a[2],
            ))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a[0], a[1], a[2],
            ))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a[0], a[1], a[2],
            ))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_dry_bulb_from_moist_air_volume_and_hum_ratio(
                a[0], a[1], a[2],
            ))
        })),
    },
    Entry {
        name: "t_fahrenheit_from_t_rankine",
        inputs: &["t_rankine"],
        outputs: &["t_fahrenheit"],
        si: None,
        si32: None,
        ip: Some(with_args!(a, one(ip::t_fahrenheit_from_t_rankine(a[0])))),
        ip32: Some(with_args!(a, one(ip32::t_fahrenheit_from_t_rankine(a[0])))),
    },
    Entry {
        name: "t_kelvin_from_t_celsius",
        inputs: &["t_celsius"],
        outputs: &["t_kelvin"],
        si: Some(with_args!(a, one(si::t_kelvin_from_t_celsius(a[0])))),
        si32: Some(with_args!(a, one(si32::t_kelvin_from_t_celsius(a[0])))),
        ip: None,
        ip32: None,
    },
    Entry {
        name: "t_rankine_from_t_fahrenheit",
        inputs: &["t_fahrenheit"],
        outputs: &["t_rankine"],
        si: None,
        si32: None,
        ip: Some(with_args!(a, one(ip::t_rankine_from_t_fahrenheit(a[0])))),
        ip32: Some(with_args!(a, one(ip32::t_rankine_from_t_fahrenheit(a[0])))),
    },
    Entry {
        name: "t_wet_bulb_from_hum_ratio",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["t_wet_bulb"],
        si: Some(with_args!(a, {
            one(si::t_wet_bulb_from_hum_ratio(a[0], a[1], a[2]))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_wet_bulb_from_hum_ratio(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_wet_bulb_from_hum_ratio(a[0], a[1], a[2]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_wet_bulb_from_hum_ratio(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "t_wet_bulb_from_rel_hum",
        inputs: &["t_dry_bulb", "rel_hum", "pressure"],
        outputs: &["t_wet_bulb"],
        si: Some(with_args!(
            a,
            one(si::t_wet_bulb_from_rel_hum(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(a, {
            one(si32::t_wet_bulb_from_rel_hum(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(
            a,
            one(ip::t_wet_bulb_from_rel_hum(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(a, {
            one(ip32::t_wet_bulb_from_rel_hum(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "t_wet_bulb_from_t_dew_point",
        inputs: &["t_dry_bulb", "t_dew_point", "pressure"],
        outputs: &["t_wet_bulb"],
        si: Some(with_args!(a, {
            one(si::t_wet_bulb_from_t_dew_point(a[0], a[1], a[2]))
        })),
        si32: Some(with_args!(a, {
            one(si32::t_wet_bulb_from_t_dew_point(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(a, {
            one(ip::t_wet_bulb_from_t_dew_point(a[0], a[1], a[2]))
        })),
        ip32: Some(with_args!(a, {
            one(ip32::t_wet_bulb_from_t_dew_point(a[0], a[1], a[2]))
        })),
    },
    Entry {
        name: "vap_pres_from_hum_ratio",
        inputs: &["hum_ratio", "pressure"],
        outputs: &["vap_pres"],
        si: Some(with_args!(a, one(si::vap_pres_from_hum_ratio(a[0], a[1])))),
        si32: Some(with_args!(
            a,
            one(si32::vap_pres_from_hum_ratio(a[0], a[1]))
        )),
        ip: Some(with_args!(a, one(ip::vap_pres_from_hum_ratio(a[0], a[1])))),
        ip32: Some(with_args!(
            a,
            one(ip32::vap_pres_from_hum_ratio(a[0], a[1]))
        )),
    },
    Entry {
        name: "vap_pres_from_rel_hum",
        inputs: &["t_dry_bulb", "rel_hum"],
        outputs: &["vap_pres"],
        si: Some(with_args!(a, one(si::vap_pres_from_rel_hum(a[0], a[1])))),
        si32: Some(with_args!(a, one(si32::vap_pres_from_rel_hum(a[0], a[1])))),
        ip: Some(with_args!(a, one(ip::vap_pres_from_rel_hum(a[0], a[1])))),
        ip32: Some(with_args!(a, one(ip32::vap_pres_from_rel_hum(a[0], a[1])))),
    },
    Entry {
        name: "vap_pres_from_t_dew_point",
        inputs: &["t_dew_point"],
        outputs: &["vap_pres"],
        si: Some(with_args!(a, one(si::vap_pres_from_t_dew_point(a[0])))),
        si32: Some(with_args!(a, one(si32::vap_pres_from_t_dew_point(a[0])))),
        ip: Some(with_args!(a, one(ip::vap_pres_from_t_dew_point(a[0])))),
        ip32: Some(with_args!(a, one(ip32::vap_pres_from_t_dew_point(a[0])))),
    },
    Entry {
        name: "vapor_pressure_deficit",
        inputs: &["t_dry_bulb", "hum_ratio", "pressure"],
        outputs: &["vapor_pressure_deficit"],
        si: Some(with_args!(
            a,
            one(si::vapor_pressure_deficit(a[0], a[1], a[2]))
        )),
        si32: Some(with_args!(a, {
            one(si32::vapor_pressure_deficit(a[0], a[1], a[2]))
        })),
        ip: Some(with_args!(
            a,
            one(ip::vapor_pressure_deficit(a[0], a[1], a[2]))
        )),
        ip32: Some(with_args!(a, {
            one(ip32::vapor_pressure_deficit(a[0], a[1], a[2]))
        })),
    },
];

#[cfg(test)]
mod tests {
    use super::TABLE;
    use ricemath_psychro::ErrorKind;

    #[test]
    fn missing_arguments_report_non_finite() {
        // Given each supported function and unit system, when no arguments are
        // supplied, then both precisions return the core non-finite input error.
        for entry in TABLE {
            for run in [entry.si, entry.ip].into_iter().flatten() {
                assert!(matches!(run(&[]), Err(error) if error.kind() == ErrorKind::NonFinite));
            }
            for run in [entry.si32, entry.ip32].into_iter().flatten() {
                assert!(matches!(run(&[]), Err(error) if error.kind() == ErrorKind::NonFinite));
            }
        }
    }
}
