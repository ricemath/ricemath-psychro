"""Write the C# binding source and the function section of the C# README.

Writes csharp/src/Psychro.g.cs from capi/generated/ricemath_psychro.h, and the function
section of csharp/README.md. Run from the repository root: python3 -I csharp/gen_csharp.py
"""

import importlib.util
import re
from pathlib import Path
from typing import Any

Funcs = dict[str, dict[str, Any]]

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "csharp/src/Psychro.g.cs"
README = ROOT / "csharp/README.md"
SKIP = {"rm_psychro_error_kind", "rm_psychro_error_kind_name", "rm_psychro_version"}
PREFIX = "rm_psychro_"

_spec = importlib.util.spec_from_file_location("gen_java", ROOT / "java/gen_java.py")
assert _spec is not None
assert _spec.loader is not None
_java = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_java)
esc, parse, plain_words = _java.esc, _java.parse, _java.plain_words


def pascal(s: str) -> str:
    """Return the PascalCase form of a snake_case name."""
    return "".join(x[:1].upper() + x[1:] for x in s.split("_"))


def camel(s: str) -> str:
    """Return the camelCase form of a snake_case name."""
    p = pascal(s)
    return p[:1].lower() + p[1:]


def native_decls(funcs: Funcs) -> list[str]:
    """Return the lines of the native import class."""
    out = ["internal static partial class Native\n{\n"]
    for name in sorted(funcs):
        if name in SKIP:
            continue
        f = funcs[name]
        t = "float" if name.endswith("_f32") else "double"
        ps = [f"{t} {camel(a)}" for a in f["args"]]
        ps += [f"out {t} o{k}" for k in range(len(f["outn"]))]
        out.append(f'    [LibraryImport(Library, EntryPoint = "{name}")] '
                   f"internal static partial int {pascal(name[len(PREFIX):])}({', '.join(ps)});\n")
    out.append("}\n\n")
    return out


UNCERTAIN = ROOT / "capi/generated/ricemath_psychro_uncertain.h"


def propagate_names() -> set[str]:
    """Names of the base C functions that have a _propagate form (double precision)."""
    found = re.findall(r"rm_psychro_(\w+?)_propagate\(", UNCERTAIN.read_text())
    return {PREFIX + n for n in found if not n.endswith("_f32")}


def propagate_decls(base: list[str], have: set[str]) -> list[str]:
    """Return the native import lines of the propagate functions."""
    sig = ("ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, "
           "ReadOnlySpan<double> corr, Span<double> outValue, Span<double> outStdDev, "
           "Span<int> outNote, Span<double> outGrad);\n")
    return [f'    [LibraryImport(Library, EntryPoint = "{name}_propagate")] '
            f"internal static partial int {pascal(name[len(PREFIX):])}Propagate({sig}"
            for name in base if name in have]


def measured_records(funcs: Funcs, base: list[str], have: set[str]) -> list[str]:
    """Return the lines of the measured record types."""
    out: list[str] = []
    seen = set()
    for name in base:
        rb = re.sub(r"_(si|ip)$", "", name[len(PREFIX):])
        f = funcs[name]
        if name in have and len(f["outn"]) > 1 and rb not in seen:
            seen.add(rb)
            desc = esc(f["desc"].rstrip("."))
            out.append(f"/// <summary>Propagated outputs of {desc}.</summary>\n")
            out.extend(
                f'/// <param name="{pascal(o[4:])}">{esc(f["outs"][o][0])}</param>\n'
                for o in f["outn"]
            )
            comps = ", ".join(f"MeasuredResult {pascal(o[4:])}" for o in f["outn"])
            allw = ", ".join(pascal(o[4:]) for o in f["outn"])
            out.append(f"public readonly record struct {pascal(rb)}Measured({comps})\n{{\n"
                       "    /// <summary>Gets the near_limit warnings of all outputs.</summary>\n"
                       "    public IReadOnlyList<string> Warnings => "
                       f"new MeasuredResult[] {{ {allw} }}"
                       ".SelectMany(r => r.Warnings).ToArray();\n}\n\n")
    return out


def measured_methods(funcs: Funcs, base: list[str], have: set[str]) -> list[str]:
    """Return the lines of the measured methods."""
    out: list[str] = []
    for name in base:
        if name not in have:
            continue
        f = funcs[name]
        short = name[len(PREFIX):]
        rb = re.sub(r"_(si|ip)$", "", short)
        n = len(f["outn"])
        rtype = pascal(rb) + "Measured" if n > 1 else "MeasuredResult"
        ps = [camel(a) for a in f["args"]]
        mn = pascal(short)
        ins = ", ".join(f'"{a}"' for a in f["args"])
        outs = ", ".join(f'"{o[4:]}"' for o in f["outn"])
        picks = ", ".join(f"r[{k}]" for k in range(n))
        ret = f"new {rtype}({picks})" if n > 1 else "r[0]"
        pdoc = " ".join(
            f'<param name="{p}">Measured input in the plain unit.</param>' for p in ps
        )
        desc = esc(f["desc"])
        out.append(
            f"    /// <summary>{desc} Propagates the standard deviations of the inputs."
            f"</summary> {pdoc} "
            "<returns>The propagated result with gradient and warnings.</returns> "
            '<exception cref="PsychroException">'
            "The C library rejects an input or a standard deviation.</exception>\n")
        out.append(
            f"    public static {rtype} {mn}({', '.join('Measured ' + p for p in ps)}) =>\n"
            f"        {mn}Propagate([{', '.join(p + '.Value' for p in ps)}], "
            f"[{', '.join(p + '.StdDev' for p in ps)}]);\n\n")
        out.append(
            f"    /// <summary>{desc} Propagates arrays with an optional correlation matrix."
            "</summary> "
            '<param name="value">Nominal inputs in the plain order.</param> '
            '<param name="stdDev">Standard deviations in the units of the inputs.</param> '
            '<param name="correlation">Row-major correlation matrix of n by n numbers, '
            "or empty for independent inputs.</param> "
            "<returns>The propagated result with gradient and warnings.</returns> "
            '<exception cref="PsychroException">'
            "An array, an input or a standard deviation is not valid.</exception>\n")
        out.append(
            f"    public static {rtype} {mn}Propagate(ReadOnlySpan<double> value, "
            "ReadOnlySpan<double> stdDev, "
            "ReadOnlySpan<double> correlation = default)\n    {\n"
            f'        MeasuredResult[] r = Propagation.Call(Native.{mn}Propagate, "{short}", '
            f"value, stdDev, correlation, [{ins}], [{outs}]);\n"
            f"        return {ret};\n    }}\n\n")
    return out


def result_records(funcs: Funcs, base: list[str]) -> list[str]:
    """Return the lines of the result record types."""
    out: list[str] = []
    records = {}
    for name in base:
        f = funcs[name]
        if len(f["outn"]) > 1:
            records[re.sub(r"_(si|ip)$", "", name[len(PREFIX):])] = f
    for rb, f in sorted(records.items()):
        for suffix, t, prec in (("", "double", "f64"), ("32", "float", "f32")):
            desc = esc(f["desc"].rstrip("."))
            out.append(f"/// <summary>Result of {desc} ({prec}).</summary>\n")
            out.extend(
                f'/// <param name="{pascal(o[4:])}">{esc(f["outs"][o][0])}</param>\n'
                for o in f["outn"]
            )
            comps = ", ".join(f"{t} {pascal(o[4:])}" for o in f["outn"])
            out.append(f"public readonly record struct {pascal(rb)}Result{suffix}({comps});\n\n")
    return out


def method(name: str, cname: str, prec: str, f: dict[str, Any]) -> list[str]:
    """Return the lines of one method."""
    short = name[len(PREFIX):]
    rb = re.sub(r"_(si|ip)$", "", short)
    t = "double" if prec == "f64" else "float"
    n = len(f["outn"])
    rtype = pascal(rb) + "Result" + ("" if prec == "f64" else "32") if n > 1 else t
    ps = [camel(a) for a in f["args"]]
    ds = " ".join(
        f'<param name="{p}">{esc(f["ins"].get(a, (a, "?"))[0])}, '
        f'in {esc(f["ins"].get(a, (a, "?"))[1])}.</param>'
        for a, p in zip(f["args"], ps, strict=True)
    )
    if n > 1:
        ret = "The properties as a record."
    else:
        d = f["outs"][f["outn"][0]]
        ret = f"{esc(d[0])}, in {esc(d[1])}."
    out = [(f"    /// <summary>{esc(f['desc'])} Precision {prec}.</summary> {ds} "
            f"<returns>{ret}</returns> "
            '<exception cref="PsychroException">The C library rejects an input.'
            "</exception>\n")]
    call = ", ".join(ps + [f"out {t} o{k}" for k in range(n)])
    names = ", ".join(f'"{a}"' for a in f["args"])
    val = f"new {rtype}({', '.join(f'o{k}' for k in range(n))})" if n > 1 else "o0"
    out.append(
        f"    public static {rtype} {pascal(short)}({', '.join(f'{t} {p}' for p in ps)}) {{ "
        f"int code = Native.{pascal(cname[len(PREFIX):])}({call}); "
        f"return code == 0 ? {val} : "
        f'throw PsychroException.FromCode("{short}", code, [{names}]); }}\n')
    return out


def write_source(funcs: Funcs, base: list[str]) -> None:
    """Write the C# source file."""
    have = propagate_names()
    o = [("// Generated by csharp/gen_csharp.py from capi/generated/ricemath_psychro.h. "
          "Do not edit by hand.\n"),
         ("using System;\nusing System.Collections.Generic;\nusing System.Linq;\n"
          "using System.Runtime.InteropServices;\n\nnamespace RiceMath.Psychro;\n\n")]
    o += native_decls(funcs)[:-1] + propagate_decls(base, have) + ["}\n\n"]
    o += measured_records(funcs, base, have)
    o += result_records(funcs, base)
    o.append("/// <summary>Psychrometric functions of air and water vapour, "
             "called through the C library.</summary>\n")
    o.append("/// <remarks>Every method has a <c>double</c> form. Where the C library has a "
             "single-precision form, a method with <c>float</c> arguments has the same name. "
             "A call with only <c>int</c> arguments picks the "
             "<c>float</c> form, so write <c>1.0</c> for a double. A bad input throws "
             '<see cref="PsychroException"/>. '
             "The methods are safe to call from several threads.</remarks>\n")
    o.append("public static partial class Psychro\n{\n")
    o.append("    /// <summary>Gets the version text of the C library.</summary>\n")
    o.append("    /// <returns>The version.</returns>\n")
    o.append("    public static string Version() => "
             "Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;\n\n")
    for name in base:
        f = funcs[name]
        for prec in ("f64", "f32"):
            cname = name if prec == "f64" else name + "_f32"
            if cname in funcs:
                o += method(name, cname, prec, f)
    o += measured_methods(funcs, base, have)
    o.append("}\n")
    OUT.write_text("".join(o).replace("\n\n}\n", "\n}\n"))


def unit_text(units: list[str], names: list[str]) -> str:
    """Return the unit text of a group of functions."""
    if len(set(units)) == 1:
        return units[0]
    return " or ".join(f"{x} ({n[-2:].upper()})" for x, n in zip(units, names, strict=True))


def group_md(key: str, names: list[str], funcs: Funcs, words: dict[str, str]) -> list[str]:
    """Return the README lines of one function group."""
    f = funcs[names[0]]
    md = [f"### `{pascal(key)}`\n", f"**In plain words:** {words.get(key, f['desc'])}\n"]
    calls = " and ".join(f"`{pascal(n[len(PREFIX):])}`" for n in names)
    md.append(f"**Methods:** {calls}. Each has a `float` form with the same name.\n")
    md.append("**Inputs:**\n")
    for a in f["args"]:
        d = f["ins"].get(a, (a, "?"))
        u = unit_text([funcs[n]["ins"].get(a, ("", "?"))[1] for n in names], names)
        md.append(f"- `{camel(a)}`: {d[0]}, in {u}.")
    md.append("\n**Result:**\n")
    for o in f["outn"]:
        d = f["outs"][o]
        u = unit_text([funcs[n]["outs"][o][1] for n in names], names)
        if len(f["outn"]) == 1:
            md.append(f"- {d[0]}, in {u}.")
        else:
            md.append(f"- `{pascal(o[4:])}`: {d[0]}, in {u}.")
    md.append("")
    return md


def write_readme(funcs: Funcs, base: list[str], words: dict[str, str]) -> None:
    """Write the function section of the README."""
    groups: dict[str, list[str]] = {}
    for name in base:
        groups.setdefault(re.sub(r"_(si|ip)$", "", name[len(PREFIX):]), []).append(name)
    intro = ("Each function exists in the SI form (name ends with `Si`) and in the IP form "
             "(name ends with `Ip`), except the four temperature-scale functions. "
             "SI units are degrees Celsius, pascals, kilograms and "
             "metres. IP units are degrees Fahrenheit, psi, pounds and feet.\n")
    md = ["## Functions\n", intro]
    for key, names in sorted(groups.items()):
        md += group_md(key, names, funcs, words)
    text = README.read_text()
    head, rest = text.split("\n## Functions\n", 1)
    tail = rest[rest.index("\n## Release notes"):]
    README.write_text(head + "\n" + "\n".join(md) + "\n" + tail)


def main() -> None:
    """Write the C# source and the README section."""
    funcs = parse()
    base = sorted(n for n in funcs if n not in SKIP and not n.endswith("_f32"))
    write_source(funcs, base)
    write_readme(funcs, base, plain_words())
    print(len(base), "functions")


main()
