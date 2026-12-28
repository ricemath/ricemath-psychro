"""Write the Swift wrapper files, the list of C functions that Swift lacks and the page table.

Run from the repository root: python3 -I tools/gen_swift.py [--check]
The input is the five C headers under capi/generated/, the file swift/Sources/RiceMathPsychro/
Core.swift (written by hand), swift/README.md and docs/pages/functions.md.
With --check nothing is written and a difference is an error.
With --extract-example DIR the output of the example of swift/README.md goes to DIR/expected.txt.
"""
import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "swift/Sources/RiceMathPsychro"
CORE = SRC / "Core.swift"
EXAMPLE = ROOT / "swift/Sources/RiceMathPsychroExample/main.swift"
REPLAY = ROOT / "swift/tests/RiceMathPsychroTests/ReplayTable.swift"
TSV = ROOT / "swift/not-in-this-package.tsv"
PAGE = ROOT / "swift/README.md"
FUNCS_MD = ROOT / "docs/pages/functions.md"
HEADERS = [("Psychro", "ricemath_psychro.h"), ("Uncertain", "ricemath_psychro_uncertain.h"),
           ("Comfort", "ricemath_psychro_comfort.h"),
           ("ComfortUncertain", "ricemath_psychro_comfort_uncertain.h"),
           ("WholeTask", "ricemath_psychro_whole_task.h")]
BEGIN = "<!-- functions:begin (written by tools/gen_swift.py) -->"
END = "<!-- functions:end -->"
PREFIX = "rm_psychro_"
SUFFIXES = ("_batch_stats", "_batch", "_propagate", "_f32", "_u")
KEYWORDS = {"in", "is", "as", "func", "let", "var", "inout", "repeat", "default", "case",
            "switch", "where", "for", "if", "else", "do", "try", "self", "init", "nil", "true",
            "false", "return", "operator", "extension", "protocol", "subscript", "internal",
            "public", "private", "static", "struct", "class", "enum", "import", "throw",
            "throws", "catch", "while", "guard", "defer", "break", "continue", "super",
            "Type", "Any", "typealias", "deinit", "rethrows", "open", "get", "set"}
SCALARS = {"double": "Double", "float": "Float", "int32_t": "Int32",
           "rm_measured": "Measured", "rm_measured_f32": "MeasuredFloat"}
OUTS = {"double": "Double", "float": "Float", "int32_t": "Int32",
        "rm_measured_out": "MeasuredResult", "rm_measured_out_f32": "MeasuredResultFloat"}
OWN_STRUCTS = {"rm_measured", "rm_measured_out", "rm_measured_f32", "rm_measured_out_f32"}
CORE_NOTE = "the package keeps this call inside its own code"
MERGE_NOTE = "the package has no merge call; add the counts of two calls yourself"


@dataclass
class Fn:
    """One C function of a header."""

    sym: str
    group: str
    doc: str
    params: list[tuple[str, str]]
    flags: set[str] = field(default_factory=set)
    base: str = ""


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def camel(snake: str) -> str:
    """Return the lower camel case of a snake case name."""
    parts = snake.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def upper_camel(snake: str) -> str:
    """Return the upper camel case of a snake case name."""
    name = camel(snake)
    return name[:1].upper() + name[1:]


def split_name(core: str) -> tuple[str, set[str]]:
    """Return the base name and the form flags of a C name without its prefix."""
    flags: set[str] = set()
    while True:
        for suffix in SUFFIXES:
            if core.endswith(suffix):
                flags.add(suffix[1:])
                core = core[: -len(suffix)]
                break
        else:
            return core, flags


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return the (C type, name) pairs of a C parameter list."""
    flat = " ".join(text.split())
    if flat in ("", "void"):
        return []
    pairs = []
    for part in flat.split(","):
        match = re.match(r"(.*?)(\w+)$", part.strip())
        if match:
            pairs.append((match.group(1).replace(" *", "*").strip().replace("*", " *").strip(),
                          match.group(2)))
    return pairs


def read_header(group: str, name: str) -> list[Fn]:
    """Return the functions of one header, with the comment before each."""
    text = read(ROOT / "capi/generated" / name)
    pat = re.compile(r"(/\*(?:(?!\*/).)*\*/)?\s*(?:int32_t|const char \*)\s*(rm_psychro\w+)"
                     r"\(([^)]*)\)", re.DOTALL)
    funcs = []
    for m in pat.finditer(text):
        fn = Fn(m.group(2), group, m.group(1) or "", parse_params(m.group(3)))
        fn.base, fn.flags = split_name(fn.sym.removeprefix(PREFIX))
        funcs.append(fn)
    return funcs


def read_structs() -> dict[str, list[tuple[str, str]]]:
    """Return the fields of each result struct of the headers (not the shared layouts)."""
    structs: dict[str, list[tuple[str, str]]] = {}
    pat = re.compile(r"typedef struct \{([^}]*)\} (rm_psychro_\w+);")
    for _group, name in HEADERS:
        for body, sname in pat.findall(read(ROOT / "capi/generated" / name)):
            fields = []
            for decl in body.split(";"):
                text = " ".join(decl.split())
                if not text:
                    continue
                ctype, names = text.split(" ", 1)
                fields += [(ctype, n.strip()) for n in names.split(",")]
            structs[sname] = fields
    return structs


def kw(name: str) -> str:
    """Return a Swift identifier, in backticks when it is a keyword."""
    return f"`{name}`" if name in KEYWORDS else name


def first_line(doc: str) -> str:
    """Return the first line of text of a C comment."""
    lines = [re.sub(r"^\s*(/\*+|\*+/?)?\s*", "", ln).strip() for ln in doc.splitlines()]
    lines = [ln.removesuffix("*/").strip() for ln in lines]
    text = next((ln for ln in lines if ln), "")
    return text.replace("\\", "")


def units_of(doc: str) -> tuple[dict[str, str], dict[str, str]]:
    """Return the input units and the output units that a header comment names."""
    ins: dict[str, str] = {}
    outs: dict[str, str] = {}
    for kind, name, unit in re.findall(r"(Input|Output) (\w+): [^;\n]*; unit ([^.\n]*)\.", doc):
        (ins if kind == "Input" else outs)[name] = unit.strip()
    for name, unit in re.findall(r"\b(\w+) in ([A-Za-z][\w/]*)", doc):
        ins.setdefault(name, unit)
    return ins, outs


def in_params(fn: Fn) -> list[tuple[str, str]]:
    """Return the input parameters (no pointers) of a plain or uncertain function."""
    return [(t, n) for t, n in fn.params if "*" not in t]


def out_params(fn: Fn) -> list[tuple[str, str]]:
    """Return the output parameters (pointers) of a plain or uncertain function."""
    return [(t.removesuffix(" *"), n) for t, n in fn.params if "*" in t]


def swift_out_type(ctype: str, structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the Swift type of an output of a C type."""
    if ctype in OUTS:
        return OUTS[ctype]
    return upper_camel(ctype.removeprefix(PREFIX)) if ctype in structs else ctype


def wrap_out(ctype: str, var: str, name: str) -> str:
    """Return the Swift expression that turns a C output variable into the Swift value."""
    if ctype in ("double", "float", "int32_t"):
        return f"{var} != 0" if name.startswith(("in_", "is_")) and ctype == "int32_t" else var
    return f"{OUTS.get(ctype, upper_camel(ctype.removeprefix(PREFIX)))}({var})"


def result_type(fn: Fn, structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the Swift name of the result of a plain or uncertain function."""
    outs = out_params(fn)
    if len(outs) == 1:
        ctype, name = outs[0]
        if name.startswith(("in_", "is_")) and ctype == "int32_t":
            return "Bool"
        return swift_out_type(ctype, structs)
    suffix = "Result" if "u" not in fn.flags else "MeasuredResults"
    return upper_camel(fn.base) + suffix + ("Float" if "f32" in fn.flags else "")


def result_struct(fn: Fn, structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the Swift struct for the many outputs of a function."""
    name = result_type(fn, structs)
    lines = [f"/// The outputs of `{camel(fn.base)}`.",
             f"public struct {name}: Sendable, Equatable {{"]
    for ctype, oname in out_params(fn):
        stype = "Bool" if oname.startswith(("in_", "is_")) and ctype == "int32_t" \
            else swift_out_type(ctype, structs)
        lines.append(f"    public let {kw(camel(oname.removeprefix('out_')))}: {stype}")
    return "\n".join(lines) + "\n}\n"


def struct_defs(structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the Swift struct for each C result struct."""
    out = ["// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.",
           "import CRiceMathPsychro", ""]
    for sname, fields in structs.items():
        name = upper_camel(sname.removeprefix(PREFIX))
        out += [f"/// The result struct `{name}` of the C library.",
                f"public struct {name}: Sendable, Equatable {{"]
        for ctype, fname in fields:
            out.append(f"    public let {kw(camel(fname))}: {swift_out_type(ctype, structs)}")
        out += [f"    init(_ c: {sname}) {{"]
        for ctype, fname in fields:
            src = f"c.{fname}"
            if ctype in ("rm_measured_out", "rm_measured_out_f32"):
                src = f"{OUTS[ctype]}({src})"
            out.append(f"        {kw(camel(fname))} = {src}")
        out += ["    }", "}", ""]
    return "\n".join(out)


def labels(fn: Fn) -> list[str]:
    """Return the Swift parameter declarations of the inputs of a function."""
    decls = []
    for ctype, name in in_params(fn):
        text = f"{kw(camel(name))}: {SCALARS[ctype]}"
        if name == "fit_uncertainty":
            text += " = 0.0"
        decls.append(text)
    return decls


def call_args(fn: Fn) -> list[str]:
    """Return the C call arguments for the inputs of a function."""
    args = []
    for ctype, name in in_params(fn):
        arg = kw(camel(name))
        args.append(arg + ".c" if ctype.startswith("rm_measured") else arg)
    return args


def swift_doc(fn: Fn) -> str:
    """Return the doc comment lines of a Swift function."""
    text = first_line(fn.doc) or camel(fn.base)
    return f"/// {text}\n/// C function: `{fn.sym}`."


def plain_function(fn: Fn, structs: dict[str, list[tuple[str, str]]]) -> str:
    """Return the Swift function for a plain or uncertain C function."""
    outs = out_params(fn)
    rtype = result_type(fn, structs)
    body = [f"    var o{i} = {ctype if ctype.startswith('rm_') else SCALARS[ctype] + '()'}"
            f"{'()' if ctype.startswith('rm_') else ''}" for i, (ctype, _n) in enumerate(outs)]
    call = ", ".join(call_args(fn) + [f"&o{i}" for i in range(len(outs))])
    body.append(f'    try check({fn.sym}({call}), "{fn.sym.removeprefix(PREFIX)}")')
    wraps = [wrap_out(ct, f"o{i}", n) for i, (ct, n) in enumerate(outs)]
    if len(outs) == 1:
        body.append(f"    return {wraps[0]}")
    else:
        fields = [f"{kw(camel(n.removeprefix('out_')))}: {w}"
                  for (_c, n), w in zip(outs, wraps, strict=True)]
        body.append(f"    return {rtype}({', '.join(fields)})")
    head = f"public func {camel(fn.base)}({', '.join(labels(fn))}) throws -> {rtype} {{"
    return f"{swift_doc(fn)}\n{head}\n" + "\n".join(body) + "\n}\n"


def element(fn: Fn) -> str:
    """Return the Swift element type of the arrays of a function."""
    return "Float" if "f32" in fn.flags else "Double"


def propagate_function(fn: Fn, siblings: dict[tuple[str, bool], Fn]) -> str:
    """Return the Swift function for a propagate C function."""
    twin = siblings[(fn.base, "f32" in fn.flags)]
    n_in = len(in_params(twin))
    n_out = len(out_params(twin))
    et = element(fn)
    name = camel(fn.base) + "Propagate"
    core = fn.sym.removeprefix(PREFIX)
    head = (f"public func {name}(value: [{et}], stdDev: [{et}], correlation: [{et}]? = nil) "
            f"throws -> PropagateResult<{et}> {{")
    run = (f'    try runPropagate(function: "{core}", inputs: {n_in}, outputs: {n_out},\n'
           "                     value: value, stdDev: stdDev, correlation: correlation) "
           "{ v, s, c, ov, os, on, og in\n"
           f"        {fn.sym}(v, s, c, ov, os, on, og)\n    }}")
    return f"{swift_doc(fn)}\n{head}\n{run}\n}}\n"


def batch_labels(fn: Fn, count: int) -> tuple[list[str], list[str]]:
    """Return the Swift array parameters and the pointer arguments of a batch function."""
    names = [n for t, n in fn.params[1:] if "*" in t and not n.startswith(("out", "status"))
             and "RmBatchStats" not in t]
    et = element(fn)
    decls = [f"{kw(camel(n))}: [{et}]" for n in names]
    del count
    return decls, names


def batch_function(fn: Fn) -> str:
    """Return the Swift function for a batch C function."""
    decls, names = batch_labels(fn, 0)
    et = element(fn)
    ins = ", ".join(kw(camel(n)) for n in names)
    ptrs = "".join(f"i[{k}], " for k in range(len(names)))
    core = fn.sym.removeprefix(PREFIX)
    name = camel(fn.base) + "Batch"
    head = f"public func {name}({', '.join(decls)}) throws -> BatchResult<{et}> {{"
    run = (f'    try runBatch(function: "{core}", inputs: [{ins}]) {{ n, i, out, st in\n'
           f"        {fn.sym}(n, {ptrs}out, st)\n    }}")
    return f"{swift_doc(fn)}\n{head}\n{run}\n}}\n"


def batch_stats_function(fn: Fn) -> str:
    """Return the Swift function for a batch statistics C function."""
    decls, names = batch_labels(fn, 0)
    ins = ", ".join(kw(camel(n)) for n in names)
    ptrs = "".join(f"i[{k}], " for k in range(len(names)))
    core = fn.sym.removeprefix(PREFIX)
    name = camel(fn.base) + "BatchStatistics"
    sig = ", ".join([*decls, "options: BatchOptions = BatchOptions()", "firstRow: UInt64 = 0"])
    head = (f"public func {name}({sig}) throws\n"
            "    -> (result: BatchResult<Double>, statistics: BatchStatistics) {")
    run = (f'    let r = try runBatchStats(function: "{core}", inputs: [{ins}], options: options,\n'
           "                              firstRow: firstRow) { n, i, out, st, row, stats in\n"
           f"        {fn.sym}(n, {ptrs}out, st, row, stats)\n    }}\n"
           "    return (BatchResult(values: r.0, status: r.1), r.2 ?? "
           "BatchStatistics.empty)")
    return f"{swift_doc(fn)}\n{head}\n{run}\n}}\n"


def swift_function(fn: Fn, ctx: dict) -> str:
    """Return the Swift text for one C function, and the result struct when it needs one."""
    structs, siblings = ctx["structs"], ctx["siblings"]
    if "batch_stats" in fn.flags:
        return batch_stats_function(fn)
    if "batch" in fn.flags:
        return batch_function(fn)
    if "propagate" in fn.flags:
        return propagate_function(fn, siblings)
    text = plain_function(fn, structs)
    if len(out_params(fn)) > 1:
        return result_struct(fn, structs) + "\n" + text
    return text


def ctx_core_symbols() -> set[str]:
    """Return the C names that Core.swift calls."""
    return set(re.findall(r"\b(rm_psychro_\w+)\(", read(CORE)))


def wanted(fn: Fn) -> bool:
    """Return whether the generator writes a wrapper for the function."""
    return fn.sym not in ctx_core_symbols() and fn.sym != PREFIX + "stats_merge"


def build_files(funcs: list[Fn], structs: dict[str, list[tuple[str, str]]]) -> dict[str, str]:
    """Return the text of each generated wrapper file."""
    twins = {(f.base, "f32" in f.flags): f for f in funcs if f.flags in ({"u"}, {"u", "f32"})}
    ctx = {"structs": structs, "siblings": twins}
    files = {"Structs.swift": struct_defs(structs)}
    for group, _name in HEADERS:
        parts = [swift_function(f, ctx) for f in funcs if f.group == group and wanted(f)]
        head = ("// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.\n"
                "import CRiceMathPsychro\n\n")
        files[f"{group}.swift"] = head + "\n".join(parts)
    return files


def build_tsv(funcs: list[Fn]) -> str:
    """Return the text of swift/not-in-this-package.tsv."""
    rows = [f"{f.sym}\t{MERGE_NOTE}" for f in funcs if f.sym == PREFIX + "stats_merge"]
    return "\n".join(rows) + "\n"


def replay_table(funcs: list[Fn]) -> str:
    """Return the Swift source of the table that the replay test uses."""
    lines = ["// DO NOT EDIT. Written by tools/gen_swift.py from the C headers.",
             "import RiceMathPsychro", "",
             "typealias ReplayCall = @Sendable ([Double]) throws -> [Double]", "",
             "let replayTable: [String: ReplayCall] = ["]
    counts = []
    for fn in funcs:
        if fn.flags - {"f32"} or not wanted(fn) or not fn.sym.endswith(("_si", "_ip", "_f32")):
            continue
        conv = "Float" if "f32" in fn.flags else "Double"
        args = []
        for k, (ctype, name) in enumerate(in_params(fn)):
            val = f"a[{k}]"
            args.append(f"{kw(camel(name))}: " + (f"Int32({val})" if ctype == "int32_t"
                                                   else f"{conv}({val})"))
        key = fn.base + ("/f32" if "f32" in fn.flags else "")
        lines.append(f'    "{key}": {{ a in try flatten({camel(fn.base)}({", ".join(args)})) }},')
        counts.append(f'    "{key}": {len(args)},')
    lines += ["]", "", "let replayInputs: [String: Int] = [", *counts, "]"]
    return "\n".join(lines) + "\n"


def plain_words() -> dict[str, str]:
    """Read the plain-words paragraph of each function of docs/pages/functions.md."""
    words, cur = {}, None
    for ln in read(FUNCS_MD).splitlines():
        if ln.startswith("### "):
            cur = ln[4:].strip().strip("`")
        elif cur and ln.startswith("**In plain words:**") and cur not in words:
            words[cur] = ln
    return words


def build_sections() -> str:
    """Return the function sections of the page, with the exact plain words."""
    words = plain_words()
    names = set()
    for f in ("src/si.rs", "src/ip.rs"):
        names |= {n for n in re.findall(r"^pub fn (\w+)", read(ROOT / f), re.MULTILINE)
                  if not n.endswith("_u")}
    return "\n".join(f"### `{camel(n)}`\n\n{words[n]}\n" for n in sorted(names) if n in words)


def unit_text(fn: Fn | None, names: list[str], *, outs: bool) -> str:
    """Return the names with their units for the table."""
    ins, out_units = units_of(fn.doc) if fn else ({}, {})
    units = out_units if outs else ins
    items = []
    for name in names:
        key = ("out_" if outs else "") + name
        unit = units.get(key) or units.get(name)
        shown = camel(name.removeprefix("out_"))
        items.append(f"`{shown}`" + (f" ({unit})" if unit else ""))
    return ", ".join(items) or "none"


def table_row(name: str, fns: list[Fn], forms: str) -> str:
    """Return one table row for the functions of one Swift name."""
    plain = next((f for f in fns if "f32" not in f.flags and "u" not in f.flags), fns[0])
    first = fns[0]
    ins = [n for _t, n in in_params(first)] or [n for t, n in first.params if "*" in t][:0]
    outs = [n.removeprefix("out_") for _t, n in out_params(first)]
    result = unit_text(plain, ["out_" + o for o in outs], outs=True).replace("`out", "`")
    if not any(u in result for u in "("):
        result += " (" + (first_line(plain.doc) or "see the note") + ")"
    return f"| `{name}` | {unit_text(plain, ins, outs=False)} | {result} | {forms} |"


def build_table(funcs: list[Fn]) -> str:
    """Return the function table of the page."""
    rows = ["| Function | Inputs, with units | Result, with unit | Forms |", "|---|---|---|---|"]
    fams: dict[str, list[Fn]] = {}
    for fn in funcs:
        if not wanted(fn):
            continue
        kind = ("BatchStatistics" if "batch_stats" in fn.flags else "Batch" if "batch" in fn.flags
                else "Propagate" if "propagate" in fn.flags else "")
        fams.setdefault(camel(fn.base) + kind, []).append(fn)
    for name, fns in fams.items():
        rows.append(family_row(name, fns))
    return "\n".join(rows)


def family_row(name: str, fns: list[Fn]) -> str:
    """Return the row of one family of functions."""
    first = fns[0]
    if "batch" in first.flags or "batch_stats" in first.flags or "propagate" in first.flags:
        et = "`Float` arrays and `Double` arrays" if len(fns) > 1 else "`Double` arrays"
        kind = ("a whole column, with statistics" if "batch_stats" in first.flags
                else "a whole column" if "batch" in first.flags
                else "arrays with standard deviations")
        ins = ", ".join(f"`{camel(n)}`" for t, n in first.params
                        if "*" in t and not n.startswith(("out", "status", "stats", "corr"))
                        and n not in ("std_dev", "value")) or "`value`, `stdDev`, `correlation`"
        res = ("`values` and `status` for each row; `statistics` of the good rows"
               if "batch_stats" in first.flags else "`values` and `status` for each row"
               if "batch" in first.flags else "`values`, `stdDevs`, `notes`, `gradient`")
        units = f"(arrays; units as `{camel(first.base)}`)"
        return f"| `{name}` | {ins} {units} | {res} | {et}, {kind} |"
    forms = ["`Double`"]
    if any("f32" in f.flags and "u" not in f.flags for f in fns):
        forms.append("`Float`")
    if any("u" in f.flags for f in fns):
        forms.append("`Measured` with a standard deviation")
    return table_row(name, fns, ", ".join(forms))


def page_example() -> tuple[str, str]:
    """Return the example code of the page and its expected output."""
    text = read(PAGE)
    code = re.search(r"```swift\n(.*?)```", text, re.DOTALL)
    want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.DOTALL)
    if not code or not want:
        message = "swift/README.md has no example or no output block"
        raise SystemExit(message)
    return code.group(1), want.group(1)


def page_text(table: str, sections: str) -> str:
    """Return the page with the generated parts between the markers."""
    head, rest = read(PAGE).split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n\n{table}\n\n{sections}\n{END}{tail}"


def outputs_of(funcs: list[Fn], structs: dict[str, list[tuple[str, str]]]) -> dict[Path, str]:
    """Return every file that the generator writes, with its text."""
    outputs = {SRC / n: t for n, t in build_files(funcs, structs).items()}
    outputs[TSV] = build_tsv(funcs)
    outputs[REPLAY] = replay_table(funcs)
    if PAGE.exists() and BEGIN in read(PAGE):
        outputs[PAGE] = page_text(build_table(funcs), build_sections())
        code, _want = page_example()
        note = "// DO NOT EDIT. Written by tools/gen_swift.py from swift/README.md.\n"
        outputs[EXAMPLE] = note + code
    return outputs


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with --check."""
    if len(argv) == 3 and argv[1] == "--extract-example":
        dest = Path(argv[2])
        dest.mkdir(parents=True, exist_ok=True)
        (dest / "expected.txt").write_text(page_example()[1], encoding="utf-8")
        return 0
    funcs = [f for _g, name in HEADERS for f in read_header(_g, name)]
    outputs = outputs_of(funcs, read_structs())
    bad = [str(p.relative_to(ROOT)) for p, t in outputs.items() if not p.exists() or read(p) != t]
    if "--check" in argv:
        if bad:
            sys.stderr.write("gen_swift.py: out of date: " + ", ".join(bad) + "\n")
            return 1
        return 0
    for p, t in outputs.items():
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(t, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
