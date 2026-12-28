"""Write the Kotlin wrapper files, the list of C functions that Kotlin lacks and the page table.

Run from the repository root: python3 -I tools/gen_kotlin.py [--check]
The input is the Java sources under java/src/main/java/com/ricemath/psychro/, the C headers and
docs/pages/functions.md. With --check nothing is written and a difference is an error.
With --extract-example DIR the example of kotlin/README.md goes to DIR/Example.kt and its
output to DIR/expected.txt.
"""
import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
_SPEC = importlib.util.spec_from_file_location("gen_java", ROOT / "java/gen_java.py")
_MOD = importlib.util.module_from_spec(_SPEC)
sys.modules["gen_java"] = _MOD
_SPEC.loader.exec_module(_MOD)
camel = _MOD.camel

JAVA = ROOT / "java/src/main/java/com/ricemath/psychro"
OUT = ROOT / "kotlin/src/main/kotlin/com/ricemath/psychro/kotlin"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
PAGE = ROOT / "kotlin/README.md"
FUNCS_MD = ROOT / "docs/pages/functions.md"
HEADERS = ["ricemath_psychro.h", "ricemath_psychro_comfort.h",
           "ricemath_psychro_comfort_uncertain.h", "ricemath_psychro_uncertain.h",
           "ricemath_psychro_whole_task.h"]
BEGIN = "<!-- functions:begin (written by tools/gen_kotlin.py) -->"
END = "<!-- functions:end -->"
PACKAGE = "com.ricemath.psychro.kotlin"
CLASSES = [("Psychro", "PsychroFunctions"), ("Comfort", "ComfortFunctions"),
           ("ComfortUncertain", "ComfortUncertainFunctions"),
           ("BulkStatistics", "BulkFunctions")]
KEYWORDS = {"in", "is", "as", "fun", "val", "var", "when", "object", "typeof", "class"}
TYPES = {"double": "Double", "float": "Float", "int": "Int", "long": "Long",
         "boolean": "Boolean", "String": "String", "double[]": "DoubleArray",
         "float[]": "FloatArray", "double[][]": "Array<DoubleArray>", "int[]": "IntArray"}
DEFAULTS = {"fitUncertainty": "0.0", "correlation": "null", "stats": "null",
            "firstRow": "0L", "values": "true"}
NULLABLE = {"correlation": "Array<DoubleArray>?", "stats": "BulkStatistics?"}
ALIASES = ["Measured", "MeasuredResult", "ErrorKind", "PsychroException", "BulkStatistics"]
BULK_NAMES = ["moist_air_enthalpy", "t_dry_bulb_from_enthalpy_and_hum_ratio", "moist_air_volume",
              "moist_air_density", "dry_air_density", "hum_ratio_from_vap_pres"]
STATS_NAMES = {"rm_psychro_stats_init", "rm_psychro_stats_merge"}
DOC_RE = re.compile(
    r"/\*\*((?:(?!\*/).)*)\*/\s*(?:@\w+(?:\([^)]*\))?\s*)*"
    r"public static ([\w.<>\[\]]+) (\w+)\(([^)]*)\)\s*\{", re.DOTALL)
HANDLE_RE = re.compile(r'(H_\w+) = handle\("(\w+)"')
RECORD_RE = re.compile(r"public record (\w+)\(")


def read(path: Path) -> str:
    """Return the text of a file."""
    return path.read_text(encoding="utf-8")


def header_functions() -> dict[str, dict]:
    """Read each C function of the five headers with its doc comment."""
    funcs: dict[str, dict] = {}
    pat = re.compile(r"(/\*(?:(?!\*/).)*\*/)?\s*(?:int32_t|const char \*)\s*(rm_psychro\w+)\(",
                     re.DOTALL)
    for name in HEADERS:
        text = read(ROOT / "capi/generated" / name)
        for m in pat.finditer(text):
            doc = m.group(1) or ""
            funcs[m.group(2)] = {"doc": doc, "file": name}
    return funcs


def header_units(doc: str) -> tuple[dict[str, str], dict[str, str], str]:
    """Return the input units, the output units and the one-line comment of a header doc."""
    ins, outs = {}, {}
    for kind, name, unit in re.findall(r"(Input|Output) (\w+): [^;]*; unit ([^.\n]*)\.", doc):
        (ins if kind == "Input" else outs)[name] = unit.strip()
    first = re.sub(r"^/\*\s*|\s*\*/$", "", doc).replace("\n *", "").strip()
    return ins, outs, first.split(". ")[0] if first else ""


def parse_params(text: str) -> list[tuple[str, str]]:
    """Return the (type, name) pairs of a Java parameter list."""
    flat = " ".join(text.split())
    if not flat:
        return []
    return [(p.strip().rsplit(" ", 1)[0], p.strip().rsplit(" ", 1)[1]) for p in flat.split(",")]


def parse_java(cls: str) -> list[dict]:
    """Return the public static methods of a Java class with their C symbols."""
    text = read(JAVA / f"{cls}.java")
    handles = dict(HANDLE_RE.findall(text))
    records = set(RECORD_RE.findall(text))
    methods = []
    for m in DOC_RE.finditer(text):
        doc, ret, name, params = m.groups()
        end = text.find("\n    }\n", m.end())
        body = text[m.end():end if end > 0 else len(text)]
        sym = ""
        h = re.search(r"(H_\w+)\.invokeExact", body)
        if h:
            sym = handles[h.group(1)]
        p = re.search(r'Propagation\.call\("(\w+)"', body)
        if p:
            sym = f"rm_psychro_{p.group(1)}_propagate"
        methods.append({"cls": cls, "doc": doc, "ret": ret, "name": name,
                        "params": parse_params(params), "sym": sym, "records": records})
    return methods


def kt_type(java: str, name: str, cls: str, records: set[str]) -> str:
    """Return the Kotlin type of a Java type."""
    if name in NULLABLE:
        return NULLABLE[name]
    if java in TYPES:
        return TYPES[java]
    if java in records:
        return f"J{cls}.{java}"
    if java.startswith("BulkStatistics."):
        return f"JBulkStatistics.{java.split('.', 1)[1]}"
    return java


def kdoc(doc: str, syms: list[str]) -> str:
    """Return the KDoc comment for a Javadoc text."""
    lines = [re.sub(r"^\s*\*? ?", "", ln).rstrip() for ln in doc.strip().splitlines()]
    text = [ln for ln in lines if ln]
    text = [re.sub(r"\{@link ([^}]*)\}", r"[\1]", ln).replace("*/", "* /") for ln in text]
    head = [ln for ln in text if not ln.startswith("@")]
    tail = [ln for ln in text if ln.startswith("@")]
    cfn = ["C function:"] + [f"- `{s}`" for s in syms] if syms else []
    body = head + [""] + cfn + ([""] if cfn else []) + tail
    return "/**\n" + "\n".join((" * " + ln).rstrip() for ln in body) + "\n */"


def wrapper(meth: dict, syms: list[str]) -> str:
    """Return the Kotlin function for one Java method."""
    cls = meth["cls"]
    args, call = [], []
    for jtype, jname in meth["params"]:
        pname = f"`{jname}`" if jname in KEYWORDS else jname
        dflt = f" = {DEFAULTS[jname]}" if jname in DEFAULTS else ""
        args.append(f"{pname}: {kt_type(jtype, jname, cls, meth['records'])}{dflt}")
        call.append(pname)
    ret = meth["ret"]
    rtype = kt_type(ret, "", cls, meth["records"])
    sig = f"fun {meth['name']}({', '.join(args)}): {rtype} ="
    line = f"    J{cls}.{meth['name']}({', '.join(call)})"
    if len(sig) > 90:
        sig = (f"fun {meth['name']}(\n    " + ",\n    ".join(args)
               + f",\n): {rtype} =")
    return f"{kdoc(meth['doc'], syms)}\n{sig}\n{line}\n"


def file_head(cls: str, facade: str) -> str:
    """Return the first lines of a generated Kotlin file."""
    return (f"// DO NOT EDIT. Written by tools/gen_kotlin.py from the Java class {cls}.\n"
            f'@file:JvmName("{facade}")\n\n'
            f"package {PACKAGE}\n\n"
            f"import com.ricemath.psychro.{cls} as J{cls}\n"
            + ("import com.ricemath.psychro.BulkStatistics as JBulkStatistics\n"
               if cls != "BulkStatistics" else "") + "\n")


def method_syms(meth: dict) -> list[str]:
    """Return the C functions that a Java method calls."""
    if meth["name"] in ("bulkWithStatistics", "bulk"):
        return [f"rm_psychro_{n}_{u}_batch_stats" for n in BULK_NAMES for u in ("si", "ip")]
    return [meth["sym"]] if meth["sym"] else []


def build_wrappers() -> tuple[dict[str, str], dict[str, list[dict]]]:
    """Return the text of each generated Kotlin file and the parsed methods."""
    files, parsed = {}, {}
    for cls, facade in CLASSES:
        meths = parse_java(cls)
        parsed[cls] = meths
        parts = [wrapper(m, method_syms(m)) for m in meths]
        files[f"{facade}.kt"] = file_head(cls, facade) + "\n".join(parts)
    stats = ("/**\n * Statistics calculated and merged in the C library.\n *\n"
             " * C function: `rm_psychro_stats_init` (the constructor) and "
             "`rm_psychro_stats_merge` (`merge`).\n */\n")
    alias = "".join((stats if a == "BulkStatistics" else "")
                    + f"typealias {a} = com.ricemath.psychro.{a}\n" for a in ALIASES)
    files["Types.kt"] = (
        "// DO NOT EDIT. Written by tools/gen_kotlin.py.\n"
        f"package {PACKAGE}\n\n"
        "// The Java types, under their own names in this package.\n" + alias)
    return files, parsed


def covered_symbols(parsed: dict[str, list[dict]]) -> set[str]:
    """Return the C functions that a Kotlin wrapper calls."""
    syms: set[str] = set()
    for meths in parsed.values():
        for m in meths:
            syms |= set(method_syms(m))
    return syms | STATS_NAMES


def reason(sym: str, funcs: dict[str, dict], covered: set[str]) -> str:
    """Return why the Java package, and so Kotlin, has no call for a C function."""
    core = sym.removeprefix("rm_psychro_")
    if core in ("error_kind", "error_kind_name"):
        return "Java gives an ErrorKind by itself; use ErrorKind.kindName()"
    if core == "version":
        return "the function version() calls it"
    m = re.match(r"(.*?)(?:_f32)?_(?:ur|u|r|propagate)$", core)
    if m and f"rm_psychro_{m.group(1)}_propagate" in covered:
        return (f"Java gives this form through the Measured form of {camel(m.group(1))}, "
                "which calls the propagate function")
    if "_batch" in core:
        return "the Java package has no call for this batch form; bulk() uses _batch_stats"
    if core.startswith("stats_"):
        return "the Java class BulkStatistics keeps this call inside its methods"
    del funcs
    return "the Java package has no call for this function"


def build_tsv(funcs: dict[str, dict], covered: set[str]) -> str:
    """Return the text of kotlin/not-in-this-package.tsv."""
    rows = [f"{s}\t{reason(s, funcs, covered)}" for s in sorted(funcs) if s not in covered
            and s != "rm_psychro_version"]
    return "\n".join(rows) + "\n"


def plain_words() -> dict[str, str]:
    """Read the plain-words paragraph of each function of docs/pages/functions.md."""
    words, cur = {}, None
    for ln in read(FUNCS_MD).splitlines():
        if ln.startswith("### "):
            cur = ln[4:].strip().strip("`")
        elif cur and ln.startswith("**In plain words:**") and cur not in words:
            words[cur] = ln
    return words


def row_of(base: str, meths: list[dict], funcs: dict[str, dict]) -> str:
    """Return one table row for the Kotlin functions of the same name."""
    first = meths[0]
    plain = [m for m in meths if m["params"] and m["params"][0][0] == "double"] or meths
    m = plain[0]
    units = {}
    outs: dict[str, str] = {}
    comment = ""
    if m["sym"] in funcs:
        units, outs, comment = header_units(funcs[m["sym"]]["doc"])
    ins = []
    for _jtype, jname in m["params"]:
        snake = re.sub(r"([A-Z])", lambda x: "_" + x.group(1).lower(), jname)
        unit = units.get(snake)
        ins.append(f"`{jname}`" + (f" ({unit})" if unit else ""))
    forms = ["`Double`"]
    if any(x["params"] and x["params"][0][0] in ("float", "float[]") for x in meths):
        forms.append("`Float`")
    if any(x["params"] and x["params"][0][0] == "Measured" for x in meths):
        forms.append("`Measured` with a standard deviation")
    if any(x["name"].endswith("Propagate") for x in meths):
        forms.append("arrays with `Propagate`")
    if outs:
        res = "; ".join(f"`{camel(k.removeprefix('out_'))}` ({v})" for k, v in outs.items())
    else:
        res = comment or first["ret"]
    ret = m["ret"].split(".")[-1] if first["ret"][0].isupper() else ""
    return (f"| `{base}` | {', '.join(ins) or 'none'} | {res}{' (' + ret + ')' if ret else ''} "
            f"| {', '.join(forms)} |")


def build_table(parsed: dict[str, list[dict]], funcs: dict[str, dict]) -> str:
    """Return the function table of the page and the function sections."""
    rows = ["| Function | Inputs, with units | Result, with unit | Forms |",
            "|---|---|---|---|"]
    for cls, _ in CLASSES:
        groups: dict[str, list[dict]] = {}
        for m in parsed[cls]:
            if not m["name"].endswith("Propagate"):
                groups.setdefault(m["name"], []).append(m)
        for base, meths in groups.items():
            extra = [m for m in parsed[cls] if m["name"] == base + "Propagate"]
            rows.append(row_of(base, meths + extra, funcs))
    return "\n".join(rows)


def build_sections() -> str:
    """Return the function sections of the page, with the exact plain words."""
    words = plain_words()
    names = set()
    for f in ("src/si.rs", "src/ip.rs"):
        names |= {n for n in re.findall(r"^pub fn (\w+)", read(ROOT / f), re.MULTILINE)
                  if not n.endswith("_u")}
    out = [f"### `{camel(n)}`\n\n{words[n]}\n" for n in sorted(names) if n in words]
    return "\n".join(out)


def page_text(table: str, sections: str) -> str:
    """Return the page with the generated parts between the markers."""
    text = read(PAGE)
    head, rest = text.split(BEGIN, 1)
    tail = rest.split(END, 1)[1]
    return f"{head}{BEGIN}\n\n{table}\n\n{sections}\n{END}{tail}"


def extract_example(dest: Path) -> None:
    """Write the example of the page and its expected output into dest."""
    text = read(PAGE)
    code = re.search(r"```kotlin\n(.*?)```", text, re.DOTALL)
    want = re.search(r"Output:\n\n```text\n(.*?)```", text, re.DOTALL)
    if not code or not want:
        message = "kotlin/README.md has no example or no output block"
        raise SystemExit(message)
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "Example.kt").write_text(code.group(1), encoding="utf-8")
    (dest / "expected.txt").write_text(want.group(1), encoding="utf-8")


def main(argv: list[str]) -> int:
    """Write the generated files, or check them with --check."""
    if len(argv) == 3 and argv[1] == "--extract-example":
        extract_example(Path(argv[2]))
        return 0
    funcs = header_functions()
    files, parsed = build_wrappers()
    covered = covered_symbols(parsed)
    outputs = {OUT / n: t for n, t in files.items()}
    outputs[TSV] = build_tsv(funcs, covered)
    if PAGE.exists() and BEGIN in read(PAGE):
        outputs[PAGE] = page_text(build_table(parsed, funcs), build_sections())
    bad = [str(p.relative_to(ROOT)) for p, t in outputs.items()
           if not p.exists() or read(p) != t]
    if "--check" in argv:
        if bad:
            sys.stderr.write("gen_kotlin.py: out of date: " + ", ".join(bad) + "\n")
            return 1
        return 0
    OUT.mkdir(parents=True, exist_ok=True)
    for p, t in outputs.items():
        p.write_text(t, encoding="utf-8")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
