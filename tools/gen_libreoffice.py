# Copyright (c) 2026 ricemath contributors
"""Write the LibreOffice Calc add-in sources from the Excel function list and the C header.

Inputs: excel/generated/functions.json (names, descriptions, parameters) and
capi/generated/ricemath_psychro.h (the C symbols). Outputs, under libreoffice/:
XAddIn.idl, addin.xcu, generated/psychro_table.py, generated/psychro_methods.py, and the function
list inside README.md (between the two marker lines). `--check` fails when a file differs.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path
from xml.sax.saxutils import escape, quoteattr

ROOT = Path(__file__).resolve().parent.parent
FUNCTIONS = ROOT / "excel" / "generated" / "functions.json"
HEADER = ROOT / "capi" / "generated" / "ricemath_psychro.h"
OUT = ROOT / "libreoffice"
MAX_FUNCTIONS = 50
IDENT = "com.ricemath.psychro.AddIn"
LIST_START = "<!-- functions:start (written by tools/gen_libreoffice.py) -->"
LIST_END = "<!-- functions:end -->"
PROTOTYPE = re.compile(r"int32_t\s+(rm_psychro_(\w+?)_ip)\s*\(([^)]*)\)\s*;")


def camel(snake: str) -> str:
    """Return lowerCamelCase of a snake_case name."""
    head, *tail = snake.split("_")
    return head + "".join(word.capitalize() for word in tail)


def header_symbols() -> dict[str, tuple[str, list[str], list[str]]]:
    """Map function id (lower case) to (symbol, input names, output names) for the IP f64 API."""
    found = {}
    for symbol, fid, args in PROTOTYPE.findall(HEADER.read_text(encoding="utf-8")):
        names = [a.strip().split()[-1].lstrip("*") for a in args.split(",")]
        ins = [n for n in names if not n.startswith("out_")]
        outs = [n[4:] for n in names if n.startswith("out_")]
        found[fid] = (symbol, ins, outs)
    return found


def classify() -> tuple[list[dict], dict[str, str]]:
    """Return the offered functions and a map of each function not offered to its reason."""
    symbols = header_symbols()
    offered, skipped = [], {}
    for fn in json.loads(FUNCTIONS.read_text(encoding="utf-8"))["functions"]:
        fid = fn["id"]
        low = fid.lower()
        if fid.endswith("_U"):
            skipped[fid] = ("uncertainty variant: it returns a value with an uncertainty, "
                            "not one cell")
        elif fid.startswith(("SI32_", "IP32_")):
            skipped[fid] = "single precision (f32) variant: Calc works in double precision"
        elif fid.startswith("SI_"):
            skipped[fid] = ("SI unit variant: the extension offers the IP functions only "
                            f"(limit of {MAX_FUNCTIONS} functions)")
        elif low not in symbols:
            skipped[fid] = "no IP symbol with this name in the C header"
        elif [p["name"] for p in fn["parameters"]] != symbols[low][1]:
            skipped[fid] = "parameters of the list differ from the C header"
        elif len(offered) >= MAX_FUNCTIONS:
            skipped[fid] = f"limit of {MAX_FUNCTIONS} functions"
        else:
            sym, ins, outs = symbols[low]
            offered.append({"id": low, "method": camel(low), "symbol": sym, "inputs": ins,
                            "outputs": outs, "description": fn["description"],
                            "parameters": fn["parameters"]})
    return offered, skipped


def display(fn: dict) -> str:
    """Return the name that a person types in Calc."""
    return "PSYCHRO_" + fn["id"].upper()


def idl(offered: list[dict]) -> str:
    """Return the IDL text."""
    lines = ["module com { module ricemath { module psychro {", "  interface XPsychro {"]
    for fn in offered:
        args = ", ".join(f"[in] any {camel(p)}" for p in fn["inputs"])
        lines.append(f"    sequence< sequence< any > > {fn['method']}( {args} );")
    lines += ["  };", "}; }; };", ""]
    return "\n".join(lines)


def xcu(offered: list[dict]) -> str:
    """Return the configuration data."""
    out = ['<?xml version="1.0" encoding="UTF-8"?>',
           ('<oor:component-data xmlns:oor="http://openoffice.org/2001/registry"'
            ' xmlns:xs="http://www.w3.org/2001/XMLSchema" oor:name="CalcAddIns"'
            ' oor:package="org.openoffice.Office">'),
           ' <node oor:name="AddInInfo">',
           f'  <node oor:name="{IDENT}" oor:op="replace">',
           '   <node oor:name="AddInFunctions">']
    for fn in offered:
        name = display(fn)
        out += [f'    <node oor:name={quoteattr(fn["method"])} oor:op="replace">',
                ('     <prop oor:name="DisplayName" oor:type="xs:string">'
                f'<value xml:lang="en">{name}</value></prop>'),
                ('     <prop oor:name="Description" oor:type="xs:string">'
                f'<value xml:lang="en">{escape(fn["description"])}</value></prop>'),
                '     <prop oor:name="Category" oor:type="xs:string"><value>Add-In</value></prop>',
                ('     <prop oor:name="CompatibilityName" oor:type="xs:string">'
                f'<value xml:lang="en">{name}</value></prop>'),
                '     <node oor:name="Parameters">']
        for p in fn["parameters"]:
            out += [f'      <node oor:name={quoteattr(camel(p["name"]))} oor:op="replace">',
                    ('       <prop oor:name="DisplayName" oor:type="xs:string">'
                    f'<value xml:lang="en">{p["name"]}</value></prop>'),
                    ('       <prop oor:name="Description" oor:type="xs:string">'
                    f'<value xml:lang="en">{escape(p["description"])}</value></prop>'),
                    "      </node>"]
        out += ["     </node>", "    </node>"]
    out += ["   </node>", "  </node>", " </node>", "</oor:component-data>", ""]
    return "\n".join(out)


def table(offered: list[dict], skipped: dict[str, str]) -> str:
    """Return the Python table module."""
    funcs = {fn["id"]: {"symbol": fn["symbol"], "inputs": fn["inputs"], "outputs": fn["outputs"],
                        "method": fn["method"]} for fn in offered}
    return ('"""Generated by tools/gen_libreoffice.py. Do not edit by hand."""\n\n'
            f"FUNCTIONS = {json.dumps(funcs, indent=1)}\n\n"
            f"SKIPPED = {json.dumps(skipped, indent=1)}\n")


def methods(offered: list[dict]) -> str:
    """Return the Python mixin: one method for each IDL method, made from a table."""
    rows = "".join(f"    ({fn['method']!r}, {fn['id']!r}),\n" for fn in offered)
    return (
        '"""Generated by tools/gen_libreoffice.py. Do not edit by hand."""\n'
        "import bridge\n\n"
        f"METHODS = (\n{rows})\n\n\n"
        "def _make(function_id):\n"
        "    def method(self, *args):\n"
        "        return bridge.call(function_id, args)\n\n"
        "    return method\n\n\n"
        "class Methods:\n"
        '    """One method for each method of XPsychro."""\n\n\n'
        "for _name, _id in METHODS:\n"
        "    setattr(Methods, _name, _make(_id))\n"
    )


def readme_list(offered: list[dict], skipped: dict[str, str]) -> str:
    """Return the function list for the page."""
    rows = ["| Function | Arguments | Result |", "|---|---|---|"]
    for fn in offered:
        res = ", ".join(fn["outputs"]) if len(fn["outputs"]) > 1 else fn["outputs"][0]
        kind = "one row of cells: " if len(fn["outputs"]) > 1 else ""
        rows.append(f"| `{display(fn)}` | {', '.join(fn['inputs'])} | {kind}{res} |")
    reasons: dict[str, list[str]] = {}
    for fid, why in skipped.items():
        reasons.setdefault(why, []).append(fid)
    rows += ["", "Functions of the Excel list that this extension does not offer:", ""]
    for why, ids in sorted(reasons.items()):
        rows.append(f"- {len(ids)} functions ({ids[0]} and others): {why}.")
    return "\n".join(rows)


def render() -> dict[Path, str]:
    """Return every output file with its text."""
    offered, skipped = classify()
    readme_path = OUT / "README.md"
    readme = readme_path.read_text(encoding="utf-8") if readme_path.exists() else ""
    if LIST_START in readme and LIST_END in readme:
        head, rest = readme.split(LIST_START, 1)
        tail = rest.split(LIST_END, 1)[1]
        readme = f"{head}{LIST_START}\n\n{readme_list(offered, skipped)}\n\n{LIST_END}{tail}"
    files = {OUT / "XAddIn.idl": idl(offered), OUT / "addin.xcu": xcu(offered),
             OUT / "generated" / "psychro_table.py": table(offered, skipped),
             OUT / "generated" / "psychro_methods.py": methods(offered)}
    if readme:
        files[readme_path] = readme
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them."""
    files = render()
    if "--check" in argv:
        bad = [str(p.relative_to(ROOT)) for p, t in files.items()
               if not p.exists() or p.read_text(encoding="utf-8") != t]
        if bad:
            print("gen_libreoffice: out of date: " + ", ".join(bad), file=sys.stderr)
            return 1
        return 0
    for path, text in files.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
