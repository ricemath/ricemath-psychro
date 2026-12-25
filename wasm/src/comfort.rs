//! Comfort indices for the WebAssembly build. A table of its own, so the 45 `PsychroLib`
//! functions keep their indices. No allocation: the values go through the static buffers.
//! The `_f32` call exists for the 12 functions of `ricemath_psychro::comfort::single`.

use ricemath_psychro::{Error, comfort};

use crate::table::MAX_OUT;

type Run = fn(&[f64; 8]) -> Result<[f64; MAX_OUT], Error>;
type Run32 = fn(&[f32; 8]) -> Result<[f32; MAX_OUT], Error>;

pub(crate) struct Entry {
    pub name: &'static str,
    pub inputs: &'static [&'static str],
    pub run: Run,
    pub run32: Run32,
}

fn one<T: Default + Copy>(v: T) -> [T; MAX_OUT] {
    let mut o = [T::default(); MAX_OUT];
    o[0] = v;
    o
}

// One entry for a function of two numbers that returns a number.
macro_rules! two {
    ($name:ident, $a:literal, $b:literal) => {
        Entry {
            name: stringify!($name),
            inputs: &[$a, $b],
            run: |x| comfort::$name(x[0], x[1]).map(one),
            run32: |x| comfort::single::$name(x[0], x[1]).map(one),
        }
    };
}

pub(crate) static COMFORT: &[Entry] = &[
    two!(heat_index_f, "t_f", "rel_hum"),
    two!(heat_index_c, "t_c", "rel_hum"),
    two!(heat_index_f_or_air, "t_f", "rel_hum"),
    two!(heat_index_c_or_air, "t_c", "rel_hum"),
    two!(wind_chill_f, "t_f", "v_mph"),
    two!(wind_chill_c, "t_c", "v_kmh"),
    two!(wind_chill_f_or_air, "t_f", "v_mph"),
    two!(wind_chill_c_or_air, "t_c", "v_kmh"),
    two!(humidex, "t_c", "dew_point_c"),
    two!(humidex_from_rh, "t_c", "rel_hum"),
    // 1.0 when the point is inside the fitted range, else 0.0.
    Entry {
        name: "heat_index_in_fitted_range",
        inputs: &["t_f", "rel_hum"],
        run: |x| {
            Ok(one(f64::from(u8::from(
                comfort::heat_index_in_fitted_range(x[0], x[1]),
            ))))
        },
        run32: |x| {
            Ok(one(f32::from(u8::from(
                comfort::single::heat_index_in_fitted_range(x[0], x[1]),
            ))))
        },
    },
    // The band number: 0 under 20, 1 from 20 to 29, 2 from 30 to 39, 3 from 40 to 45, 4 over 45.
    Entry {
        name: "humidex_band",
        inputs: &["humidex"],
        run: |x| Ok(one(f64::from(band(comfort::humidex_band(x[0]))))),
        run32: |x| Ok(one(f32::from(band(comfort::single::humidex_band(x[0]))))),
    },
];

fn band(b: comfort::HumidexBand) -> u8 {
    match b {
        comfort::HumidexBand::From20To29 => 1,
        comfort::HumidexBand::From30To39 => 2,
        comfort::HumidexBand::From40To45 => 3,
        comfort::HumidexBand::Over45 => 4,
        _ => 0,
    }
}
