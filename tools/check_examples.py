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
import signal
import sys
import tempfile
import time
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


class Parser:
    """Read one examples file line by line and collect its run blocks and format errors."""

    def __init__(self, path: Path) -> None:
        """Read the file."""
        self.path = path
        self.lines = path.read_text(encoding="utf-8").splitlines()
        self.errors: list[str] = []
        self.blocks: list[Block] = []
        self.last_lang = -1
        self.language: str | None = None
        self.subsection: str | None = None
        self.seen: dict[str, list[str]] = {}
        self.has_run: set[tuple[str, str]] = set()
        self.has_text: set[tuple[str, str]] = set()

    def intro(self) -> int:
        """Check the title and the introduction; return the line of the first section."""
        name = self.path.stem
        if not self.lines or self.lines[0] != f"# {name}":
            self.errors.append(f"line 1 is not '# {name}'")
        end = next((i for i, x in enumerate(self.lines) if x.startswith("## ")), len(self.lines))
        text = " ".join(x for x in self.lines[1:end] if x.strip())
        if not 2 <= sentences(text) <= 4:
            self.errors.append("the introduction does not have two to four sentences")
        return end

    def language_heading(self, i: int, line: str) -> None:
        """Handle a '## <Language>' line."""
        order = [h for h, _ in LANGUAGES]
        self.language = line[3:].strip()
        self.subsection = None
        if self.language not in order:
            self.errors.append(f"line {i + 1}: unknown language section '{self.language}'")
            self.language = None
        elif order.index(self.language) <= self.last_lang:
            self.errors.append(
                f"line {i + 1}: section '{self.language}' is out of order or repeated"
            )
        else:
            self.last_lang = order.index(self.language)
            self.seen[self.language] = []

    def sub_heading(self, i: int, line: str) -> None:
        """Handle a '### <Subsection>' line."""
        self.subsection = line[4:].strip()
        if self.language is None:
            self.errors.append(f"line {i + 1}: '{line}' is outside a language section")
            return
        if self.subsection not in SUBSECTIONS:
            self.errors.append(f"line {i + 1}: unknown subsection '{self.subsection}'")
            self.subsection = None
            return
        done = self.seen[self.language]
        rank = SUBSECTIONS.index(self.subsection)
        if self.subsection in done or any(SUBSECTIONS.index(s) > rank for s in done):
            self.errors.append(f"line {i + 1}: subsection '{self.subsection}' is out of order")
        done.append(self.subsection)

    def fence_end(self, start: int) -> int | None:
        """Return the line of the closing fence after a start line, or None."""
        return next((j for j in range(start + 1, len(self.lines)) if self.lines[j] == "```"), None)

    def output_after(self, end: int) -> tuple[str | None, int]:
        """Return the text output block right after a run block and the line where it ends."""
        k = end + 1
        while k < len(self.lines) and not self.lines[k].strip():
            k += 1
        if k < len(self.lines) and self.lines[k] == "```text output":
            oend = self.fence_end(k)
            if oend is not None:
                return "\n".join(self.lines[k + 1 : oend]) + "\n", oend
        return None, end

    def run_block(self, i: int, info: str, end: int) -> int:
        """Handle a run block; return the line where it (and its output block) ends."""
        tag = info[: -len(" run")]
        if self.language is None or self.subsection is None:
            self.errors.append(f"line {i + 1}: run block is outside a subsection")
        elif TAG_OF[self.language] != tag:
            self.errors.append(f"line {i + 1}: run block '{info}' in section {self.language}")
        key = (self.language or "?", self.subsection or "?")
        if key in self.has_run:
            self.errors.append(f"line {i + 1}: second run block in {key[0]} / {key[1]}")
        self.has_run.add(key)
        body = "\n".join(self.lines[i + 1 : end]) + "\n"
        expected, last = self.output_after(end)
        self.blocks.append(Block(self.path, key[0], tag, key[1], i + 1, body, expected))
        return last

    def fenced(self, i: int, info: str) -> int | None:
        """Handle a fenced block; return its last line, or None when it has no end."""
        end = self.fence_end(i)
        if end is None:
            self.errors.append(f"line {i + 1}: fenced block has no end")
            return None
        if info.endswith(" run"):
            return self.run_block(i, info, end)
        if info == "text output":
            self.errors.append(f"line {i + 1}: output block without a run block before it")
        return end

    def step(self, i: int) -> int | None:
        """Handle the line i; return the last line it used, or None to stop."""
        line = self.lines[i]
        fence = FENCE.match(line)
        if line.startswith("## "):
            self.language_heading(i, line)
        elif line.startswith("### "):
            self.sub_heading(i, line)
        elif fence:
            return self.fenced(i, fence.group(1).strip())
        elif line.strip() and self.language and self.subsection:
            self.has_text.add((self.language, self.subsection))
        return i

    def completeness(self) -> None:
        """Check that each section has its subsections, sentences and run blocks."""
        if not self.seen:
            self.errors.append("the file has no language section")
        for lang, done in self.seen.items():
            self.errors.extend(
                f"section {lang} has no '### {need}'"
                for need in REQUIRED_SUBSECTIONS
                if need not in done
            )
            for sub in done:
                if (lang, sub) not in self.has_run:
                    self.errors.append(f"{lang} / {sub} has no run block")
                if (lang, sub) not in self.has_text:
                    self.errors.append(f"{lang} / {sub} has no sentence before its run block")

    def parse(self) -> list[Block]:
        """Read the whole file and return its run blocks."""
        i: int | None = self.intro()
        while i is not None and i < len(self.lines):
            i = self.step(i)
            if i is not None:
                i += 1
        self.completeness()
        for n, b in enumerate(self.blocks, 1):
            b.index = n
        return self.blocks


def parse(path: Path, report: Report) -> list[Block]:
    """Read one examples file, check its format and return its run blocks."""
    parser = Parser(path)
    blocks = parser.parse()
    for e in parser.errors:
        report.add(f"{rel(path)}: FORMAT FAIL: {e}", ok=False)
    return blocks


def run(cmd: list[str], cwd: Path, env: dict[str, str] | None = None) -> tuple[int, str, str]:
    """Run a command without a shell; return the exit code, standard output and error."""
    env = env or dict(os.environ)
    exe = shutil.which(cmd[0], path=env.get("PATH"))
    if exe is None:
        return 127, "", f"{cmd[0]}: command not found"
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        acts = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1), (os.POSIX_SPAWN_DUP2, err.fileno(), 2)]
        old = Path.cwd()
        os.chdir(cwd)
        try:
            pid = os.posix_spawn(exe, cmd, env, file_actions=acts)
        except OSError as exc:
            return 127, "", str(exc)
        finally:
            os.chdir(old)
        code = wait(pid)
        out.seek(0)
        err.seek(0)
        stdout = out.read().decode("utf-8", "replace")
        stderr = err.read().decode("utf-8", "replace")
    if code is None:
        return 124, stdout, f"timeout after {TIMEOUT} s"
    return code, stdout, stderr


def wait(pid: int) -> int | None:
    """Wait for a child at most TIMEOUT seconds; return its exit code, or None on timeout."""
    deadline = time.monotonic() + TIMEOUT
    while time.monotonic() < deadline:
        done, status = os.waitpid(pid, os.WNOHANG)
        if done:
            return os.waitstatus_to_exitcode(status)
        time.sleep(0.02)
    os.kill(pid, signal.SIGKILL)
    os.waitpid(pid, 0)
    return None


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


def build_prerequisites(tags: set[str]) -> dict[str, str]:
    """Build the libraries that the blocks need; return an error text for each language."""
    prereq: dict[str, str] = {}
    if tags & {"c", "python"}:
        prereq["c"] = prereq["python"] = cargo_build(["--release", "-p", "ricemath-psychro-capi"])
    if "js" in tags:
        prereq["js"] = cargo_build(
            ["--release", "--target", "wasm32-unknown-unknown", "-p", "ricemath-psychro-wasm"]
        )
    return prereq


def go_module(gomod: Path) -> None:
    """Make a temporary Go module that uses the in-repository Go package."""
    shutil.rmtree(gomod, ignore_errors=True)
    gomod.mkdir(parents=True)
    (gomod / "go.mod").write_text(
        "module examplescheck\n\ngo 1.24\n\n"
        "require github.com/ricemath/ricemath-psychro-rust/go v0.0.0\n\n"
        "replace github.com/ricemath/ricemath-psychro-rust/go => "
        f"{(ROOT / 'go').as_posix()}\n",
        encoding="utf-8",
    )


def run_native(blocks: list[Block]) -> None:
    """Run the blocks of the languages that the gate has."""
    capi = ROOT / "target" / "release"
    wasm = ROOT / "target" / "wasm32-unknown-unknown" / "release" / "ricemath_psychro_wasm.wasm"
    tags = {b.tag for b in blocks}
    prereq = build_prerequisites(tags)
    rust = [b for b in blocks if b.tag == "rust"]
    for b, res in zip(rust, rust_crate([(b, b.code) for b in rust]).values(), strict=True):
        compare(b, res)
    gomod = WORK / "go"
    if "go" in tags:
        go_module(gomod)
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
            code, out, err = run([sys.executable, "-I", __file__, "--dir", tmp], ROOT)
            ok = code == want_code and want_text in out
            if want_code:
                ok = ok and "demo.md: Python block" in out
            print(f"self test {label}: {'PASS' if ok else 'FAIL'} (exit {code})")
            if not ok:
                print(out + err)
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
