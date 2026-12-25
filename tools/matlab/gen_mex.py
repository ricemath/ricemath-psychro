"""Generate the MATLAB/Octave MEX gateway table and wrappers from the C header.

python3 -I tools/matlab/gen_mex.py            write matlab/generated/
python3 -I tools/matlab/gen_mex.py --check    fail with a diff when a file is stale
python3 -I tools/matlab/gen_mex.py --list     print the bound export names
"""

from __future__ import annotations

import difflib
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import comfort_header  # pyright: ignore[reportMissingImports]

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi" / "generated" / "ricemath_psychro.h"
OUT = ROOT / "matlab" / "generated"
PKG = "+ricemath/+psychro"
COPYRIGHT = "Copyright (c) 2026 Kevin J. Rice"
SKIP = {"error_kind", "error_kind_name", "version"}
PROTO = re.compile(r"^(?:int32_t) rm_psychro_(\w+)\((.*)\);$")
ITEM = re.compile(r"^(Input|Output) (\w+): (.*)$")
UNIT = re.compile(r"^(.*?); unit (\S+?)\.(?: |$)")
LINE_MAX = 96


class Export:
    """One C export: name, input names, output names, precision and its help."""

    def __init__(self, name: str, params: str, doc: list[str]) -> None:
        """Parse the parameter list of one export."""
        self.name = name
        self.f32 = name.endswith("_f32")
        self.ctype = "float" if self.f32 else "double"
        self.ins = []
        self.outs = []
        for param in params.split(","):
            words = param.replace("*", " * ").split()
            if "*" in words:
                self.outs.append(words[-1][len("out_") :])
            else:
                self.ins.append(words[-1])
        self.struct = None
        self.field_types = []
        self.otype = self.ctype
        self.title = doc[0] if doc else name
        self.items = {"Input": {}, "Output": {}}
        for line in doc:
            match = ITEM.match(line)
            if match:
                kind, key, text = match.groups()
                key = key[len("out_") :] if kind == "Output" else key
                self.items[kind][key] = text


def parse(text: str) -> list[Export]:
    """Return the exports of the header, in header order."""
    exports = []
    doc = []
    in_doc = False
    for line in text.splitlines():
        if line == "/*":
            in_doc, doc = True, []
        elif line == " */":
            in_doc = False
        elif in_doc:
            doc.append(line[3:])
        else:
            match = PROTO.match(line)
            if (match and match.group(1) not in SKIP and "(void)" not in line
                    and not match.group(1).endswith("_batch")):
                exports.append(Export(match.group(1), match.group(2), doc))
            doc = []
    return exports


def comfort_exports() -> list[Export]:
    """Return the comfort and air process exports of capi/generated/ricemath_psychro_comfort.h."""
    exports = []
    for rec in comfort_header.parse():
        exp = Export(rec["short"], ", ".join(f"double {n}" for n in rec["ins"]),
                     [rec["desc"][:1].upper() + rec["desc"][1:]])
        exp.outs = [field for _type, field in rec["outs"]]
        exp.struct = rec["struct"]
        exp.otype = rec["out_type"]
        exp.field_types = [ftype for ftype, _field in rec["outs"]]
        exports.append(exp)
    return exports


def clip(text: str) -> str:
    """Cut a line to the line length of the MATLAB style."""
    return text if len(text) <= LINE_MAX else text[: LINE_MAX - 3] + "..."


def describe(text: str) -> tuple[str, str]:
    """Split an item text into description and unit."""
    match = UNIT.match(text)
    return (match.group(1), match.group(2)) if match else (text.split(". ", maxsplit=1)[0], "1")


def wrapper(exp: Export) -> str:
    """Return the text of one MATLAB wrapper."""
    args = ", ".join(exp.ins)
    outs = "result" if len(exp.outs) > 1 else exp.outs[0]
    prec = "single" if exp.f32 else "double"
    lines = [f"function [{outs}, err] = {exp.name}({args})"]
    lines.append(clip(f"% {exp.name.upper()}  {exp.title}"))
    lines += ["%", clip(f"%   {outs} = ricemath.psychro.{exp.name}({args})"),
        clip(f"%   [{outs}, err] = ricemath.psychro.{exp.name}({args})"),
        "%",
        "%   Inputs",
    ]
    for key in exp.ins:
        text, unit = describe(exp.items["Input"].get(key, key))
        lines.append(clip(f"%     {key} [{unit}]: {text}"))
    lines += ["%", "%   Outputs"]
    if len(exp.outs) > 1:
        lines.append("%     result: struct with the fields below, each the shape of the input")
    for key in exp.outs:
        text, unit = describe(exp.items["Output"].get(key, key))
        lines.append(clip(f"%     {key} [{unit}]: {text}"))
    lines += [
        "%",
        f"%   Real arrays are broadcast; inputs and outputs are {prec}.",
        "%   Errors: ricemath:psychro:out_of_range, inconsistent_inputs, no_convergence,",
        "%   non_finite (the C status of the call, with the detail text). With two outputs the",
        "%   call never throws for a C status: the result is [] and err is a struct.",
        "%",
        f"%   {COPYRIGHT}",
        "if nargout > 1",
        f"  [{outs}, err] = ricemath_psychro_call('{exp.name}'"
        + "".join(f", {k}" for k in exp.ins)
        + ");",
        "else",
        f"  {outs} = ricemath_psychro_call('{exp.name}'"
        + "".join(f", {k}" for k in exp.ins)
        + ");",
        "end",
        "end",
    ]
    return "\n".join(lines[:1] + ["    " + text for text in lines[1:]]) + "\n"


def version_wrapper() -> str:
    """Return the text of the version wrapper."""
    return (
        "function v = version()\n"
        "    % VERSION  Version text of the ricemath psychro C library.\n"
        "    %\n"
        "    %   v = ricemath.psychro.version()\n"
        "    %\n"
        f"    %   {COPYRIGHT}\n"
        "    v = ricemath_psychro_mex('version');\n"
        "end\n"
    )


def table(exports: list[Export]) -> str:
    """Return the C header with the gateway table."""
    max_in = max(len(e.ins) for e in exports)
    max_out = max(len(e.outs) for e in exports)
    out = [
        "/* Generated by python3 -I tools/matlab/gen_mex.py. Do not edit by hand. */",
        "#ifndef RICEMATH_PSYCHRO_MEX_TABLE_H",
        "#define RICEMATH_PSYCHRO_MEX_TABLE_H",
        "",
        "#include <stdint.h>",
        "",
        f"enum {{ RM_MAX_IN = {max_in}, RM_MAX_OUT = {max_out} }};",
        "",
        "typedef int32_t (*rm_call_fn)(const double *in, double *out);",
        "",
        "typedef struct {",
        "    const char *name;",
        "    int nin;",
        "    int nout;",
        "    int single;",
        "    rm_call_fn call;",
        "    const char *const *outs;",
        "} rm_entry;",
        "",
    ]
    for e in exports:
        n = e.name
        names = ", ".join(f'"{o}"' for o in e.outs)
        out.append(f"static const char *const rm_outs_{n}[] = {{{names}}};")
        out += [f"static int32_t rm_call_{n}(const double *in, double *out)", "{"]
        zeros = ", ".join(["0"] * len(e.outs))
        cast = "(float)" if e.f32 else ""
        args = [f"{cast}in[{i}]" for i in range(len(e.ins))]
        if e.struct:
            out.append(f"    {e.struct} o = {{0}};")
            args.append("&o")
            refs = [f"o.{f}" for f in e.outs]
        elif e.otype == "int32_t":
            out.append("    int32_t o = 0;")
            args.append("&o")
            refs = ["o"]
        else:
            out.append(f"    {e.ctype} o[{len(e.outs)}] = {{{zeros}}};")
            args += [f"&o[{i}]" for i in range(len(e.outs))]
            refs = [f"o[{i}]" for i in range(len(e.outs))]
        out.append(f"    const int32_t st = rm_psychro_{n}({', '.join(args)});")
        out.append("    if (st == 0) {")
        for i, ref in enumerate(refs):
            widen = (e.field_types[i] != "double" if e.struct
                     else e.f32 or e.otype == "int32_t")
            conv = "(double)" if widen else ""
            out.append(f"        out[{i}] = {conv}{ref};")
        out += ["    }", "    return st;", "}", ""]
    out.append("static const rm_entry rm_table[] = {")
    for e in exports:
        n = e.name
        out.append(
            f'    {{"{n}", {len(e.ins)}, {len(e.outs)}, {int(e.f32)}, rm_call_{n}, rm_outs_{n}}},'
        )
    out += ["};", "", "#endif", ""]
    return "\n".join(out)


def generate() -> tuple[list[Export], dict[Path, str]]:
    """Return the exports and the text of every generated file."""
    exports = parse(HEADER.read_text(encoding="utf-8")) + comfort_exports()
    files = {
        OUT / "ricemath_psychro_mex_table.h": table(exports),
        OUT / "miss_hit.cfg": "enable: false\n",
        OUT / PKG / "version.m": version_wrapper(),
    }
    for exp in exports:
        files[OUT / PKG / f"{exp.name}.m"] = wrapper(exp)
    return exports, files


def check(files: dict[Path, str]) -> int:
    """Print a diff for every changed or stale file; return 1 if any."""
    bad = 0
    for path, want in sorted(files.items()):
        have = path.read_text(encoding="utf-8") if path.exists() else ""
        if have != want:
            bad += 1
            diff = difflib.unified_diff(
                have.splitlines(keepends=True),
                want.splitlines(keepends=True),
                f"disk/{path.name}",
                f"gen/{path.name}",
            )
            sys.stdout.write("".join(diff) or f"missing file {path}\n")
    wrappers = OUT / PKG
    if wrappers.is_dir():
        for path in sorted(wrappers.glob("*.m")):
            if path not in files:
                bad += 1
                print(f"stale file {path.relative_to(ROOT)}")
    if bad:
        print(f"{bad} generated file(s) differ; run python3 -I tools/matlab/gen_mex.py")
    return 1 if bad else 0


def main(argv: list[str]) -> int:
    """Run the command line."""
    exports, files = generate()
    if argv == ["--list"]:
        print("\n".join(e.name for e in exports))
        return 0
    if argv == ["--check"]:
        return check(files)
    if argv:
        print(__doc__)
        return 2
    wrappers = OUT / PKG
    wrappers.mkdir(parents=True, exist_ok=True)
    for path in wrappers.glob("*.m"):
        if path not in files:
            path.unlink()
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
