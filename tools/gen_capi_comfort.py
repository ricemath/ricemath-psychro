"""Write the C exports of the comfort indices and the air processes.

Usage: python3 -I tools/gen_capi_comfort.py [--check]

Writes capi/generated/comfort.rs and capi/generated/ricemath_psychro_comfort.h.
Rust names come from docs/expansion/comfort-indices-rs.md and air-processes-rs.md.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
T = {"f64": "double", "f32": "float"}

# (name, args, unit doc) of the comfort functions that return one real number.
COMFORT = [
    (
        "heat_index_f",
        ["t_f", "rel_hum"],
        "t_f in degF, rel_hum a fraction; result degF",
    ),
    (
        "heat_index_c",
        ["t_c", "rel_hum"],
        "t_c in degC, rel_hum a fraction; result degC",
    ),
    (
        "heat_index_f_or_air",
        ["t_f", "rel_hum"],
        "as heat_index_f; the air temperature outside the fit",
    ),
    (
        "heat_index_c_or_air",
        ["t_c", "rel_hum"],
        "as heat_index_c; the air temperature outside the fit",
    ),
    ("wind_chill_f", ["t_f", "v_mph"], "t_f in degF, v_mph in mph; result degF"),
    ("wind_chill_c", ["t_c", "v_kmh"], "t_c in degC, v_kmh in km/h; result degC"),
    (
        "wind_chill_f_or_air",
        ["t_f", "v_mph"],
        "as wind_chill_f; the air temperature outside the range",
    ),
    (
        "wind_chill_c_or_air",
        ["t_c", "v_kmh"],
        "as wind_chill_c; the air temperature outside the range",
    ),
    (
        "humidex",
        ["t_c", "dew_point_c"],
        "t_c and dew_point_c in degC; result humidex number",
    ),
    (
        "humidex_from_rh",
        ["t_c", "rel_hum"],
        "t_c in degC, rel_hum a fraction; result humidex number",
    ),
]
# Process functions: (name, args, result kind, doc). Result kind: real, mix, state, coil.
PROCESS = [
    (
        "mix_streams",
        ["m1", "t1", "w1", "m2", "t2", "w2", "pressure"],
        "mix",
        "Mix two streams; flows per dry air.",
    ),
    (
        "mix_fraction_for_temperature",
        ["t1", "w1", "t2", "w2", "t_target", "pressure"],
        "real",
        "Fraction of stream 1 for a target temperature.",
    ),
    (
        "mix_fraction_for_humidity",
        ["w1", "w2", "w_target"],
        "real",
        "Fraction of stream 1 for a target humidity ratio.",
    ),
    (
        "sensible_heat",
        ["m", "t_in", "t_out", "w", "pressure"],
        "real",
        "Sensible heat of a stream with no condensate.",
    ),
    (
        "coil_loads",
        ["m", "t_in", "w_in", "t_out", "w_out", "t_condensate"],
        "coil",
        "Loads of a cooling and dehumidifying coil.",
    ),
    (
        "humidify_steam",
        ["m", "t_in", "w_in", "steam_flow", "steam_enthalpy", "pressure"],
        "state",
        "Add steam to a stream.",
    ),
    (
        "humidify_adiabatic",
        ["t_in", "w_in", "effectiveness", "pressure"],
        "state",
        "Spray or pad humidifier.",
    ),
    (
        "coil_bypass",
        ["t_in", "w_in", "t_apparatus_dew_point", "bypass_factor", "pressure"],
        "state",
        "Coil with a bypass factor.",
    ),
    (
        "bypass_factor_of",
        ["h_in", "h_out", "h_adp"],
        "real",
        "Bypass factor from enthalpies.",
    ),
    (
        "dry_air_mass_flow",
        ["volume_flow", "t", "w", "pressure"],
        "real",
        "Dry-air mass flow from a volume flow.",
    ),
]
STRUCTS = {
    "mix": (
        "RmMixResult",
        "rm_psychro_mix_result",
        ["dry_air_flow", "t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"],
        "fog",
    ),
    "state": (
        "RmProcessState",
        "rm_psychro_process_state",
        ["t_dry_bulb", "hum_ratio", "enthalpy", "rel_hum"],
        None,
    ),
    "coil": (
        "RmCoilLoads",
        "rm_psychro_coil_loads",
        ["condensate_flow", "total", "sensible", "latent", "sensible_heat_ratio"],
        None,
    ),
}


def rust_fn(
    sym: str, path: str, args: list[str], types: tuple[str, str, str, str]
) -> str:
    """Return the Rust text of one export. types: input type, output type, body, doc."""
    rty, out_ty, body, ret_doc = types
    params = ", ".join(f"{a}: {rty}" for a in args)
    names = ", ".join(f'"{a}"' for a in args)
    call = ", ".join(args)
    ret_doc = re.sub(r"\b([a-z]+(?:_[a-z0-9]+)+)\b", r"`\1`", ret_doc)
    return f"""/// {ret_doc}
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {sym}({params}, out: *mut {out_ty}) -> i32 {{
    if out.is_null() {{
        return 5;
    }}
    match {path}({call}) {{
        Ok(v) => {{
            // SAFETY: checked non-null; the caller guarantees alignment and writable storage.
            unsafe {{ out.write({body}) }};
            0
        }}
        Err(e) => error_code(e, &[{names}]),
    }}
}}

"""


def c_decl(sym: str, args: list[str], cty: str, out_ty: str, doc: str) -> str:
    """Return the C declaration of one export."""
    params = ", ".join(f"{cty} {a}" for a in args)
    return f"/* {doc} */\nint32_t {sym}({params}, {out_ty} *out);\n\n"


def build() -> tuple[str, str]:
    """Return the Rust text and the C header text."""
    rs = [
        "// Generated by python3 -I tools/gen_capi_comfort.py. Do not edit by hand.\n\n"
    ]
    hd = [
        (
            "/* Generated by python3 -I tools/gen_capi_comfort.py. Do not edit by hand. */\n"
            "#ifndef RICEMATH_PSYCHRO_COMFORT_H\n#define RICEMATH_PSYCHRO_COMFORT_H\n"
            '#include "ricemath_psychro.h"\n#ifdef __cplusplus\nextern "C" {\n#endif\n'
            "/* Comfort indices and air processes. Status codes as ricemath_psychro.h.\n"
            " * On error nothing is written. The output pointer is required (code 5 if NULL).\n"
            " * Units are in the argument names: t_f degF, t_c degC, v_mph mph, v_kmh km/h.\n"
            " * Relative humidity is a fraction. SI process forms use degC, kg/s, J/kg, Pa;\n"
            " * IP forms (_ip) use degF, lb/s, Btu/lb, psi. Humidity ratio is kg/kg (lb/lb).\n"
            " * Result structs belong to the caller. fog is 1 when over saturation.\n"
            " * Humidex band codes: 0 under 20, 1 20-29, 2 30-39, 3 40-45, 4 over 45. */\n"
            "typedef struct {\n"
            "    double dry_air_flow, t_dry_bulb, hum_ratio, enthalpy, rel_hum;\n"
            "    int32_t fog;\n"
            "} rm_psychro_mix_result;\n"
            "typedef struct {\n"
            "    double t_dry_bulb, hum_ratio, enthalpy, rel_hum;\n"
            "} rm_psychro_process_state;\n"
            "typedef struct {\n"
            "    double condensate_flow, total, sensible, latent, sensible_heat_ratio;\n"
            "} rm_psychro_coil_loads;\n\n"
        )
    ]
    rs.append("""use ricemath_psychro::comfort::{self, HumidexBand};
use ricemath_psychro::process;

fn band_code(b: HumidexBand) -> i32 {
    match b {
        HumidexBand::Under20 => 0,
        HumidexBand::From20To29 => 1,
        HumidexBand::From30To39 => 2,
        HumidexBand::From40To45 => 3,
        _ => 4,
    }
}

/// Mixing result; `fog` is 1 or 0.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmMixResult {
    /// Field `dry_air_flow` (units in the C header).
    pub dry_air_flow: f64,
    /// Field `t_dry_bulb` (units in the C header).
    pub t_dry_bulb: f64,
    /// Field `hum_ratio` (units in the C header).
    pub hum_ratio: f64,
    /// Field `enthalpy` (units in the C header).
    pub enthalpy: f64,
    /// Field `rel_hum` (units in the C header).
    pub rel_hum: f64,
    /// Field `fog` (units in the C header).
    pub fog: i32,
}

/// State after a process step.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmProcessState {
    /// Field `t_dry_bulb` (units in the C header).
    pub t_dry_bulb: f64,
    /// Field `hum_ratio` (units in the C header).
    pub hum_ratio: f64,
    /// Field `enthalpy` (units in the C header).
    pub enthalpy: f64,
    /// Field `rel_hum` (units in the C header).
    pub rel_hum: f64,
}

/// Coil loads.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct RmCoilLoads {
    /// Field `condensate_flow` (units in the C header).
    pub condensate_flow: f64,
    /// Field `total` (units in the C header).
    pub total: f64,
    /// Field `sensible` (units in the C header).
    pub sensible: f64,
    /// Field `latent` (units in the C header).
    pub latent: f64,
    /// Field `sensible_heat_ratio` (units in the C header).
    pub sensible_heat_ratio: f64,
}

""")
    for prec in ("f64", "f32"):
        suf = "" if prec == "f64" else "_f32"
        mod = "comfort" if prec == "f64" else "comfort::single"
        for name, args, doc in COMFORT:
            sym = f"rm_psychro_{name}{suf}"
            rs.append(rust_fn(sym, f"{mod}::{name}", args, (prec, prec, "v", doc)))
            hd.append(c_decl(sym, args, T[prec], T[prec], doc))
        sym = f"rm_psychro_heat_index_in_fitted_range{suf}"
        a = ["t_f", "rel_hum"]
        params = ", ".join(f"{x}: {prec}" for x in a)
        rs.append(f"""/// Writes 1 when the point is inside the fitted range, else 0.
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {sym}({params}, out: *mut i32) -> i32 {{
    if out.is_null() {{
        return 5;
    }}
    // SAFETY: checked non-null; the caller guarantees alignment and writable storage.
    unsafe {{ out.write(i32::from({mod}::heat_index_in_fitted_range(t_f, rel_hum))) }};
    0
}}

""")
        hd.append(
            c_decl(
                sym,
                a,
                T[prec],
                "int32_t",
                "1 inside the fitted range (t_f degF), else 0; NaN gives 0.",
            )
        )
        sym = f"rm_psychro_humidex_band{suf}"
        rs.append(f"""/// Writes the humidex band code 0 to 4. NaN gives 0.
///
/// # Safety
/// `out` must be null or aligned and writable for one value.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn {sym}(h: {prec}, out: *mut i32) -> i32 {{
    if out.is_null() {{
        return 5;
    }}
    // SAFETY: checked non-null; the caller guarantees alignment and writable storage.
    unsafe {{ out.write(band_code({mod}::humidex_band(h))) }};
    0
}}

""")
        hd.append(c_decl(sym, ["h"], T[prec], "int32_t", "Humidex band code 0 to 4."))
    for system, mod in (("si", "process"), ("ip", "process::ip")):
        for name, args, kind, doc in PROCESS:
            sym = f"rm_psychro_{name}_{system}"
            path = f"{mod}::{name}"
            if kind == "real":
                rs.append(rust_fn(sym, path, args, ("f64", "f64", "v", doc)))
                hd.append(c_decl(sym, args, "double", "double", doc))
            else:
                sname, cname, fields, extra = STRUCTS[kind]
                body = sname + " { " + ", ".join(f"{f}: v.{f}" for f in fields)
                if extra:
                    body += f", {extra}: i32::from(v.{extra})"
                body += " }"
                rs.append(rust_fn(sym, path, args, ("f64", sname, body, doc)))
                hd.append(c_decl(sym, args, "double", cname, doc))
    hd.append("#ifdef __cplusplus\n}\n#endif\n#endif\n")
    return "".join(rs), "".join(hd)


def main() -> None:
    """Write or check the generated files."""
    rs, hd = build()
    files = {
        ROOT / "capi/generated/comfort.rs": rs,
        ROOT / "capi/generated/ricemath_psychro_comfort.h": hd,
    }
    for p, text in files.items():
        if "--check" in sys.argv:
            if not p.exists() or p.read_text() != text:
                print(f"{p}: out of date", file=sys.stderr)
                sys.exit(1)
        else:
            p.write_text(text)


main()
