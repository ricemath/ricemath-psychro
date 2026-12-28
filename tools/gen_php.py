"""Write the PHP declarations, the PHP wrapper classes, the exclusion list and the page table.

Run from the repository root: python3 -I tools/gen_php.py [--check]
The input is the five C headers in capi/generated/ and docs/pages/functions.md.
With --check nothing is written and a difference is an error.
With --extract-example DIR the example of php/README.md goes to DIR/example.php and its
output to DIR/expected.txt.
"""
import re
import sys
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent
CAPI = ROOT / "capi/generated"
SRC = ROOT / "php/src"
PAGE = ROOT / "php/README.md"
TSV = ROOT / "php/not-in-this-package.tsv"
FUNCS_MD = ROOT / "docs/pages/functions.md"
BEGIN = "<!-- functions:begin (written by tools/gen_php.py) -->"
END = "<!-- functions:end -->"
PREFIX = "rm_psychro_"
HEADERS = ["ricemath_psychro.h", "ricemath_psychro_uncertain.h", "ricemath_psychro_comfort.h",
           "ricemath_psychro_comfort_uncertain.h", "ricemath_psychro_whole_task.h"]
CLASS_OF = {"ricemath_psychro.h": "Psychro", "ricemath_psychro_whole_task.h": "Psychro",
            "ricemath_psychro_uncertain.h": "PsychroUncertain",
            "ricemath_psychro_comfort.h": "Comfort",
            "ricemath_psychro_comfort_uncertain.h": "ComfortUncertain"}
CLASS_ORDER = ["Psychro", "PsychroUncertain", "Comfort", "ComfortUncertain"]
# Functions that the hand-written classes call; the generator makes no wrapper for them.
HAND = {"rm_psychro_version", "rm_psychro_error_kind_name", "rm_psychro_note_text",
        "rm_psychro_stats_init", "rm_psychro_error_kind", "rm_psychro_stats_merge"}
HAND_REASON = {
    "rm_psychro_error_kind": "ErrorKind::fromCode gives the kind in PHP",
    "rm_psychro_stats_merge": "a batch call with statistics gives the summary of its own rows;"
                              " merging two summaries is not offered",
}
PHP_TYPE = {"double": "float", "float": "float", "int32_t": "int", "rm_measured": "Measured",
            "rm_measured_f32": "Measured", "rm_measured_out": "MeasuredOut",
            "rm_measured_out_f32": "MeasuredOut"}
SCALAR = {"double", "float", "int32_t"}
MEASURED_OUT = {"rm_measured_out", "rm_measured_out_f32"}
MEASURED_IN = {"rm_measured", "rm_measured_f32"}
TOKEN = re.compile(
    r"/\*(.*?)\*/|(int32_t|const char \*)\s*(rm_psychro\w+)\(([^)]*)\);"
    r"|(typedef struct\s*\w*\s*\{([^}]*)\}\s*(\w+);)", re.DOTALL)
PARAM = re.compile(r"\s*(const\s+)?(\w+)\s*(\*?)\s*(\w+)\s*$")
SHAPE = re.compile(r"(\d+) inputs \(([^)]*)\); (\d+) outputs \(([^)]*)\)")
UNIT = re.compile(r"(Input|Output) (\w+): [^;]*; unit ([^.\n]*)\.")

Func = dict[str, Any]


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def camel(name: str) -> str:
    """Return a snake_case name in lowerCamelCase."""
    parts = name.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def upper_camel(name: str) -> str:
    """Return a snake_case name in UpperCamelCase."""
    return "".join(p[:1].upper() + p[1:] for p in name.split("_"))


def parse_params(text: str) -> list[dict[str, Any]]:
    """Return the parameters of a C prototype."""
    if text.strip() in ("", "void"):
        return []
    params = []
    for part in text.split(","):
        m = PARAM.match(part)
        if not m:
            message = f"gen_php.py: cannot read the parameter '{part}'"
            raise SystemExit(message)
        params.append({"const": bool(m.group(1)), "ctype": m.group(2),
                       "ptr": bool(m.group(3)), "name": m.group(4)})
    return params


def parse_headers() -> tuple[list[Func], list[dict[str, str]]]:
    """Return the functions and the structure types of the five headers."""
    funcs: list[Func] = []
    structs: list[dict[str, str]] = []
    seen: set[str] = set()
    for header in HEADERS:
        doc = ""
        for m in TOKEN.finditer(read(CAPI / header)):
            if m.group(1) is not None:
                doc = m.group(1)
            elif m.group(3):
                funcs.append({"name": m.group(3), "ret": m.group(2).strip(), "doc": doc,
                              "params": parse_params(m.group(4)), "header": header,
                              "text": " ".join(m.group(0).split())})
            elif m.group(7) not in seen:
                seen.add(m.group(7))
                structs.append({"name": m.group(7), "body": m.group(6),
                                "text": " ".join(m.group(5).split())})
    return funcs, structs


def declarations(funcs: list[Func], structs: list[dict[str, str]]) -> str:
    """Return the text of php/src/declarations.h."""
    head = "/* DO NOT EDIT. Written by tools/gen_php.py from the C headers in capi/generated/. */\n"
    types = "\n".join(s["text"] for s in structs)
    protos = "\n".join(f["text"] for f in funcs)
    return f"{head}{types}\n\n{protos}\n"


def first_line(doc: str) -> str:
    """Return the first sentence line of a header comment."""
    for raw in doc.splitlines():
        line = re.sub(r"^\s*\*?\s?", "", raw).strip()
        if line:
            return line.replace("*/", "* /")
    return ""


def struct_fields(body: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of the fields of a structure."""
    fields = []
    for raw in body.split(";"):
        decl = raw.strip()
        if decl:
            ctype, names = decl.split(None, 1)
            fields += [(ctype, n.strip()) for n in names.split(",")]
    return fields


def class_for_struct(ctype: str) -> str:
    """Return the PHP class of a result structure."""
    return upper_camel(ctype.removeprefix(PREFIX))


def php_out_type(ctype: str) -> str:
    """Return the PHP type of an output."""
    return PHP_TYPE.get(ctype) or class_for_struct(ctype)


def struct_class(struct: dict[str, str]) -> str:
    """Return the PHP class of one result structure."""
    props, reads = [], []
    for ctype, name in struct_fields(struct["body"]):
        prop = camel(name)
        props.append(f"        public {php_out_type(ctype)} ${prop},")
        if ctype in MEASURED_OUT:
            reads.append(f"            MeasuredOut::fromC($c->{name}),")
        else:
            cast = "float" if ctype in ("double", "float") else "int"
            reads.append(f"            ({cast}) $c->{name},")
    nl = "\n"
    return (f"/** The result structure {struct['name']} of the C library. */\n"
            f"final readonly class {class_for_struct(struct['name'])}\n{{\n"
            f"    public function __construct(\n{nl.join(props)}\n    ) {{\n    }}\n\n"
            "    /** Read the C structure. */\n"
            "    public static function fromC(\\FFI\\CData $c): self\n    {\n"
            f"        return new self(\n{nl.join(reads)}\n        );\n    }}\n}}\n")


def form_of(core: str) -> tuple[str, set[str]]:
    """Return the base name of a function and its forms (f32, u, propagate)."""
    tokens = core.split("_")
    forms: set[str] = set()
    if "f32" in tokens:
        tokens.remove("f32")
        forms.add("f32")
    if tokens[-1] == "propagate":
        tokens.pop()
        forms.add("propagate")
    elif tokens[-1] == "u":
        tokens.pop()
        forms.add("u")
    return "_".join(tokens), forms


def plain_core(core: str) -> str:
    """Return the name of the plain function that a form belongs to."""
    base, _ = form_of(core)
    return re.sub(r"_batch(_stats)?$", "", base)


def kind_of(f: Func) -> str:
    """Return the kind of call of a function: scalar, propagate, batch or other."""
    params = f["params"]
    if f["ret"] != "int32_t" or f["name"] in HAND:
        return "other"
    if f["name"].endswith("_propagate"):
        return "propagate"
    if params and params[0]["name"] == "count" and params[0]["ctype"] == "size_t":
        return "batch"
    ok = all(p["ctype"] in SCALAR | MEASURED_IN | MEASURED_OUT or p["ctype"].startswith(PREFIX)
             for p in params)
    return "scalar" if ok and any(p["ptr"] and not p["const"] for p in params) else "other"


def arg_type(ctype: str) -> str:
    """Return the PHP type of an input."""
    return PHP_TYPE[ctype]


def signature(name: str, args: list[str], ret: str) -> str:
    """Return the first lines of a PHP method."""
    one = f"    public static function {name}({', '.join(args)}): {ret}"
    if len(one) <= 100:
        return one
    inner = "\n".join(f"        {a}," for a in args)
    return f"    public static function {name}(\n{inner}\n    ): {ret}"


def method_doc(f: Func, extra: str = "") -> str:
    """Return the doc comment of a method."""
    text = first_line(f["doc"]) or f["name"].removeprefix(PREFIX)
    more = f"\n     * {extra}" if extra else ""
    return f"    /**\n     * {text}{more}\n     *\n     * C function: `{f['name']}`\n     */\n"


def scalar_method(f: Func) -> tuple[str, str]:
    """Return the PHP method for a scalar function and the result class it needs."""
    core = f["name"].removeprefix(PREFIX)
    args, call, outs = [], [], []
    for p in f["params"]:
        if p["ptr"] and not p["const"]:
            outs.append(p)
            continue
        var = "$" + camel(p["name"])
        args.append(f"{arg_type(p['ctype'])} {var}")
        if p["ctype"] in MEASURED_IN:
            call.append(f"{var}->toC('{p['ctype']}')")
        else:
            call.append(var)
    types = ", ".join(f"'{o['ctype']}'" for o in outs)
    native = f"Native::call('{f['name']}', [{', '.join(call)}], [{types}])"
    result_class = ""
    if len(outs) == 1:
        ctype = outs[0]["ctype"]
        ret = php_out_type(ctype)
        body = (f"{ret}::fromC({native}[0])" if ctype.startswith(PREFIX) else f"{native}[0]")
    else:
        ret = upper_camel(core) + "Result"
        props = [f"        public {php_out_type(o['ctype'])} "
                 f"${camel(o['name'].removeprefix('out_'))}," for o in outs]
        result_class = (f"/** The outputs of `{f['name']}`. */\n"
                        f"final readonly class {ret}\n{{\n"
                        "    public function __construct(\n" + "\n".join(props)
                        + "\n    ) {\n    }\n}\n")
        body = f"new {ret}(...{native})"
    method = (method_doc(f) + signature(camel(core), args, ret)
              + f"\n    {{\n        return {body};\n    }}\n")
    return method, result_class


def shape_of(f: Func) -> tuple[int, list[str], int, list[str]]:
    """Return the counts and the names of the inputs and outputs of a propagate function."""
    m = SHAPE.search(f["doc"])
    if not m:
        message = f"gen_php.py: no input and output count for {f['name']}"
        raise SystemExit(message)
    ins = [x.strip() for x in m.group(2).split(",")]
    outs = [x.strip() for x in m.group(4).split(",")]
    return int(m.group(1)), ins, int(m.group(3)), outs


def propagate_method(f: Func) -> str:
    """Return the PHP method for a propagate function."""
    core = f["name"].removeprefix(PREFIX)
    n_in, ins, n_out, outs = shape_of(f)
    ctype = f["params"][0]["ctype"]
    names = ", ".join(f"'{camel(o)}'" for o in outs)
    extra = f"Inputs in order: {', '.join(camel(i) for i in ins)} ({n_in}). Outputs: {n_out}."
    body = (f"        if (count($values) !== {n_in}) {{\n"
            f"            throw PsychroException::badArgument('{f['name']}', "
            f"'values needs {n_in} numbers');\n        }}\n"
            f"        return Native::propagate('{f['name']}', '{ctype}', $values, $stdDevs, "
            f"$corr, [{names}]);\n")
    sig = signature(camel(core), ["array $values", "array $stdDevs", "?array $corr = null"],
                    "PropagateResult")
    return method_doc(f, extra) + sig + f"\n    {{\n{body}    }}\n"


def batch_method(f: Func) -> str:
    """Return the PHP method for a batch function."""
    core = f["name"].removeprefix(PREFIX)
    ins = [p for p in f["params"][1:] if p["ptr"] and p["const"]]
    outs = [p for p in f["params"][1:] if p["ptr"] and not p["const"]
            and p["name"] not in ("status", "stats")]
    stats = any(p["name"] == "stats" for p in f["params"])
    args = [f"array ${camel(p['name'])}" for p in ins] + (["int $firstRow = 0"] if stats else [])
    in_list = ", ".join("$" + camel(p["name"]) for p in ins)
    out_list = ", ".join(f"['{camel(o['name'].removeprefix('out_') or 'values')}', "
                         f"'{o['ctype']}']" for o in outs)
    first = "$firstRow" if stats else "null"
    extra = "Each input is a list of numbers; the call gives one row for each place."
    body = (f"        return Native::batch('{f['name']}', '{ins[0]['ctype']}', [{in_list}], "
            f"[{out_list}], {first});\n")
    return (method_doc(f, extra) + signature(camel(core), args, "BatchResult")
            + f"\n    {{\n{body}    }}\n")


def build_class(cls: str, funcs: list[Func]) -> tuple[str, str]:
    """Return the text of one generated class and the result classes its methods need."""
    methods, results = [], []
    for f in funcs:
        kind = kind_of(f)
        if kind == "scalar":
            method, result = scalar_method(f)
            results.append(result)
        elif kind == "propagate":
            method = propagate_method(f)
        elif kind == "batch":
            method = batch_method(f)
        else:
            continue
        methods.append(method)
    text = ("<?php\n// DO NOT EDIT. Written by tools/gen_php.py from the C headers.\n"
            "declare(strict_types=1);\n\nnamespace RiceMath\\Psychro;\n\n"
            f"/** The functions of the group {cls}. */\nfinal class {cls}\n{{\n"
            + "\n".join(methods) + "}\n")
    return text, "\n".join(r for r in results if r)


def build_files(funcs: list[Func], structs: list[dict[str, str]]) -> dict[Path, str]:
    """Return the text of each generated file."""
    files: dict[Path, str] = {SRC / "declarations.h": declarations(funcs, structs)}
    results = []
    for cls in CLASS_ORDER:
        mine = [f for f in funcs if CLASS_OF[f["header"]] == cls]
        text, res = build_class(cls, mine)
        files[SRC / f"{cls}.php"] = text
        results.append(res)
    used = {p["ctype"] for f in funcs for p in f["params"]}
    structs_used = [s for s in structs if s["name"].startswith(PREFIX) and s["name"] in used]
    parts = [struct_class(s) for s in structs_used] + [r for r in results if r]
    files[SRC / "Results.php"] = (
        "<?php\n// DO NOT EDIT. Written by tools/gen_php.py from the C headers.\n"
        "declare(strict_types=1);\n\nnamespace RiceMath\\Psychro;\n\n" + "\n".join(parts))
    return files


def build_tsv(funcs: list[Func]) -> str:
    """Return the text of php/not-in-this-package.tsv."""
    rows = []
    for f in funcs:
        if kind_of(f) != "other" or f["name"] not in HAND_REASON:
            continue
        rows.append(f"{f['name']}\t{HAND_REASON[f['name']]}")
    other = [f for f in funcs if kind_of(f) == "other" and f["name"] not in HAND]
    rows += [f"{f['name']}\tthe PHP package has no wrapper for this form of call" for f in other]
    return "\n".join(sorted(rows)) + "\n"


def units_of(doc: str) -> tuple[dict[str, str], dict[str, str]]:
    """Return the units of the inputs and of the outputs in a header comment."""
    ins, outs = {}, {}
    for kind, name, unit in UNIT.findall(doc):
        (ins if kind == "Input" else outs)[name] = unit.strip()
    return ins, outs


def table_rows(funcs: list[Func], structs: list[dict[str, str]]) -> list[str]:
    """Return the table rows, one for each base function."""
    by_core = {f["name"].removeprefix(PREFIX): f for f in funcs}
    struct_by = {s["name"]: s for s in structs}
    groups: dict[str, list[Func]] = {}
    for f in funcs:
        if kind_of(f) == "other":
            continue
        base, _ = form_of(f["name"].removeprefix(PREFIX))
        groups.setdefault(base, []).append(f)
    rows = []
    for base, items in groups.items():
        rep = next((f for f in items if f["name"].removeprefix(PREFIX) == base), items[0])
        plain = by_core.get(plain_core(base), rep)
        in_units, out_units = units_of(plain["doc"])
        ins = [f"`{camel(p['name'])}`" + (f" ({in_units[p['name']]})" if p["name"] in in_units
                                           else "") for p in rep["params"][:8]
               if not (p["ptr"] and not p["const"]) and p["name"] not in ("count", "status")]
        if kind_of(rep) == "batch":
            ins = [i + " (list)" for i in ins]
        res = [f"`{camel(k.removeprefix('out_'))}` ({v})" for k, v in out_units.items()]
        outp = [p for p in rep["params"] if p["ptr"] and not p["const"]]
        if not res and outp and outp[0]["ctype"] in struct_by:
            fields = struct_fields(struct_by[outp[0]["ctype"]]["body"])
            res = [f"`{camel(n)}`" for _, n in fields]
        if not res:
            res = [first_line(plain["doc"]).rstrip(".") or "see the C header"]
        names = ", ".join(f"`{camel(f['name'].removeprefix(PREFIX))}`" for f in items)
        inputs = ", ".join(ins) or "none"
        rows.append(f"| `{camel(base)}` | {inputs} | {'; '.join(res)} | {names} |")
    return rows


def plain_words() -> dict[str, str]:
    """Read the plain-words paragraph of each function of docs/pages/functions.md."""
    words: dict[str, str] = {}
    cur = None
    for ln in read(FUNCS_MD).splitlines():
        if ln.startswith("### "):
            cur = ln[4:].strip().strip("`")
        elif cur and ln.startswith("**In plain words:**") and cur not in words:
            words[cur] = ln
    return words


def build_sections() -> str:
    """Return the function sections of the page, with the exact plain words."""
    words = plain_words()
    names: set[str] = set()
    for rel in ("src/si.rs", "src/ip.rs"):
        found = re.findall(r"^pub fn (\w+)", read(ROOT / rel), re.MULTILINE)
        names |= {n for n in found if not n.endswith("_u")}
    return "\n".join(f"### `{camel(n)}`\n\n{words[n]}\n" for n in sorted(names) if n in words)


def page_text(funcs: list[Func], structs: list[dict[str, str]]) -> str:
    """Return the page with the generated parts between the markers."""
    text = read(PAGE)
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    table = ["| Function | Inputs, with units | Result, with unit | PHP methods |",
             "|---|---|---|---|", *table_rows(funcs, structs)]
    return f"{head}{BEGIN}\n\n" + "\n".join(table) + f"\n\n{build_sections()}\n{END}{tail}"


PAGE_BLOCKS = (
    ("example.php", r"```php\n(.*?)```"),
    ("expected.txt", r"Output:\n\n```text\n(.*?)```"),
)


def write_page_blocks(dest: Path) -> None:
    """Copy the PHP example and its expected output from the page into dest."""
    text = read(PAGE)
    dest.mkdir(parents=True, exist_ok=True)
    for name, pattern in PAGE_BLOCKS:
        found = re.search(pattern, text, re.DOTALL)
        if found is None:
            message = f"php/README.md has no block for {name}"
            raise SystemExit(message)
        (dest / name).write_text(found.group(1), encoding="utf-8")


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with --check."""
    if len(argv) == 3 and argv[1] == "--extract-example":
        write_page_blocks(Path(argv[2]))
        return 0
    funcs, structs = parse_headers()
    outputs = build_files(funcs, structs)
    outputs[TSV] = build_tsv(funcs)
    if PAGE.exists() and BEGIN in read(PAGE):
        outputs[PAGE] = page_text(funcs, structs)
    bad = [str(p.relative_to(ROOT)) for p, t in outputs.items()
           if not p.exists() or read(p) != t]
    if "--check" in argv:
        if bad:
            sys.stderr.write("gen_php.py: out of date: " + ", ".join(bad) + "\n")
            return 1
        return 0
    SRC.mkdir(parents=True, exist_ok=True)
    for p, t in outputs.items():
        p.write_text(t, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
