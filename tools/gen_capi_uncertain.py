"""Generate the optional uncertainty ABI beside the unchanged plain C ABI."""

import json
from typing import TYPE_CHECKING

if TYPE_CHECKING:
    from gen_capi import Fn

FIELDS = [
    "hum_ratio",
    "t_wet_bulb",
    "t_dew_point",
    "rel_hum",
    "vap_pres",
    "moist_air_enthalpy",
    "moist_air_volume",
    "degree_of_saturation",
]


def entry(
    fn: "Fn", typ: str, ctyp: str, suffix: str, module: str
) -> tuple[list[str], list[str], list[str], str]:
    """One precision and unit variant, including replay adapters."""
    offset = "i + j" if len(fn.params) == 1 else f"i * {len(fn.params)} + j"
    n = len(fn.params)
    outputs = [o["name"] for o in fn.data["outputs"]]
    m = len(outputs)
    base = f"rm_psychro_{fn.name}_{fn.variant}{suffix}"
    mt = "RmMeasured32" if suffix else "RmMeasured"
    ot = "RmMeasuredOut32" if suffix else "RmMeasuredOut"
    cm = "rm_measured_f32" if suffix else "rm_measured"
    co = "rm_measured_out_f32" if suffix else "rm_measured_out"
    names = json.dumps(fn.params)
    rargs = ", ".join(
        [f"{p}: {mt}" for p in fn.params] + [f"out_{o}: *mut {ot}" for o in outputs]
    )
    cargs = ", ".join(
        [f"{cm} {p}" for p in fn.params] + [f"{co} *out_{o}" for o in outputs]
    )
    safety = [
        "/// Propagate measured inputs through the plain function.",
        "///",
        "/// # Safety",
        "/// Required pointers must be aligned and valid for the documented array lengths.",
        "/// Outputs must be writable; inputs readable. Optional pointers may be null.",
        "#[unsafe(no_mangle)]",
    ]
    rust = [
        *safety,
        f'pub unsafe extern "C" fn {base}_u({rargs}) -> i32 {{',
        "    if "
        + " || ".join(f"out_{o}.is_null()" for o in outputs)
        + " { return 5; }",
        "    let value = [" + ", ".join(f"{p}.value" for p in fn.params) + "];",
        "    let std_dev = [" + ", ".join(f"{p}.std_dev" for p in fn.params) + "];",
        f"    let mut v = [0.0; {m}]; let mut s = [0.0; {m}]; let mut notes = [0; {m}];",
        "    // SAFETY: local arrays have required lengths; other pointers are optional.",
        (
            f"    let status = unsafe {{ {base}_propagate(value.as_ptr(), std_dev.as_ptr(), "
            "core::ptr::null(), v.as_mut_ptr(), s.as_mut_ptr(), notes.as_mut_ptr(), "
            "core::ptr::null_mut()) };"
        ),
        "    if status != 0 { return status; }",
    ]
    for i, o in enumerate(outputs):
        rust += [
            "    // SAFETY: checked non-null above; caller guarantees aligned writable storage.",
            (
                f"    unsafe {{ out_{o}.write({ot} {{ value: v[{i}], "
                f"std_dev: s[{i}], note: notes[{i}] }}); }}"
            ),
        ]
    rust += [
        "    0",
        "}",
        "",
        *safety,
        (
            f'pub unsafe extern "C" fn {base}_propagate(value: *const {typ}, '
            f"std_dev: *const {typ}, corr: *const {typ}, out_value: *mut {typ}, "
            f"out_std_dev: *mut {typ}, out_note: *mut i32, out_grad: *mut {typ}) -> i32 {{"
        ),
        (
            "    if value.is_null() || std_dev.is_null() || out_value.is_null() || "
            "out_std_dev.is_null() || out_note.is_null() { return 5; }"
        ),
        "    // SAFETY: caller guarantees readable aligned input arrays of the documented lengths.",
        f"    let value = unsafe {{ value.cast::<[{typ}; {n}]>().read() }};",
        "    // SAFETY: same input contract for standard deviations.",
        f"    let std_dev = unsafe {{ std_dev.cast::<[{typ}; {n}]>().read() }};",
        "    let correlation = if corr.is_null() { None } else {",
        "        // SAFETY: caller supplies an aligned readable row-major n by n matrix.",
        f"        Some(unsafe {{ corr.cast::<[[{typ}; {n}]; {n}]>().read() }})",
        "    };",
        (
            f"    let result = ricemath_psychro::{module}::{fn.name}_propagate("
            "&value, &std_dev, correlation.as_ref());"
        ),
        "    let result = match result { Ok(r) => r, Err(e) => return uncertain_error_code(e, &"
        + names
        + ") };",
    ]
    if fn.name.startswith("calc_from_"):
        rust += [
            "    let fields = ["
            + ", ".join(f"result.state.{o}" for o in outputs)
            + "];",
            "    let gradient = ["
            + ", ".join(f"result.gradient[{FIELDS.index(o)}]" for o in outputs)
            + "];",
        ]
    else:
        rust += [
            "    let fields = [Ok(result.output)];",
            "    let gradient = [result.gradient];",
        ]
    rust += [
        "    for (i, (field, gradient)) in fields.into_iter().zip(gradient).enumerate() {",
        "        let (v, s, note) = uncertain_field(field, &" + names + ");",
        "        // SAFETY: caller guarantees writable output arrays of m elements.",
        "        unsafe { out_value.wrapping_add(i).write(v); }",
        "        // SAFETY: same output array contract.",
        "        unsafe { out_std_dev.wrapping_add(i).write(s); }",
        "        // SAFETY: same output array contract.",
        "        unsafe { out_note.wrapping_add(i).write(note); }",
        "        if !out_grad.is_null() {",
        "            for (j, (g, sd)) in gradient.into_iter().zip(std_dev).enumerate() {",
        "                let g = if sd == 0.0 { 0.0 } else { g };",
        "                // SAFETY: optional gradient has m by n writable elements.",
        f"                unsafe {{ out_grad.wrapping_add({offset}).write(g); }};",
        "            }",
        "        }",
        "    }",
        "    0",
        "}",
        "",
    ]
    header = [
        (
            f"/* {fn.name}: {n} inputs ({', '.join(fn.params)}); "
            f"{m} outputs ({', '.join(outputs)}). */"
        ),
        f"int32_t {base}_u({cargs});",
        (
            f"int32_t {base}_propagate(const {ctyp} *value, const {ctyp} *std_dev, "
            f"const {ctyp} *corr, {ctyp} *out_value, {ctyp} *out_std_dev, "
            f"int32_t *out_note, {ctyp} *out_grad);"
        ),
        "",
    ]
    calls = [f"in[{i}]" for i in range(n)] + [f"&out[{i}]" for i in range(m)]
    adapter = [
        f"static int32_t {base}_ur(const {cm} *in, {co} *out)",
        "{ return " + base + "_u(" + ", ".join(calls) + "); }",
    ]
    table = (
        f'{{"{fn.name}", "{fn.variant}", "{typ}", {n}, {m}, '
        + (
            f"{base}_ur, {base}_propagate, 0, 0"
            if not suffix
            else f"0, 0, {base}_ur, {base}_propagate"
        )
        + ", {"
        + ", ".join(f'"{o}"' for o in outputs)
        + "}},"
    )
    return rust, header, adapter, table


def build(functions: list["Fn"], note: str) -> dict[str, str]:
    """Generate separate files; never alter the plain header."""
    rust = [f"// {note}", ""]
    header = [
        f"/* {note} */",
        "#ifndef RICEMATH_PSYCHRO_UNCERTAIN_H",
        "#define RICEMATH_PSYCHRO_UNCERTAIN_H",
        '#include "ricemath_psychro.h"',
        "/* These shared layouts are frozen across ricemath libraries. */",
    ]
    for suffix, ct in (("", "double"), ("_f32", "float")):
        for out in (False, True):
            name = "rm_measured" + ("_out" if out else "") + suffix
            guard = name.upper() + "_DEFINED"
            header += [
                f"#ifndef {guard}",
                f"#define {guard}",
                f"typedef struct {{ {ct} value, std_dev;"
                + (" int32_t note;" if out else "")
                + f" }} {name};",
                "#endif",
            ]
    header += [
        "#ifdef __cplusplus",
        'extern "C" {',
        "#endif",
        "/* Read every output note even when status is 0: warnings are not errors.",
        " * note = kind + 256 * (input position + 1); kind 1 near_limit, 2 unavailable.",
        " * Kind alone denotes a seam without a named input. Unavailable fields hold NaN.",
        " * Errors: existing kinds unchanged; 6 bad_std_dev, 7 bad_correlation, 8 unavailable.",
        " * Errors write nothing. All pointers required except corr and out_grad.",
        " * Propagate arrays: n inputs, n*n row-major correlations (NULL = independent),",
        " * m outputs, m*n row-major gradients (NULL allowed). Exact-input gradients are 0.",
        " * Pointers must be aligned and valid for those lengths; output arrays writable.",
        " * Output order follows the plain C function. std_dev uses the input unit",
        " * (a temperature difference). Independent calls are thread safe. Strings are static. */",
        "const char *rm_psychro_note_text(int32_t note);",
    ]
    adapters, table = [], []
    for fn in functions:
        for kind in (
            ("f64", "double", "", fn.variant),
            ("f32", "float", "_f32", fn.variant + "32"),
        ):
            r, h, a, t = entry(fn, *kind)
            rust += r
            header += h
            adapters += a
            table.append(t)
    header += ["#ifdef __cplusplus", "}", "#endif", "#endif", ""]
    replay = [
        f"/* {note} */",
        '#include "ricemath_psychro_uncertain.h"',
        *adapters,
        "struct rm_uncertain_entry {",
        "const char *name, *unit, *precision; int n, m;",
        "int32_t (*u)(const rm_measured *, rm_measured_out *);",
        (
            "int32_t (*p)(const double *, const double *, const double *, "
            "double *, double *, int32_t *, double *);"
        ),
        "int32_t (*u32)(const rm_measured_f32 *, rm_measured_out_f32 *);",
        (
            "int32_t (*p32)(const float *, const float *, const float *, "
            "float *, float *, int32_t *, float *);"
        ),
        "const char *outputs[7];",
        "};",
        "static const struct rm_uncertain_entry rm_uncertain_table[] = {",
        *table,
        "};",
        "",
    ]
    return {
        "capi/generated/uncertain.rs": "\n".join(rust),
        "capi/generated/ricemath_psychro_uncertain.h": "\n".join(header),
        "capi/generated/uncertain_table.h": "\n".join(replay),
    }
