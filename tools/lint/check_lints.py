"""Lint standard v1 checker (stdlib only).

Run: python3 -I tools/lint/check_lints.py [--self-test]
"""
import json
import os
import re
import shutil
import sys
import tempfile
import tomllib
from collections.abc import Iterator
from pathlib import Path

SKIP = {"target", ".git", ".codegraph", "node_modules"}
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
EXPECT_RE = (r"#!?\[\s*(?:cfg_attr\((?:[^,()\]]|\([^()\]]*\))*,\s*)?expect\s*"
             r"\(((?:[^\]\"]|\"[^\"]*\")*)\)\s*\]")
ALLOW_RE = r"#!?\[\s*(?:cfg_attr\([^\]]*?)?allow\s*\("
MULTI = re.MULTILINE
UNSAFE_RE = r"expect\s*\(\s*unsafe_code"
SIMD_RE = (r'^#\[cfg\(feature = "simd"\)\]\s*'
           r"#\[(?:cfg_attr\(\s*(?:[^,()\]]|\([^()\]]*\))*,\s*)?expect\s*\(\s*unsafe_code,\s*"
           r'reason = "[^"]*"\s*\)(?:\s*\))?\]\s*mod simd;')


def files(root: Path, suffixes: set[str]) -> Iterator[Path]:
    """Yield files under root with a given suffix, skipping SKIP folders."""
    for p in sorted(root.rglob("*")):
        if p.is_file() and p.suffix in suffixes and not SKIP & set(p.relative_to(root).parts):
            yield p


def read(p: Path) -> str:
    """Read text, empty when missing."""
    return p.read_text(encoding="utf-8", errors="replace") if p.exists() else ""


def norm(text: str) -> list[str]:
    """Drop blank and comment lines."""
    return [x for x in text.splitlines() if x.strip() and not x.lstrip().startswith("#")]


def ruff_pairs(root: Path, pys: list[str]) -> set[tuple[str, str]]:
    """Return the (file, code) pairs that ruff reports (spawned without a shell)."""
    exe = shutil.which("ruff") or "ruff"
    argv = [exe, "check", "--config", "tools/lint/ruff.toml", "--output-format", "json",
            "--no-cache", *pys]
    with tempfile.TemporaryFile() as out:
        acts = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1)]
        old = Path.cwd()
        os.chdir(root)
        try:
            pid = os.posix_spawn(exe, argv, os.environ, file_actions=acts)
        finally:
            os.chdir(old)
        os.waitpid(pid, 0)
        out.seek(0)
        data = out.read().decode() or "[]"
    return {(Path(d["filename"]).resolve().relative_to(root.resolve()).as_posix(), d["code"])
            for d in json.loads(data)}


def unsafe_ok(root: Path) -> bool:
    """Forbid unsafe by default; permit exactly one feature-gated SIMD exception."""
    lib = read(root / "src/lib.rs")
    found = sum(len(re.findall(UNSAFE_RE, read(p))) for p in files(root / "src", {".rs"}))
    return ('#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]' in lib
            and '#![cfg_attr(feature = "simd", deny(unsafe_code))]' in lib
            and found == 1 and re.search(SIMD_RE, lib, MULTI) is not None)


def check_pyo3_lints(text: str, expected: dict) -> list[str]:
    """Require the excluded package to copy the workspace tables and forbid unsafe."""
    copied = {k: dict(v) for k, v in expected.items()}
    copied.setdefault("rust", {})["unsafe_code"] = "forbid"
    return ([] if tomllib.loads(text).get("lints") == copied else
            ["python/pyo3/Cargo.toml: copied lint tables differ"])


def check_config(root: Path) -> list[str]:
    """Check R1 and R2."""
    f: list[str] = []
    try:
        cargo = tomllib.loads(read(root / "Cargo.toml"))
        expected = tomllib.loads(TABLES)["workspace"]["lints"]
    except tomllib.TOMLDecodeError:
        cargo = {}
        expected = None
    if cargo.get("workspace", {}).get("lints") != expected or expected is None:
        f.append("Cargo.toml: [workspace.lints.*] tables differ from lint standard v1")
    for p in files(root, {".toml"}):
        t = read(p)
        if p.relative_to(root).as_posix() == "python/pyo3/Cargo.toml":
            f += check_pyo3_lints(t, expected or {})
            continue
        if p.name == "Cargo.toml" and not re.search(r"^\[lints\]\nworkspace = true$", t, MULTI):
            f.append(f"{p.relative_to(root).as_posix()}: no [lints] workspace = true")
        if p.name == "Cargo.toml" and re.search(r"^\[lints\.", t, MULTI):
            f.append(f"{p.relative_to(root).as_posix()}: has a [lints.*] table")
    if not unsafe_ok(root):
        f.append("src/lib.rs: unsafe policy must forbid by default and gate the mod simd exception")
    f += [f"{n}: differs from lint standard v1" for n, text in TEXTS.items()
          if norm(read(root / n)) != norm(text)]
    try:
        ts = json.loads(read(root / "tools/lint/tsconfig.lint.json"))["compilerOptions"]
    except (ValueError, KeyError):
        ts = None
    if ts != TSCONFIG:
        f.append("tools/lint/tsconfig.lint.json: compilerOptions differ")
    return f


def check_markers(root: Path) -> tuple[list[str], int]:
    """Check R3 and R4."""
    f: list[str] = []
    counts: dict[str, int] = {}
    for p in files(root, {".rs", ".c", ".h", ".js", ".mjs", ".go", ".cpp"}):
        t = read(p)
        n = len(re.findall(MARKERS, t))
        if p.suffix == ".rs":
            if re.search(ALLOW_RE, t):
                f.append(f"{p.relative_to(root).as_posix()}: allow( lint attribute")
            for m in re.finditer(EXPECT_RE, t):
                if 'reason = "' not in m.group(1):
                    f.append(f'{p.relative_to(root).as_posix()}: expect( without reason = "')
                n += len([x for x in m.group(1).split("reason")[0].split(",") if x.strip()])
        if n:
            counts[p.relative_to(root).as_posix()] = n
    tag = "# " + "noqa"
    f += [f"{p.relative_to(root).as_posix()}: {tag}"
          for p in files(root, {".py"}) if tag in read(p)]
    base: dict[str, int] = {}
    parts = sorted((root / "tools/lint/baseline.d").glob("*.txt"))
    text = "\n".join(read(x) for x in parts) or read(root / "tools/lint/baseline.txt")
    for line in norm(text):
        if line.startswith("-"):
            base.pop(line[1:], None)
        else:
            path, _, c = line.rpartition(" ")
            base[path] = int(c) if c.isdigit() else -1
    f += [f"{x}: {counts.get(x, 0)} exceptions, baseline {base.get(x, 0)}"
          for x in sorted(set(base) | set(counts)) if base.get(x, 0) != counts.get(x, 0)]
    return f, sum(counts.values())


def check_ruff(root: Path) -> list[str]:
    """Check R5."""
    f: list[str] = []
    pys = [p.relative_to(root).as_posix() for p in files(root, {".py"})
           if p.relative_to(root).parts[0] in ("tools", "tests")]
    rb = read(root / "tools/lint/ruff-baseline.toml")
    try:
        parsed = tomllib.loads(rb)
    except tomllib.TOMLDecodeError:
        parsed = {}
    if (set(parsed) != {"extend", "lint"}
            or parsed.get("extend") != "ruff.toml"
            or set(parsed.get("lint", {})) != {"extend-per-file-ignores"}):
        f.append("tools/lint/ruff-baseline.toml: unexpected configuration keys")
    head, sep, tail = rb.partition("[lint.extend-per-file-ignores]")
    if not sep or "[lint" in tail or norm(head) != ['extend = "ruff.toml"']:
        f.append("tools/lint/ruff-baseline.toml: must hold only extend and "
                 "[lint.extend-per-file-ignores]")
    pairs = {(m.group(1), c) for m in re.finditer(r'^"([^"]+)"\s*=\s*\[([^\]]*)\]', tail, MULTI)
             for c in re.findall(r'"([^"]+)"', m.group(2))}
    if pys and shutil.which("ruff") and ruff_pairs(root, pys) != pairs:
        f.append("tools/lint/ruff-baseline.toml: pairs differ from ruff")
    return f


def check(root: Path) -> tuple[list[str], int]:
    """Return (faults, baseline_count)."""
    fm, total = check_markers(root)
    return check_config(root) + fm + check_ruff(root), total


def self_test(root: Path) -> int:
    """Copy the tree, expect pass, then expect a fail after each mutation."""
    cases = ["clean", "old_policy", "no_forbid", "no_deny", "ungated",
             "allow", "pedantic", "expect", "second_unsafe", "no_simd"]
    expected = tomllib.loads(TABLES)["workspace"]["lints"]
    text = read(root / "python/pyo3/Cargo.toml")
    ok = bool(check_pyo3_lints(text.replace('unsafe_code = "forbid"',
                                           'unsafe_code = "warn"'), expected))
    with tempfile.TemporaryDirectory() as tmp:
        for name in cases:
            dst = Path(tmp) / name
            shutil.copytree(root, dst, ignore=shutil.ignore_patterns(*SKIP))
            if name in {"old_policy", "no_forbid", "no_deny", "ungated"}:
                c = dst / "src/lib.rs"
                text = c.read_text()
                forbid = '#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]'
                deny = '#![cfg_attr(feature = "simd", deny(unsafe_code))]'
                changes = {
                    "old_policy": text.replace(forbid, "").replace(deny, "#![deny(unsafe_code)]"),
                    "no_forbid": text.replace(forbid, ""),
                    "no_deny": text.replace(deny, ""),
                    "ungated": text.replace('#[cfg(feature = "simd")]', ""),
                }
                c.write_text(changes[name])
            elif name == "allow":
                with (dst / "src/lib.rs").open("a") as fh:
                    fh.write("\n#[allow(dead_code)]\nfn selftest_x() {}\n")
            elif name == "pedantic":
                c = dst / "Cargo.toml"
                c.write_text(c.read_text().replace("pedantic = " + G, 'pedantic = "warn"'))
            elif name == "expect":
                (dst / "src/selftest_unlisted.rs").write_text(
                    '#[expect(clippy::unwrap_used, reason = "x")]\nfn f() {}\n')
            elif name == "second_unsafe":
                with (dst / "src/batch.rs").open("a") as fh:
                    fh.write('\n#[expect(unsafe_code, reason = "x")]\nfn selftest_x() {}\n')
            elif name == "no_simd":
                c = dst / "src/lib.rs"
                c.write_text(c.read_text().replace("mod simd;", ""))
            faults, _ = check(dst)
            expected_faults = name != "clean"
            if bool(faults) != expected_faults:
                print(f"check_lints: self-test: case {name} gave "
                      f"{'faults' if faults else 'no fault'}")
                ok = False
    if ok:
        print("lint standard v1 self-test: ok")
    return 0 if ok else 1


def main(root: Path) -> int:
    """Run the check and print the result."""
    faults, total = check(root)
    for f in faults:
        print(f"check_lints: {f}")
    if faults:
        return 1
    print(f"lint standard v1: ok, {total} baseline exceptions")
    return 0


if __name__ == "__main__":
    ROOT = Path(__file__).resolve().parent.parent.parent
    sys.exit(self_test(ROOT) if sys.argv[1:] == ["--self-test"] else main(ROOT))
