"""Check the user pages of the repository (standard library only).

Run: python3 -I tools/check_pages.py [--self-test]
docs/pages/functions.md holds the plain words of each public function. A page with the line
<!-- user-page --> must have the Languages line, the footer, a Release notes section, no banned
text outside a last "## Technical notes" section, and the exact plain words of each function.
"""
import re
import sys
import tempfile
from pathlib import Path

BASE = "https://github.com/ricemath/ricemath-psychro/blob/main/"
UC = "docs/pages/under-construction.md"
_LIVE = [("Rust", "README.md"), ("Go", "go/README.md"), ("Python", "python/README.md"),
         ("JavaScript and TypeScript", "wasm/js/README.md"), ("C", "docs/c-api.md"),
         ("Ada", "docs/ada.md"), ("Excel", "docs/excel.md"),
         ("R", "r/README.md"), ("COBOL", "cobol/README.md"),
         ("C# and .NET", "csharp/README.md"), ("Perl", "docs/perl.md"),
         ("Java", "java/README.md"), ("Fortran", "fortran/README.md"),
         ("MATLAB and Octave", "docs/matlab.md")]
_PREP = [("Kotlin", "kotlin/README.md"), ("PHP", "php/README.md"),
         ("Swift", "swift/README.md"), ("Visual Basic", "vb/README.md")]
PREP_MARKER = "<!-- package: in preparation -->"
LANGUAGES_LINE = "**Languages:** " + " | ".join(
    [f"[{n}]({BASE}{p})" for n, p in _LIVE + _PREP])
OWN_LINES = {}
MARKER = "<!-- user-page -->"
FOOTER = (
    "---\n"
    "**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, "
    "who makes this library.\n\n"
    "Copyright (c) 2026 Kevin J. Rice. Licensed under the "
    f"[MIT licence]({BASE}LICENSE-MIT) or the "
    f"[Apache Licence 2.0]({BASE}LICENSE-APACHE), at your option.\n\n" + MARKER)
BANNED = ["factory-progress", "dev-0", "PLAN.md", "mutants", "lint standard", "fixture",
          "route O", "route X", "not yet published", "names no overlap"]
PAGES = ["README.md", "python/README.md", "wasm/js/README.md", "go/README.md",
         "r/README.md", "cobol/README.md", "java/README.md", "csharp/README.md",
         "fortran/README.md", "kotlin/README.md", "php/README.md", "swift/README.md",
         "vb/README.md"]
PLAIN = "**In plain words:**"
_IP_UNITS = re.compile(r"\b(degF|psi|lb/lb|ft|Btu)\b")
_SI_UNITS = re.compile(r"\b(degC|Pa|kg/kg|m|J)\b")
# Pages that are not full user pages yet: only the comfort and process functions are required.
EXTRA_ONLY = {"fortran/README.md"}
EXTRA_SRC = ("src/comfort.rs", "src/process.rs")
# Pages that must list the comfort and process functions too (section or "Not in this language").
STRICT = {"java/README.md", "csharp/README.md", "fortran/README.md", "go/README.md",
          "docs/ada.md", "docs/perl.md", "docs/matlab.md"}


def norm(name: str) -> str:
    """Return the name in lower case without underscores."""
    return name.replace("_", "").lower()


def public_names(root: Path, files: tuple = ("src/si.rs", "src/ip.rs")) -> set[str]:
    """Return the names of the public functions of the given source files (no _u names)."""
    names = set()
    for f in files:
        p = root / f
        if p.exists():
            src = p.read_text(encoding="utf-8")
            names |= {n for n in re.findall(r"^pub fn (\w+)", src, re.MULTILINE)
                      if not n.endswith("_u")}
    return names


def sections(text: str, known: set[str]) -> dict[str, str]:
    """Map normalised function name -> plain-words paragraph, for each header that names one."""
    found, cur = {}, None
    lines = text.split("\n")
    for i, line in enumerate(lines):
        if line.startswith("#"):
            tok = re.search(r"[A-Za-z_][A-Za-z0-9_]*", line.lstrip("#").replace("`", ""))
            key = norm(tok.group(0)) if tok else ""
            if key.startswith("new") and key[3:] in known:
                key = key[3:]
            if key.startswith("psychro") and key[7:] in known:
                key = key[7:]
            cur = key if key in known else None
            if cur:
                found.setdefault(cur, "")
        elif cur and line.startswith(PLAIN) and not found[cur]:
            para = [line]
            for nxt in lines[i + 1:]:
                if not nxt.strip():
                    break
                para.append(nxt)
            found[cur] = "\n".join(para)
    return found


def check(root: Path) -> list[str]:
    """Return the faults of all user pages under root."""
    errs, names = [], public_names(root)
    extra = {norm(n) for n in public_names(root, EXTRA_SRC)}
    known = {norm(n) for n in names} | extra
    ref_file = root / "docs/pages/functions.md"
    if not ref_file.exists():
        return ["docs/pages/functions.md: missing"]
    ref = sections(ref_file.read_text(encoding="utf-8"), known)
    errs += [f"docs/pages/functions.md: no '### {n}' header with In plain words"
             for n in sorted(names) if not ref.get(norm(n))]
    errs += [f"docs/pages/functions.md: no '### {n}' header with In plain words"
             for n in sorted(extra) if not ref.get(n)]
    pages = PAGES + [p for _, p in _LIVE + _PREP]
    pages += sorted(str(p.relative_to(root)) for pat in ("docs/*.md", "docs/pages/*.md")
                    for p in root.glob(pat))
    for rel in dict.fromkeys(pages):
        path = root / rel
        required = rel in dict(_LIVE + _PREP).values()
        if not path.exists():
            folder = rel.split("/")[0]
            if folder == "docs":
                folder = Path(rel).stem.replace("c-api", "capi")
            present = (root / folder).is_dir()
            present |= rel == "README.md" and (root / "Cargo.toml").is_file()
            if required and present:
                errs.append(f"{rel}: language page is missing")
            continue
        text = path.read_text(encoding="utf-8")
        if MARKER not in text.split("\n"):
            if required:
                errs.append(f"{rel}: the user-page marker is missing")
            if rel in STRICT:
                errs += coverage_errors(rel, text, known, ref, extra)
            continue
        errs += page_errors(rel, text, known, ref, extra)
    return errs


_REGISTRY_ABSENCE_RE = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)


def registry_absence_errors(rel: str, text: str) -> list[str]:
    """Fail when a user page says a package is not on/in a registry."""
    for lineno, line in enumerate(text.splitlines(), 1):
        if line.lstrip().startswith("|"):
            continue
        if _REGISTRY_ABSENCE_RE.search(line):
            return [f"{rel}:{lineno}: must not say package is not on/in a registry"]
    return []


def page_errors(rel: str, text: str, known: set[str], ref: dict[str, str],
                extra: frozenset[str] | set[str] = frozenset()) -> list[str]:
    """Return the faults of one user page."""
    errs = registry_absence_errors(rel, text)
    """Return the faults of one page."""
    errs = []
    if OWN_LINES.get(rel, LANGUAGES_LINE) not in text:
        errs.append(f"{rel}: the Languages line is missing or changed")
    if FOOTER not in text:
        errs.append(f"{rel}: the footer text is missing or changed")
    if rel not in ("docs/pages/functions.md", UC) and "\n## Release notes" not in "\n" + text:
        errs.append(f"{rel}: the '## Release notes' section is missing")
    body = text.split("\n## Technical notes", 1)[0]
    errs += [f"{rel}: banned text '{w}'" for w in BANNED if w in body]
    if rel == UC or PREP_MARKER in text.split("\n"):
        return errs
    errs += unit_form_errors(rel, text)
    return errs + coverage_errors(rel, text, known, ref, extra)


def unit_form_errors(rel: str, text: str) -> list[str]:
    """Return faults where a line pairs an IP unit with 'SI form' or an SI unit with 'IP form'."""
    errs = []
    for i, line in enumerate(text.splitlines(), 1):
        has_si_form = "SI form" in line
        has_ip_form = bool(re.search(r"IP form(?!:)", line))
        if has_si_form and has_ip_form:
            continue
        if has_si_form and _IP_UNITS.search(line):
            errs.append(f"{rel}:{i}: IP unit next to 'SI form'")
        if has_ip_form and _SI_UNITS.search(line):
            errs.append(f"{rel}:{i}: SI unit next to 'IP form'")
    return errs


def coverage_errors(rel: str, text: str, known: set[str], ref: dict[str, str],
                    extra: frozenset[str] | set[str] = frozenset()) -> list[str]:
    """Return the faults in the function sections of one page."""
    errs = []
    mine = sections(text, known)
    skipped = set()
    for m in re.finditer(r"^Not in this language:(.*)$", text, re.MULTILINE):
        skipped |= {norm(x) for x in re.findall(r"[A-Za-z_][A-Za-z0-9_]*", m.group(1))}
    for key, para in mine.items():
        if rel != "docs/pages/functions.md" and para != ref.get(key):
            errs.append(f"{rel}: the In plain words paragraph of '{key}' differs from functions.md")
    required = known if rel in STRICT else known - extra
    if rel in EXTRA_ONLY:
        required = extra
    if rel != "docs/pages/functions.md":
        errs += [f"{rel}: no section for '{k}' and no 'Not in this language' line"
                 for k in sorted(required - set(mine) - skipped)]
    return errs


def self_test() -> None:
    """Run each fault case on a temporary copy of the layout."""
    plain = f"{PLAIN} Tells you how long to cut a rafter."
    fn = f"## G\n\n### rafter_length\n\n{plain}\n\n**Inputs:** x\n"
    good = (f"# T\n\n{LANGUAGES_LINE}\n\n### RafterLength\n\n{plain}\n\n"
            f"## Release notes\n\nNone.\n\n## Technical notes\n\nfixture\n\n{FOOTER}\n")
    cases = {
        "good": (good, 0, ""),
        "missing marker": (good.replace(MARKER, ""), 1, "marker"),
        "missing section": (good.replace("### RafterLength", "### Other"), 1, "no section"),
        "changed words": (good.replace("how long", "how far"), 1, "differs"),
        "missing footer": (good.replace(FOOTER, MARKER), 1, "footer"),
        "missing languages": (good.replace(LANGUAGES_LINE, ""), 1, "Languages"),
        "no release notes": (good.replace("## Release notes", "## Other"), 1, "Release notes"),
        "banned text": (good.replace("None.", "See PLAN.md."), 1, "banned"),
        "not in language": (good.replace("### RafterLength", "### Other")
                            + "\nNot in this language: rafterLength\n", 0, ""),
        "wrong unit form": (good.replace("**Inputs:** x", "- `t`: in degF (SI form).")
                            if "**Inputs:** x" in good
                            else good.replace(plain, f"{plain}\n\n- `t`: in degF (SI form)."),
                            1, "SI form"),
    }
    for label, (page, count, word) in cases.items():
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, body in (("src/si.rs", "pub fn rafter_length(a: f64) {}\n"),
                              ("docs/pages/functions.md", fn), ("go/README.md", page)):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(body, encoding="utf-8")
            errs = [e for e in check(root) if not e.startswith("docs/pages/functions.md")]
            ok = len(errs) == count and all("go/README.md" in e and word in e for e in errs)
            if not ok:
                sys.exit(f"self-test failed: {label}: {errs}")
    strict_self_test(good, fn, plain)
    prep_self_test(good)
    registry_absence_self_test(good)
    print("check_pages self-test: ok")


def registry_absence_self_test(good: str) -> None:
    """Check that a page saying 'not on NuGet yet' fails and names the page."""
    bad = good.replace("## Release notes", "The package is not on NuGet yet.\n\n## Release notes")
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        for rel, body in (("src/si.rs", "pub fn rafter_length(a: f64) {}\n"),
                          ("docs/pages/functions.md", good), ("go/README.md", bad)):
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(body, encoding="utf-8")
        errs = [e for e in check(root) if e.startswith("go/README.md")]
        if not errs or not any("not on/in a registry" in e for e in errs):
            sys.exit(f"self-test failed: registry_absence: {errs}")


def prep_self_test(good: str) -> None:
    """Check that a page in preparation needs no functions, and a released one does."""
    head = good.split("### RafterLength", 1)[0]
    tail = "## Release notes\n\nNo release yet.\n\n" + FOOTER + "\n"
    for label, marker, count in (("in preparation", PREP_MARKER + "\n\n", 0), ("released", "", 1)):
        page = head + marker + tail
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, body in (("src/si.rs", "pub fn rafter_length(a: f64) {}\n"),
                              ("docs/pages/functions.md", good), ("kotlin/README.md", page)):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(body, encoding="utf-8")
            errs = [e for e in check(root) if e.startswith("kotlin/README.md")]
            if len(errs) != count:
                sys.exit(f"self-test failed: {label}: {errs}")


def strict_self_test(good: str, fn: str, plain: str) -> None:
    """Check that a function has a section or is on the Not-in-this-language line."""
    ref = fn + f"\n### bend_angle\n\n{plain}\n"
    for label, page, count in (
            ("strict missing", good, 1),
            ("strict listed", good + "\nNot in this language: bend_angle\n", 0),
            ("strict section",
             good.replace("## Release notes", f"### BendAngle\n\n{plain}\n\n## Release notes"), 0)):
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for rel, body in (("src/si.rs", "pub fn rafter_length(a: f64) {}\n"),
                              ("src/comfort.rs",
                               "pub fn bend_angle(a: f64) {}\npub fn bend_angle_u(a: f64) {}\n"),
                              ("docs/pages/functions.md", ref), ("go/README.md", page)):
                (root / rel).parent.mkdir(parents=True, exist_ok=True)
                (root / rel).write_text(body, encoding="utf-8")
            errs = [e for e in check(root) if e.startswith("go/README.md")]
            if len(errs) != count:
                sys.exit(f"self-test failed: {label}: {errs}")
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        for rel, body in (("src/si.rs", "pub fn rafter_length(a: f64) {}\n"),
                          ("src/comfort.rs", "pub fn bend_angle(a: f64) {}\n"),
                          ("docs/pages/functions.md", ref),
                          ("fortran/README.md", f"# F\n\n### psychro_rafter_length\n\n{plain}\n")):
            (root / rel).parent.mkdir(parents=True, exist_ok=True)
            (root / rel).write_text(body, encoding="utf-8")
        errs = [e for e in check(root) if e.startswith("fortran/README.md")]
        if (len(errs) != 2 or not any("bendangle" in e for e in errs)
                or not any("user-page marker" in e for e in errs)):
            sys.exit(f"self-test failed: page without marker: {errs}")


def main() -> None:
    """Check the pages, or run the self-test."""
    if "--self-test" in sys.argv[1:]:
        self_test()
        return
    root = Path(__file__).resolve().parent.parent
    errs = check(root)
    for e in errs:
        print("ERROR:", e, file=sys.stderr)
    if errs:
        sys.exit(1)
    print("check_pages: ok")


if __name__ == "__main__":
    main()
