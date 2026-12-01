"""Lint standard v1 checker (stdlib only).

Run: python3 -I tools/lint/check_lints.py [--self-test]
"""
import json
import re
import shutil
import subprocess
import sys
import tempfile
from collections.abc import Callable, Iterator
from pathlib import Path

SKIP = {"target", ".git", "node_modules"}
G = '{ level = "deny", priority = -1 }'
RUST = ["missing_docs", "missing_debug_implementations", "unreachable_pub", "trivial_casts",
        "trivial_numeric_casts", "unused_qualifications", "unsafe_op_in_unsafe_fn"]
CLIPPY = ["allow_attributes", "allow_attributes_without_reason", "cognitive_complexity",
          "dbg_macro", "expect_used", "float_cmp_const", "indexing_slicing",
          "lossy_float_literal", "multiple_unsafe_ops_per_block", "panic", "print_stderr",
          "print_stdout", "std_instead_of_core", "todo", "undocumented_unsafe_blocks",
          "unimplemented", "unreachable", "unwrap_used"]
TABLES = ("[workspace.lints.rust]\nrust_2018_idioms = " + G + "\n"
          + "".join(f'{n} = "deny"\n' for n in RUST)
          + "\n[workspace.lints.clippy]\nall = " + G + "\npedantic = " + G
          + '\nmany_single_char_names = "allow"\n' + "".join(f'{n} = "deny"\n' for n in CLIPPY))
TIDY_CHECKS = (
    "-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,"
    "-bugprone-easily-swappable-parameters,-readability-identifier-length,"
    "-readability-magic-numbers,-readability-math-missing-parentheses,"
    "-readability-uppercase-literal-suffix,-cert-err33-c,"
    "-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling"
)
RUFF_IGNORE = ('["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", '
               '"CPY001", "INP001", "S101", "T201"]')
TEXTS = {
    "tools/lint/clippy.toml": """cognitive-complexity-threshold = 20
too-many-lines-threshold = 80
too-many-arguments-threshold = 8
allow-unwrap-in-tests = true
allow-expect-in-tests = true
allow-panic-in-tests = true
allow-indexing-slicing-in-tests = true
allow-print-in-tests = true
""",
    "tools/lint/ruff.toml": (
        'line-length = 100\n\n[lint]\nselect = ["ALL"]\nignore = ' + RUFF_IGNORE + "\n"),
    "tools/lint/clang-tidy.yaml": (
        "Checks: '" + TIDY_CHECKS + "'\nWarningsAsErrors: '*'\nHeaderFilterRegex: 'capi/'\n"
        "CheckOptions:\n  readability-function-cognitive-complexity.Threshold: 20\n"
        "  readability-function-size.LineThreshold: 80\n"),
    ".cargo/config.toml": (
        '[env]\nCLIPPY_CONF_DIR = { value = "tools/lint", relative = true }\n'),
}
TSCONFIG = {
    "strict": True, "allowJs": True, "checkJs": True, "noEmit": True,
    "noUnusedLocals": True, "noUnusedParameters": True, "noImplicitReturns": True,
    "noFallthroughCasesInSwitch": True, "exactOptionalPropertyTypes": True,
    "noImplicitOverride": True, "target": "es2022", "lib": ["es2022", "dom"],
    "module": "nodenext", "moduleResolution": "nodenext", "types": [],
}
MARKERS = r"NOLINTNEXTLINE|NOLINT(?!NEXTLINE)|cppcheck-suppress|//nolint:"
EXPECT_RE = r"#!?\[\s*expect\s*\(((?:[^\]\"]|\"[^\"]*\")*)\)\s*\]"
ALLOW_RE = r"#!?\[\s*(?:cfg_attr\([^\]]*?)?allow\s*\("
MULTI = re.MULTILINE


def files(root: Path, suffixes: set[str]) -> Iterator[Path]:
    """Yield files under root with a given suffix, skipping SKIP folders."""
    for p in sorted(root.rglob("*")):
        if p.is_file() and p.suffix in suffixes and not SKIP & set(p.relative_to(root).parts):
            yield p


def norm(text: str) -> list[str]:
    """Drop blank and comment lines."""
    return [x for x in text.splitlines() if x.strip() and not x.lstrip().startswith("#")]


def read(p: Path) -> str:
    """Read text, empty when missing."""
    return p.read_text(encoding="utf-8", errors="replace") if p.exists() else ""


def rel(root: Path, p: Path) -> str:
    """Return the posix path relative to root."""
    return p.relative_to(root).as_posix()


def check_r1(root: Path) -> list[str]:
    """Check the workspace lint tables, member manifests and forbid(unsafe_code)."""
    faults = []
    if TABLES not in read(root / "Cargo.toml"):
        faults.append("Cargo.toml: [workspace.lints.*] tables differ from lint standard v1")
    for p in files(root, {".toml"}):
        if p.name != "Cargo.toml":
            continue
        t = read(p)
        if not re.search(r"^\[lints\]\nworkspace = true$", t, MULTI):
            faults.append(f"{rel(root, p)}: no [lints] workspace = true")
        if re.search(r"^\[lints\.", t, MULTI):
            faults.append(f"{rel(root, p)}: has a [lints.*] table")
    if "#![forbid(unsafe_code)]" not in read(root / "src/lib.rs"):
        faults.append("src/lib.rs: no #![forbid(unsafe_code)]")
    return faults


def check_r2(root: Path) -> list[str]:
    """Check the fixed config texts."""
    faults = [f"{n}: differs from lint standard v1" for n, text in TEXTS.items()
              if norm(read(root / n)) != norm(text)]
    try:
        ts = json.loads(read(root / "tools/lint/tsconfig.lint.json"))["compilerOptions"]
    except (ValueError, KeyError):
        ts = None
    if ts != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ")
    return faults


def count_rust(root: Path, p: Path, faults: list[str]) -> int:
    """Count expect names in one Rust file; record allow and reason faults."""
    t = read(p)
    if re.search(ALLOW_RE, t):
        faults.append(f"{rel(root, p)}: allow( lint attribute")
    n = 0
    for m in re.finditer(EXPECT_RE, t):
        body = m.group(1)
        if 'reason = "' not in body:
            faults.append(f'{rel(root, p)}: expect( without reason = "')
        n += len([x for x in body.split("reason")[0].split(",") if x.strip()])
    return n


def check_r3_r4(root: Path) -> tuple[list[str], int]:
    """Check allow, expect, noqa and the baseline counts."""
    faults: list[str] = []
    counts: dict[str, int] = {}
    for p in files(root, {".rs"}):
        n = count_rust(root, p, faults)
        if n:
            counts[rel(root, p)] = n
    for p in files(root, {".rs", ".c", ".h", ".js", ".mjs", ".go", ".cpp"}):
        n = len(re.findall(MARKERS, read(p)))
        if n:
            counts[rel(root, p)] = counts.get(rel(root, p), 0) + n
    tag = "# " + "noqa"
    faults.extend(f"{rel(root, p)}: {tag}" for p in files(root, {".py"}) if tag in read(p))
    base: dict[str, int] = {}
    for line in norm(read(root / "tools/lint/baseline.txt")):
        path, _, c = line.rpartition(" ")
        base[path] = int(c) if c.isdigit() else -1
    for path in sorted(set(base) | set(counts)):
        if base.get(path, 0) != counts.get(path, 0):
            faults.append(
                f"{path}: {counts.get(path, 0)} exceptions, baseline {base.get(path, 0)}")
    return faults, sum(counts.values())


def ruff_pairs(root: Path) -> set[tuple[str, str]]:
    """Return the (file, code) pairs that ruff reports."""
    pys = [rel(root, p) for d in ("tools", "tests") if (root / d).is_dir()
           for p in files(root / d, {".py"})]
    if not pys:
        return set()
    exe = shutil.which("ruff") or "ruff"
    cmd = [exe, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json",
           "--no-cache", *pys]
    r = subprocess.run(cmd, cwd=root, capture_output=True, text=True, check=False)
    return {(Path(d["filename"]).resolve().relative_to(root.resolve()).as_posix(), d["code"])
            for d in json.loads(r.stdout or "[]")}


def check_r5(root: Path) -> list[str]:
    """Check the ruff baseline file against the ruff result."""
    rb = read(root / "tools/lint/ruff-baseline.toml")
    head, sep, tail = rb.partition("[lint.extend-per-file-ignores]")
    faults = []
    if not sep or "[lint" in tail or norm(head) != ['extend = "ruff.toml"']:
        faults.append("tools/lint/ruff-baseline.toml: must hold only extend and "
                      "[lint.extend-per-file-ignores]")
    pairs = {(m.group(1), c) for m in re.finditer(r'^"([^"]+)"\s*=\s*\[([^\]]*)\]', tail, MULTI)
             for c in re.findall(r'"([^"]+)"', m.group(2))}
    if shutil.which("ruff"):
        found = ruff_pairs(root)
        if found != pairs:
            faults.append("tools/lint/ruff-baseline.toml: pairs differ from ruff "
                          f"({len(found)} found, {len(pairs)} listed)")
    return faults


def check(root: Path) -> tuple[list[str], int]:
    """Return (faults, baseline_count)."""
    f34, total = check_r3_r4(root)
    return check_r1(root) + check_r2(root) + f34 + check_r5(root), total


def main(root: Path) -> int:
    """Run the check and print the result."""
    faults, total = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


def mutate_allow(r: Path) -> None:
    """Add an allow attribute."""
    with (r / "src/lib.rs").open("a") as f:
        f.write("\n#[allow(dead_code)]\nfn selftest_x() {}\n")


def mutate_pedantic(r: Path) -> None:
    """Weaken the pedantic level."""
    p = r / "Cargo.toml"
    p.write_text(p.read_text().replace("pedantic = " + G, 'pedantic = "warn"'))


def mutate_expect(r: Path) -> None:
    """Add an unlisted expect."""
    (r / "src/selftest_unlisted.rs").write_text(
        '#[expect(clippy::unwrap_used, reason = "x")]\nfn f() {}\n')


def self_test(root: Path) -> int:
    """Copy the tree, expect pass, then expect a fail after each mutation."""
    cases: list[tuple[str, Callable[[Path], None] | None]] = [
        ("clean", None), ("allow", mutate_allow), ("pedantic", mutate_pedantic),
        ("expect", mutate_expect)]
    ok = True
    with tempfile.TemporaryDirectory() as tmp:
        for name, mut in cases:
            dst = Path(tmp) / name
            shutil.copytree(root, dst, ignore=shutil.ignore_patterns(*SKIP))
            if mut:
                mut(dst)
            faults, _ = check(dst)
            if bool(faults) != (mut is not None):
                print(f"check_lints: self-test: case {name} gave "
                      f"{'faults' if faults else 'no fault'}")
                ok = False
    if ok:
        print("lint standard v1 self-test: ok")
    return 0 if ok else 1


if __name__ == "__main__":
    ROOT = Path(__file__).resolve().parent.parent.parent
    sys.exit(self_test(ROOT) if sys.argv[1:] == ["--self-test"] else main(ROOT))
