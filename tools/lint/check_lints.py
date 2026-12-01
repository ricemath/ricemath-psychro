"""Lint standard v1 checker (stdlib only). Run: python3 -I tools/lint/check_lints.py [--self-test]."""
import json
import re
import shutil
import subprocess
import sys
import tempfile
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
    "tools/lint/ruff.toml": """line-length = 100

[lint]
select = ["ALL"]
ignore = ["D203", "D213", "COM812", "ISC001", "N802", "N803", "N806", "PLR2004", "CPY001", "INP001", "S101", "T201"]
""",
    "tools/lint/clang-tidy.yaml": """Checks: '-*,bugprone-*,cert-*,clang-analyzer-*,performance-*,portability-*,readability-*,-bugprone-easily-swappable-parameters,-readability-identifier-length,-readability-magic-numbers,-readability-math-missing-parentheses,-readability-uppercase-literal-suffix,-cert-err33-c,-clang-analyzer-security.insecureAPI.DeprecatedOrUnsafeBufferHandling'
WarningsAsErrors: '*'
HeaderFilterRegex: 'capi/'
CheckOptions:
  readability-function-cognitive-complexity.Threshold: 20
  readability-function-size.LineThreshold: 80
""",
    ".cargo/config.toml": """[env]
CLIPPY_CONF_DIR = { value = "tools/lint", relative = true }
""",
}
TSCONFIG = json.loads("""{"compilerOptions":{"strict":true,"allowJs":true,"checkJs":true,"noEmit":true,"noUnusedLocals":true,"noUnusedParameters":true,"noImplicitReturns":true,"noFallthroughCasesInSwitch":true,"exactOptionalPropertyTypes":true,"noImplicitOverride":true,"target":"es2022","lib":["es2022","dom"],"module":"nodenext","moduleResolution":"nodenext","types":[]}}""")["compilerOptions"]


def files(root, suffixes):
    """Yield files under root with a given suffix, skipping SKIP folders."""
    for p in sorted(root.rglob("*")):
        if p.is_file() and p.suffix in suffixes and not (SKIP & set(p.relative_to(root).parts)):
            yield p


def norm(text):
    """Drop blank and comment lines."""
    return [x for x in text.splitlines() if x.strip() and not x.lstrip().startswith("#")]


def read(p):
    """Read text, empty when missing."""
    return p.read_text(encoding="utf-8", errors="replace") if p.exists() else ""


def check(root):
    """Return (faults, baseline_count)."""
    faults = []
    rel = lambda p: p.relative_to(root).as_posix()
    # R1
    cargo = root / "Cargo.toml"
    if TABLES not in read(cargo):
        faults.append("Cargo.toml: [workspace.lints.*] tables differ from lint standard v1")
    for p in files(root, {".toml"}):
        if p.name != "Cargo.toml":
            continue
        t = read(p)
        if not re.search(r"^\[lints\]\nworkspace = true$", t, re.M):
            faults.append(f"{rel(p)}: no [lints] workspace = true")
        if re.search(r"^\[lints\.", t, re.M):
            faults.append(f"{rel(p)}: has a [lints.*] table")
    if "#![forbid(unsafe_code)]" not in read(root / "src/lib.rs"):
        faults.append("src/lib.rs: no #![forbid(unsafe_code)]")
    # R2
    for name, text in TEXTS.items():
        if norm(read(root / name)) != norm(text):
            faults.append(f"{name}: differs from lint standard v1")
    try:
        ts = json.loads(read(root / "tools/lint/tsconfig.lint.json"))["compilerOptions"]
    except (ValueError, KeyError):
        ts = None
    if ts != TSCONFIG:
        faults.append("tools/lint/tsconfig.lint.json: compilerOptions differ")
    # R3, R4
    counts = {}
    for p in files(root, {".rs"}):
        t = read(p)
        if re.search(r"allow\s*\(", re.sub(r"//[^\n]*", "", t)) and re.search(
                r"#!?\[\s*(?:cfg_attr\([^\]]*?)?allow\s*\(", t):
            faults.append(f"{rel(p)}: allow( lint attribute")
        n = 0
        for m in re.finditer(r"#!?\[\s*expect\s*\(((?:[^\]\"]|\"[^\"]*\")*)\)\s*\]", t):
            body = m.group(1)
            if 'reason = "' not in body:
                faults.append(f"{rel(p)}: expect( without reason = \"")
            names = body.split("reason")[0]
            n += len([x for x in names.split(",") if x.strip()])
        if n:
            counts[rel(p)] = counts.get(rel(p), 0) + n
    for p in files(root, {".rs", ".c", ".h", ".js", ".mjs", ".go", ".cpp"}):
        t = read(p)
        n = len(re.findall(r"NOLINTNEXTLINE|NOLINT(?!NEXTLINE)|cppcheck-suppress|//nolint:", t))
        if n:
            counts[rel(p)] = counts.get(rel(p), 0) + n
    for p in files(root, {".py"}):
        if "# " + "noqa" in read(p):
            faults.append(f"{rel(p)}: # noqa")
    base = {}
    for line in read(root / "tools/lint/baseline.txt").splitlines():
        if line.strip() and not line.startswith("#"):
            path, _, c = line.rpartition(" ")
            base[path] = int(c) if c.isdigit() else -1
    for path in sorted(set(base) | set(counts)):
        if base.get(path, 0) != counts.get(path, 0):
            faults.append(f"{path}: {counts.get(path, 0)} exceptions, baseline {base.get(path, 0)}")
    # R5
    rb = read(root / "tools/lint/ruff-baseline.toml")
    pairs = set()
    for m in re.finditer(r'^"([^"]+)"\s*=\s*\[([^\]]*)\]', rb.split("[lint.extend-per-file-ignores]")[-1], re.M):
        pairs |= {(m.group(1), c) for c in re.findall(r'"([^"]+)"', m.group(2))}
    body = rb.split("[lint.extend-per-file-ignores]")
    if len(body) != 2 or norm(body[0]) != ['extend = "ruff.toml"']:
        faults.append("tools/lint/ruff-baseline.toml: must hold only extend and [lint.extend-per-file-ignores]")
    if shutil.which("ruff"):
        pys = [rel(p) for d in ("tools", "tests") if (root / d).is_dir() for p in files(root / d, {".py"})]
        if pys:
            r = subprocess.run(["ruff", "check", "--config", "tools/lint/ruff.toml", "--output-format",
                                "json", "--no-cache", *pys], cwd=root, capture_output=True, text=True, check=False)
            found = {(Path(d["filename"]).resolve().relative_to(root.resolve()).as_posix(), d["code"])
                     for d in json.loads(r.stdout or "[]")}
            if found != pairs:
                faults.append(f"tools/lint/ruff-baseline.toml: pairs differ from ruff ({len(found)} found, {len(pairs)} listed)")
    return faults, sum(counts.values())


def main(root):
    """Run the check and print the result."""
    faults, total = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


def self_test(root):
    """Copy the tree, expect pass, then expect a fail after each mutation."""
    def mutate_allow(r):
        with (r / "src/lib.rs").open("a") as f:
            f.write("\n#[allow(dead_code)]\nfn selftest_x() {}\n")

    def mutate_pedantic(r):
        p = r / "Cargo.toml"
        p.write_text(p.read_text().replace("pedantic = " + G, 'pedantic = "warn"'))

    def mutate_expect(r):
        (r / "src/selftest_unlisted.rs").write_text(
            '#[expect(clippy::unwrap_used, reason = "x")]\nfn f() {}\n')
    ok = True
    with tempfile.TemporaryDirectory() as tmp:
        for name, mut in (("clean", None), ("allow", mutate_allow), ("pedantic", mutate_pedantic),
                          ("expect", mutate_expect)):
            dst = Path(tmp) / name
            shutil.copytree(root, dst, ignore=shutil.ignore_patterns(*SKIP))
            if mut:
                mut(dst)
            faults, _ = check(dst)
            if bool(faults) != (mut is not None):
                print(f"check_lints: self-test: case {name} gave {'faults' if faults else 'no fault'}")
                ok = False
    if ok:
        print("lint standard v1 self-test: ok")
    return 0 if ok else 1


if __name__ == "__main__":
    ROOT = Path(__file__).resolve().parent.parent.parent
    sys.exit(self_test(ROOT) if sys.argv[1:] == ["--self-test"] else main(ROOT))
