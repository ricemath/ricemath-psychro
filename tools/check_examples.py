"""Check the examples files docs/examples/*.md of the site.

Run from anywhere: python3 -I tools/check_examples.py [--dir DIR] [--self-test]

Each examples file has the format of docs/examples/README.md. For each fenced block with the
info string `<lang> run`, the checker reads the `text output` block right after it, runs the
program with the toolchain of tools/gate.sh and the crate's own built library, and compares the
standard output with the output block (line ends trimmed). A language without a runtime in the
gate (Excel, Excel XLL and any other) is checked through the same call in Rust. The checker
prints one line for each block and exits 1 on any failure or format error.
"""

from __future__ import annotations

import argparse
import os
import re
import shutil
import subprocess
import sys
import tempfile
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "examples-check"

# (section heading, run block tag), in the order of the format.
LANGUAGES = [
    ("Rust", "rust"),
    ("C", "c"),
    ("Python", "python"),
    ("JavaScript", "js"),
    ("Go", "go"),
    ("Perl", "perl"),
    ("MATLAB", "matlab"),
    ("Excel", "excel"),
    ("Excel XLL", "xll"),
    ("Ada", "ada"),
]
TAG_OF = dict(LANGUAGES)
SUBSECTIONS = ["Get a result", "Read an error", "Use f32"]
REQUIRED_SUBSECTIONS = SUBSECTIONS[:2]
# Languages that the gate runs with their own toolchain. The others go through Rust.
NATIVE = {"rust", "c", "python", "js", "go"}
TIMEOUT = 300
FENCE = re.compile(r"^```(.*)$")
NUMBER = re.compile(r"[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?")


@dataclass
class Block:
    """One run block, its expected output and where it is."""

    path: Path
    language: str
    tag: str
    subsection: str
    line: int
    code: str
    expected: str | None
    index: int = 0
    result: str = ""
    detail: str = ""


@dataclass
class Report:
    """The lines to print and the failure count."""

    lines: list[str] = field(default_factory=list)
    failures: int = 0

    def add(self, text: str, *, ok: bool) -> None:
        """Record one result line."""
        self.lines.append(text)
        if not ok:
            self.failures += 1


def rel(path: Path) -> str:
    """Path relative to the repository root, if it is under it."""
    try:
        return str(path.resolve().relative_to(ROOT))
    except ValueError:
        return str(path)


def sentences(text: str) -> int:
    """Count the sentences of a paragraph (a full stop at a word end)."""
    return len(re.findall(r"[.!?](?:\s|$)", text.strip()))


def parse(path: Path, report: Report) -> list[Block]:  # noqa: C901, PLR0912, PLR0915
    """Read one examples file, check its format and return its run blocks."""
    lines = path.read_text(encoding="utf-8").splitlines()
    errors: list[str] = []
    blocks: list[Block] = []
    name = path.stem
    if not lines or lines[0] != f"# {name}":
        errors.append(f"line 1 is not '# {name}'")
    # The introduction: the text before the first language heading.
    intro_end = next((i for i, x in enumerate(lines) if x.startswith("## ")), len(lines))
    intro = " ".join(x for x in lines[1:intro_end] if x.strip())
    if not 2 <= sentences(intro) <= 4:
        errors.append("the introduction does not have two to four sentences")
    order = [h for h, _ in LANGUAGES]
    last_lang = -1
    language = None
    subsection = None
    seen: dict[str, list[str]] = {}
    sub_state: dict[tuple[str, str], int] = {}
    sub_text: dict[tuple[str, str], bool] = {}
    i = intro_end
    while i < len(lines):
        line = lines[i]
        fence = FENCE.match(line)
        if line.startswith("## "):
            language = line[3:].strip()
            subsection = None
            if language not in order:
                errors.append(f"line {i + 1}: unknown language section '{language}'")
                language = None
            elif order.index(language) <= last_lang:
                errors.append(f"line {i + 1}: section '{language}' is out of order or repeated")
            else:
                last_lang = order.index(language)
                seen[language] = []
        elif line.startswith("### "):
            subsection = line[4:].strip()
            if language is None:
                errors.append(f"line {i + 1}: '{line}' is outside a language section")
            elif subsection not in SUBSECTIONS:
                errors.append(f"line {i + 1}: unknown subsection '{subsection}'")
                subsection = None
            else:
                done = seen[language]
                if subsection in done or any(
                    SUBSECTIONS.index(s) > SUBSECTIONS.index(subsection) for s in done
                ):
                    errors.append(f"line {i + 1}: subsection '{subsection}' is out of order")
                done.append(subsection)
        elif fence:
            info = fence.group(1).strip()
            end = next((j for j in range(i + 1, len(lines)) if lines[j] == "```"), None)
            if end is None:
                errors.append(f"line {i + 1}: fenced block has no end")
                break
            body = "\n".join(lines[i + 1 : end]) + "\n"
            if info.endswith(" run"):
                tag = info[: -len(" run")]
                if language is None or subsection is None:
                    errors.append(f"line {i + 1}: run block is outside a subsection")
                elif TAG_OF[language] != tag:
                    errors.append(f"line {i + 1}: run block '{info}' in section {language}")
                key = (language or "?", subsection or "?")
                if sub_state.get(key):
                    errors.append(f"line {i + 1}: second run block in {key[0]} / {key[1]}")
                sub_state[key] = 1
                # The output block must come right after (blank lines allowed).
                k = end + 1
                while k < len(lines) and not lines[k].strip():
                    k += 1
                expected = None
                if k < len(lines) and lines[k] == "```text output":
                    oend = next((j for j in range(k + 1, len(lines)) if lines[j] == "```"), None)
                    if oend is not None:
                        expected = "\n".join(lines[k + 1 : oend]) + "\n"
                        end = oend
                blocks.append(
                    Block(path, language or "?", tag, subsection or "?", i + 1, body, expected)
                )
            elif info == "text output":
                errors.append(f"line {i + 1}: output block without a run block before it")
            i = end
        elif line.strip() and language and subsection:
            sub_text[(language, subsection)] = True
        i += 1
    if not seen:
        errors.append("the file has no language section")
    for lang, done in seen.items():
        errors.extend(
            f"section {lang} has no '### {need}'"
            for need in REQUIRED_SUBSECTIONS
            if need not in done
        )
        for sub in done:
            if not sub_state.get((lang, sub)):
                errors.append(f"{lang} / {sub} has no run block")
            if not sub_text.get((lang, sub)):
                errors.append(f"{lang} / {sub} has no sentence before its run block")
    for e in errors:
        report.add(f"{rel(path)}: FORMAT FAIL: {e}", ok=False)
    for n, b in enumerate(blocks, 1):
        b.index = n
    return blocks


def run(cmd: list[str], cwd: Path, env: dict[str, str] | None = None) -> tuple[int, str, str]:
    """Run a command; return the exit code, standard output and standard error."""
    try:
        p = subprocess.run(  # noqa: S603
            cmd, cwd=cwd, env=env, capture_output=True, text=True, timeout=TIMEOUT, check=False
        )
    except (OSError, subprocess.TimeoutExpired) as exc:
        return 127, "", str(exc)
    return p.returncode, p.stdout, p.stderr


def first_line(text: str) -> str:
    """Return the first line of a text that is not empty."""
    return next((x.strip() for x in text.splitlines() if x.strip()), "(no text)")


def cargo_build(args: list[str]) -> str:
    """Build a part of the workspace; return an error text or an empty text."""
    code, _, err = run(["cargo", "build", "--offline", "--quiet", "-j", "2", *args], ROOT)
    return "" if code == 0 else f"cargo build {' '.join(args)} failed: {first_line(err)}"


def rust_crate(blocks: list[tuple[Block, str]]) -> dict[int, tuple[int, str, str]]:
    """Build Rust programs as bins of one temporary crate and run each one."""
    crate = WORK / "rust"
    shutil.rmtree(crate, ignore_errors=True)
    (crate / "src" / "bin").mkdir(parents=True)
    (crate / "Cargo.toml").write_text(
        '[package]\nname = "examples-check"\nversion = "0.0.0"\nedition = "2021"\n'
        "publish = false\n\n[dependencies]\n"
        f'ricemath-psychro = {{ path = "{ROOT.as_posix()}" }}\n\n[workspace]\n',
        encoding="utf-8",
    )
    for n, (_, code) in enumerate(blocks):
        (crate / "src" / "bin" / f"b{n}.rs").write_text(code, encoding="utf-8")
    env = dict(os.environ, CARGO_TARGET_DIR=str(WORK / "rust-target"))
    code, _, err = run(["cargo", "build", "--offline", "--quiet", "-j", "2", "--bins"], crate, env)
    results = {}
    for n in range(len(blocks)):
        exe = WORK / "rust-target" / "debug" / f"b{n}"
        if code != 0 or not exe.exists():
            results[n] = (1, "", f"cargo build failed: {first_line(err)}")
        else:
            results[n] = run([str(exe)], crate)
    return results


def run_native(blocks: list[Block]) -> None:  # noqa: C901
    """Run the blocks of the languages that the gate has."""
    capi = ROOT / "target" / "release"
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "ricemath_psychro_wasm.wasm"
    tags = {b.tag for b in blocks}
    prereq = {}
    if tags & {"c", "python"}:
        prereq["c"] = prereq["python"] = cargo_build(["--release", "-p", "ricemath-psychro-capi"])
    if "js" in tags:
        prereq["js"] = cargo_build(
            ["--release", "--target", "wasm32-unknown-unknown", "-p", "ricemath-psychro-wasm"]
        )
    rust = [b for b in blocks if b.tag == "rust"]
    for b, res in zip(rust, rust_crate([(b, b.code) for b in rust]).values(), strict=True):
        compare(b, res)
    gomod = WORK / "go"
    if "go" in tags:
        shutil.rmtree(gomod, ignore_errors=True)
        gomod.mkdir(parents=True)
        (gomod / "go.mod").write_text(
            "module examplescheck\n\ngo 1.24\n\n"
            "require github.com/ricemath/ricemath-psychro-rust/go v0.0.0\n\n"
            "replace github.com/ricemath/ricemath-psychro-rust/go => "
            f"{(ROOT / 'go').as_posix()}\n",
            encoding="utf-8",
        )
    for n, b in enumerate(blocks):
        if b.tag == "rust":
            continue
        if prereq.get(b.tag):
            compare(b, (1, "", prereq[b.tag]))
            continue
        d = WORK / f"{b.tag}-{n}"
        shutil.rmtree(d, ignore_errors=True)
        d.mkdir(parents=True)
        if b.tag == "c":
            src, exe = d / "main.c", d / "main"
            src.write_text(b.code, encoding="utf-8")
            cc = [
                "cc", "-std=c99", "-Wall", "-Wextra", "-Werror", "-pedantic",
                "-I", str(ROOT / "capi" / "generated"), str(src),
                str(capi / "libricemath_psychro_capi.a"),
                "-ldl", "-lpthread", "-lm", "-o", str(exe),
            ]  # fmt: skip
            code, _, err = run(cc, d)
            res = run([str(exe)], d) if code == 0 else (code, "", f"cc failed: {first_line(err)}")
            compare(b, res)
        elif b.tag == "python":
            (d / "main.py").write_text(b.code, encoding="utf-8")
            env = dict(
                os.environ,
                PYTHONPATH=str(ROOT / "python"),
                PYTHONDONTWRITEBYTECODE="1",
                RICEMATH_PSYCHRO_LIB=str(capi / "libricemath_psychro_capi.so"),
            )
            compare(b, run([sys.executable, "main.py"], d, env))
        elif b.tag == "js":
            (d / "main.mjs").write_text(b.code, encoding="utf-8")
            shutil.copy(ROOT / "wasm" / "js" / "psychro.js", d / "psychro.js")
            compare(b, run(["node", "main.mjs", str(wasm)], d))
        elif b.tag == "go":
            prog = gomod / f"b{n}"
            prog.mkdir()
            (prog / "main.go").write_text(b.code, encoding="utf-8")
            env = dict(os.environ, GOTOOLCHAIN="local", GOPROXY="off", GOWORK="off", GOFLAGS="")
            compare(b, run(["go", "run", f"./b{n}"], gomod, env))


FORMULA = re.compile(r"=\s*([A-Za-z_][\w.]*)\s*\(([^()]*)\)")


def run_via_rust(blocks: list[Block]) -> None:
    """Check formula blocks (no runtime in the gate) through the same call in Rust."""
    programs: list[tuple[Block, str]] = []
    for b in blocks:
        m = FORMULA.search(b.code)
        if not m:
            b.result, b.detail = "FAIL", "no formula =NAME(inputs) found in the run block"
            continue
        name = m.group(1).rsplit(".", 1)[-1].lower()
        for prefix in ("rm_psychro_", "psychro_", "psy_"):
            name = name.removeprefix(prefix)
        module = "si"
        for suffix, mod in (("_ip_f32", "ip32"), ("_si_f32", "si32"), ("_ip", "ip"), ("_si", "si")):
            if name.endswith(suffix):
                name, module = name[: -len(suffix)], mod
                break
        args = [a.strip() for a in m.group(2).split(",") if a.strip()]
        if not all(NUMBER.fullmatch(a) for a in args):
            b.result, b.detail = "FAIL", "a formula input is not a number"
            continue
        suffix = "_f32" if "32" in module else "_f64"
        call = f"ricemath_psychro::{module}::{name}({', '.join(a + suffix for a in args)})"
        programs.append((b, f'fn main() {{\n    println!("{{:?}}", {call});\n}}\n'))
    if not programs:
        return
    for (b, _), (code, out, err) in zip(programs, rust_crate(programs).values(), strict=True):
        if code != 0:
            b.result, b.detail = "FAIL", f"Rust call failed: {first_line(err)}"
            continue
        b.result, b.detail = numbers_match(b, out)


def numbers_match(b: Block, rust_out: str) -> tuple[str, str]:
    """Each number of the output block must equal a Rust value or an input, at its digits."""
    known = [float(x) for x in NUMBER.findall(rust_out)]
    known += [float(x) for x in NUMBER.findall(b.code)]
    for k, line in enumerate((b.expected or "").splitlines(), 1):
        for text in NUMBER.findall(line):
            shown = float(text)
            mant = text.lower().split("e")[0]
            decimals = len(mant.split(".")[1]) if "." in mant else 0
            exp = int(text.lower().split("e")[1]) if "e" in text.lower() else 0
            step = 10.0 ** (exp - decimals)
            if not any(abs(v - shown) <= step / 2 * (1 + 1e-9) for v in known):
                rust = first_line(rust_out)
                return "FAIL", f"output line {k}: {line.strip()!r} (Rust gives {rust})"
    return "PASS", ""


def compare(b: Block, res: tuple[int, str, str]) -> None:
    """Compare the program output with the output block."""
    code, out, err = res
    if code != 0:
        b.result, b.detail = "FAIL", f"exit code {code}: {first_line(err)}"
        return
    got = [x.rstrip() for x in out.rstrip("\n").splitlines()]
    want = [x.rstrip() for x in (b.expected or "").rstrip("\n").splitlines()]
    if got == want:
        b.result, b.detail = "PASS", ""
        return
    for k in range(max(len(got), len(want))):
        g = got[k] if k < len(got) else "(no line)"
        w = want[k] if k < len(want) else "(no line)"
        if g != w:
            b.result, b.detail = "FAIL", f"line {k + 1}: expected {w!r}, program printed {g!r}"
            return


def check(directory: Path) -> int:
    """Check every examples file of a folder; print the lines and return the exit code."""
    report = Report()
    files = sorted(p for p in directory.glob("*.md") if p.name != "README.md")
    if not files:
        report.add(f"{rel(directory)}: FAIL: no examples file", ok=False)
    blocks: list[Block] = []
    for path in files:
        for b in parse(path, report):
            if b.expected is None:
                b.result, b.detail = "FAIL", "the run block has no text output block after it"
            blocks.append(b)
    todo = [b for b in blocks if not b.result]
    WORK.mkdir(parents=True, exist_ok=True)
    run_native([b for b in todo if b.tag in NATIVE])
    run_via_rust([b for b in todo if b.tag not in NATIVE])
    for b in blocks:
        where = f"{rel(b.path)}: {b.language} block {b.index} ({b.subsection}, line {b.line})"
        result = b.result or "FAIL"
        detail = b.detail or ("" if b.result else "not run")
        report.add(f"{where}: {result}" + (f": {detail}" if detail else ""), ok=result == "PASS")
    for line in report.lines:
        print(line)
    print(f"{len(blocks)} blocks, {report.failures} failures")
    return 1 if report.failures else 0


SELF_TEST_FILE = """# demo

The demo is a test file. It prints one number.

## Python

### Get a result

Print a number.

```python run
print(1 + 1)
```

```text output
{output}
```

### Read an error

Print a text.

```python run
print("error")
```
{error_output}"""


def self_test() -> int:
    """Show that a good file passes, and a wrong or a missing output block fails."""
    cases = [
        ("good", "2", "\n```text output\nerror\n```\n", 0, "PASS"),
        ("wrong output", "3", "\n```text output\nerror\n```\n", 1, "line 1: expected '3'"),
        ("missing output", "2", "", 1, "has no text output block"),
    ]
    failed = 0
    WORK.mkdir(parents=True, exist_ok=True)
    for label, output, error_output, want_code, want_text in cases:
        with tempfile.TemporaryDirectory(dir=WORK) as tmp:
            Path(tmp, "demo.md").write_text(
                SELF_TEST_FILE.format(output=output, error_output=error_output), encoding="utf-8"
            )
            p = subprocess.run(  # noqa: S603
                [sys.executable, "-I", __file__, "--dir", tmp],
                capture_output=True, text=True, timeout=TIMEOUT, check=False,
            )  # fmt: skip
            ok = p.returncode == want_code and want_text in p.stdout
            if want_code:
                ok = ok and "demo.md: Python block" in p.stdout
            print(f"self test {label}: {'PASS' if ok else 'FAIL'} (exit {p.returncode})")
            if not ok:
                print(p.stdout + p.stderr)
                failed += 1
    return 1 if failed else 0


def main() -> int:
    """Parse the arguments and run the check or the self test."""
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--dir", type=Path, default=ROOT / "docs" / "examples")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    return check(args.dir)


if __name__ == "__main__":
    sys.exit(main())
