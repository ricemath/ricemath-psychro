"""Run every example on the uncertainty guide with the existing example runners."""

from __future__ import annotations

import os
import re
import runpy
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def run_extra(runner: dict, block: object) -> None:
    """Compile and run a guide program using its language's actual binding."""
    directory = runner["WORK"] / f"guide-{block.tag}-{block.index}"
    directory.mkdir(parents=True, exist_ok=True)
    library = ROOT / "target/release/libricemath_psychro_capi.a"
    link = [str(library), "-ldl", "-lpthread", "-lm"]
    compile_args = None
    env = dict(os.environ)
    if block.tag == "fortran":
        source = directory / "main.f90"
        source.write_text(block.code)
        compile_args = [
            "gfortran",
            "-std=f2008",
            "-ffree-line-length-none",
            "-J",
            str(directory),
            str(ROOT / "fortran/src/ricemath_psychro.f90"),
            str(source),
            *link,
            "-o",
            str(directory / "main"),
        ]
        command = [str(directory / "main")]
    elif block.tag == "ada":
        source = directory / "guide_example.adb"
        source.write_text(block.code)
        compile_args = [
            "gnatmake",
            "-q",
            "-j4",
            "-gnat2022",
            "-I" + str(ROOT / "ada/src"),
            str(source),
            "-o",
            str(directory / "main"),
            "-largs",
            "-Wl,--whole-archive",
            str(library),
            "-Wl,--no-whole-archive",
            "-ldl",
            "-lpthread",
            "-lm",
        ]
        command = [str(directory / "main")]
    elif block.tag == "java":
        source = directory / "GuideExample.java"
        source.write_text(block.code)
        classes = str(ROOT / "target/java/classes")
        compile_args = ["javac", "--release", "22", "-cp", classes, str(source)]
        command = [
            "java",
            "--enable-native-access=ALL-UNNAMED",
            "-Dricemath.psychro.lib=" + str(library.with_suffix(".so")),
            "-cp",
            classes + os.pathsep + str(directory),
            "GuideExample",
        ]
    elif block.tag == "r":
        source = directory / "main.R"
        source.write_text(block.code)
        env["R_LIBS"] = str(ROOT / "target/r/lib")
        command = ["Rscript", str(source)]
    elif block.tag == "cobol":
        source = directory / "main.cob"
        source.write_text(block.code)
        compile_args = [
            "cobc",
            "-x",
            "-free",
            "-fstatic-call",
            "-I",
            str(ROOT / "cobol/copy"),
            str(source),
            *link,
            "-o",
            str(directory / "main"),
        ]
        command = [str(directory / "main")]
    else:
        message = "unsupported language"
        raise ValueError(message)
    if compile_args:
        result = runner["run"](compile_args, directory, env)
        if result[0]:
            runner["compare"](block, result)
            print(result[2])
            return
    runner["compare"](block, runner["run"](command, directory, env))


def main() -> None:
    """Extract executable blocks, require output, and compare each actual result."""
    runner = runpy.run_path(str(ROOT / "tools/check_examples.py"))
    path = ROOT / "docs/guide/numbers-with-an-uncertainty.md"
    text = path.read_text()
    blocks = []
    pattern = re.compile(
        r"^```(\w+) run\n(.*?)^```\s*\n```text output\n(.*?)^```", re.MULTILINE | re.DOTALL
    )
    for i, match in enumerate(pattern.finditer(text)):
        tag, code, expected = match.groups()
        if tag not in runner["NATIVE"] | {"ada", "fortran", "java", "r", "cobol"}:
            msg = f"no native runner for {tag}"
            raise ValueError(msg)
        blocks.append(
            runner["Block"](
                path, tag, tag, "Guide", text.count("\n", 0, match.start()) + 1, code, expected, i
            )
        )
    if len(blocks) != len(re.findall(r"^```\w+ run$", text, re.MULTILINE)):
        msg = "every run block needs an immediately following text output block"
        raise ValueError(msg)
    if not blocks:
        msg = "guide has no executable examples"
        raise ValueError(msg)
    runner["WORK"].mkdir(parents=True, exist_ok=True)
    runner["run_native"]([b for b in blocks if b.tag in runner["NATIVE"]])
    for block in blocks:
        if block.tag not in runner["NATIVE"]:
            run_extra(runner, block)
    for block in blocks:
        print(f"{block.tag}:{block.line}: {block.result} {block.detail}")
    if any(block.result != "PASS" for block in blocks):
        raise SystemExit(1)


if __name__ == "__main__":
    main()
