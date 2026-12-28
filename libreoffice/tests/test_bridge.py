# Copyright (c) 2026 ricemath contributors
"""Tests of the LibreOffice extension. Plain Python (unittest), standard library only.

Run: RICEMATH_PSYCHRO_LIB=<library> python3 -I libreoffice/tests/test_bridge.py
Without RICEMATH_PSYCHRO_LIB the library of target/release is used when it exists.
"""

import csv
import importlib
import json
import os
import re
import shutil
import signal
import sys
import tempfile
import time
import unittest
import zipfile
from collections.abc import Iterator
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parent.parent.parent
LO = ROOT / "libreoffice"
sys.path.insert(0, str(LO))
sys.path.insert(0, str(LO / "generated"))
sys.path.insert(0, str(ROOT / "tools"))

gen_libreoffice = importlib.import_module("gen_libreoffice")  # sys.path is set above
psychro_table = importlib.import_module("psychro_table")

FIXTURES = ROOT / "tests" / "fixtures" / "psychrolib"
SPECS = ROOT / "spec" / "psychro"
IDENT = "com.ricemath.psychro.AddIn"


def library_path() -> str | None:
    """Return the library file for the tests, or None."""
    value = os.environ.get("RICEMATH_PSYCHRO_LIB")
    if value:
        return value
    for name in ("libricemath_psychro_capi.so", "libricemath_psychro_capi.dylib",
                 "ricemath_psychro_capi.dll"):
        path = ROOT / "target" / "release" / name
        if path.is_file():
            return str(path)
    return None


LIB = library_path()
if LIB:
    os.environ["RICEMATH_PSYCHRO_LIB"] = LIB
bridge = importlib.import_module("bridge")  # the environment variable is set above


def rows(function_id: str) -> Iterator[dict]:
    """Yield the ip rows of the fixture file of a function."""
    path = FIXTURES / (function_id + ".jsonl")
    for line in path.read_text(encoding="utf-8").splitlines()[1:]:
        row = json.loads(line)
        if row["variant"] == "ip" and row["expected"]:
            yield row


def tolerance(function_id: str) -> float:
    """Return the tolerance of route X from the spec of the function."""
    text = (SPECS / (function_id + ".yaml")).read_text(encoding="utf-8")
    block = text.split("- kind: X", 1)[1]
    found = re.search(r"^\s+tolerance:\s*([0-9.eE+-]+)\s*$", block, re.MULTILINE)
    assert found, function_id
    return float(found[1])


def error_of(name: str, have: float, want: float) -> float:
    """Return the error: kelvin for temperatures (IP differences times 5/9), else relative."""
    if name.startswith("t_"):
        return abs(have - want) * 5.0 / 9.0
    return abs(have - want) / (abs(want) + 1.0)


UNOPKG = shutil.which("unopkg") or "unopkg"
SOFFICE = shutil.which("soffice") or "soffice"


def spawn(argv: list[str], timeout: float | None = None) -> tuple[int, str, str]:
    """Run a program without a shell; return its exit code, stdout and stderr texts."""
    # The program is this interpreter, a tool of this repository or a LibreOffice program.
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        acts = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1), (os.POSIX_SPAWN_DUP2, err.fileno(), 2)]
        pid = os.posix_spawnp(argv[0], argv, os.environ, file_actions=acts)
        limit = None if timeout is None else time.monotonic() + timeout
        while True:
            done, status = os.waitpid(pid, os.WNOHANG)
            if done:
                break
            if limit is not None and time.monotonic() > limit:
                os.kill(pid, signal.SIGKILL)
                os.waitpid(pid, 0)
                raise TimeoutError(argv[0])
            time.sleep(0.05)
        out.seek(0)
        err.seek(0)
        return os.waitstatus_to_exitcode(status), out.read().decode(), err.read().decode()


def run_ok(argv: list[str], timeout: float | None = None) -> str:
    """Run a program with spawn and raise when its exit code is not zero; return stderr."""
    code, _, err = spawn(argv, timeout)
    if code != 0:
        message = f"{argv[0]} exit {code}: {err}"
        raise RuntimeError(message)
    return err


def parse_xml(text: str | bytes) -> Any:  # noqa: ANN401 - the element type is loaded by name
    # (the return is Any: the module is loaded by name, so no static element type exists)
    """Parse XML text of this repository and return the root element; a DTD is refused."""
    raw = text if isinstance(text, bytes) else text.encode("utf-8")
    if b"<!DOCTYPE" in raw or b"<!ENTITY" in raw:
        message = "a DTD or an entity is not allowed"
        raise ValueError(message)
    # The standard parser is loaded by name: the files are of this repository, with no DTD.
    parser = importlib.import_module("xml.etree.ElementTree").XMLParser()
    parser.feed(text)
    return parser.close()


class FilesTest(unittest.TestCase):
    """The files of the extension are well formed and agree with each other."""

    def test_generated_files_are_current(self) -> None:
        """The generator finds no difference in the files."""
        assert gen_libreoffice.main(["--check"]) == 0

    def test_each_excel_function_is_offered_or_has_a_reason(self) -> None:
        """Each Excel function is in the table or has a skip reason."""
        listed = json.loads((ROOT / "excel/generated/functions.json").read_text())["functions"]
        offered = {k.upper() for k in psychro_table.FUNCTIONS}
        for fn in listed:
            assert fn["id"] in offered or psychro_table.SKIPPED.get(fn["id"]), fn["id"]
        assert len(offered) <= 50
        assert len(offered) + len(psychro_table.SKIPPED) == len(listed)

    def test_xml_is_well_formed(self) -> None:
        """The XML files of the extension parse."""
        for name in ("addin.xcu", "META-INF/manifest.xml"):
            parse_xml((LO / name).read_text(encoding="utf-8"))

    def test_each_idl_method_has_a_python_method_and_an_xcu_node(self) -> None:
        """Each IDL method has a generated Python method and an xcu node."""
        idl = (LO / "XAddIn.idl").read_text(encoding="utf-8")
        names = re.findall(r"any > > (\w+)\(", idl)
        assert len(names) == len(psychro_table.FUNCTIONS)
        methods = (LO / "generated" / "psychro_methods.py").read_text(encoding="utf-8")
        xcu = parse_xml((LO / "addin.xcu").read_text(encoding="utf-8"))
        nodes = {n.get("{http://openoffice.org/2001/registry}name") for n in xcu.iter("node")}
        for name in names:
            assert f"('{name}', '" in methods
            assert name in nodes
        addin = (LO / "addin.py").read_text(encoding="utf-8")
        assert f'"{IDENT}"' in addin
        assert "com.sun.star.sheet.AddIn" in addin

    def test_manifest_has_the_three_entries(self) -> None:
        """The manifest names the type library, the component and the configuration data."""
        root = parse_xml((LO / "META-INF/manifest.xml").read_text(encoding="utf-8"))
        types = {e.attrib[k] for e in root for k in e.attrib if k.endswith("media-type")}
        assert types == {
            "application/vnd.sun.star.uno-typelibrary;type=RDB",
            "application/vnd.sun.star.uno-component;type=Python",
            "application/vnd.sun.star.configuration-data",
        }


class BuildTest(unittest.TestCase):
    """Two builds from the same files have the same bytes."""

    def build(self, directory: str, name: str, libs: dict) -> tuple[Path, str]:
        """Build one extension file and return its path and the text of stderr."""
        out = Path(directory) / name
        args = [sys.executable, "-I", str(ROOT / "tools/build_oxt.py"), "--out", str(out)]
        for tag, path in libs.items():
            args += ["--lib", f"{tag}={path}"]
        return out, run_ok(args)

    def test_two_builds_are_equal_and_missing_platforms_are_named(self) -> None:
        """Two builds give equal bytes, and the missing platforms are named."""
        with tempfile.TemporaryDirectory() as tmp:
            lib = Path(tmp) / "libricemath_psychro_capi.so"
            lib.write_bytes(b"not a real library")
            a, err = self.build(tmp, "a.oxt", {"linux-x86_64": lib})
            b, _ = self.build(tmp, "b.oxt", {"linux-x86_64": lib})
            assert a.read_bytes() == b.read_bytes()
            assert "windows-x86_64" in err
            assert "linux-x86_64," not in err
            with zipfile.ZipFile(a) as zf:
                names = zf.namelist()
                assert names == sorted(names)
                assert "lib/linux-x86_64/libricemath_psychro_capi.so" in names
                desc = parse_xml(zf.read("description.xml"))
                found = re.search(r'^version = "([^"]+)"',
                                  (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
                version = found[1] if found else None
                values = {e.get("value") for e in desc}
                assert "com.ricemath.psychro" in values
                assert version in values
                assert all(i.date_time == (1980, 1, 1, 0, 0, 0) for i in zf.infolist())


@unittest.skipUnless(LIB, "no C library: set RICEMATH_PSYCHRO_LIB")
class ReplayTest(unittest.TestCase):
    """Fixture rows through bridge.py."""

    def test_every_ip_fixture_row_agrees_at_the_spec_tolerance(self) -> None:
        """Each ip fixture row agrees with the bridge result at the tolerance of the spec."""
        count = 0
        for fid, entry in psychro_table.FUNCTIONS.items():
            tol = tolerance(fid)
            for row in rows(fid):
                args = tuple(float(row["inputs"][n]) for n in entry["inputs"])
                got = bridge.call(fid, args)
                assert not isinstance(got, str), f"{row['id']}: {got}"
                got = got[0] if isinstance(got, tuple) else got
                got = got if isinstance(got, tuple) else (got,)
                have = dict(zip(entry["outputs"], got, strict=False))
                for name, want in row["expected"].items():
                    if name not in have:
                        continue
                    assert error_of(name, have[name], float(want)) <= tol, f"{row['id']} {name}"
                count += 1
        assert count > 1000

    def test_errors_are_text_naming_the_argument(self) -> None:
        """An error comes back as text that names the argument."""
        got = bridge.call("sat_vap_pres", (1.0e6,))
        assert got == "#OUT_OF_RANGE: t_dry_bulb"
        assert bridge.call("sat_vap_pres", (None,)) == "#MISSING: t_dry_bulb"

    def test_range_in_gives_range_out_and_library_loads_once(self) -> None:
        """A range argument gives a range result, and the library loads once."""
        rng = ((20.0, 30.0), (40.0, 50.0))
        got = bridge.call("sat_vap_pres", (rng,))
        assert isinstance(got, tuple)
        assert len(got) == 2
        assert got[0][1] == bridge.call("sat_vap_pres", (30.0,))
        assert bridge.load() is bridge.load()


def fods_for(functions: list) -> str:
    """Return a flat ODS text: one row for each function, formula cells then nothing else."""
    ns = ('xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" '
          'xmlns:table="urn:oasis:names:tc:opendocument:xmlns:table:1.0" '
          'xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" '
          'xmlns:of="urn:oasis:names:tc:opendocument:xmlns:of:1.2"')
    body = []
    for fid, args, count in functions:
        method = psychro_table.FUNCTIONS[fid]["method"].upper()
        formula = f"of:=COM.RICEMATH.PSYCHRO.ADDIN.{method}({';'.join(repr(a) for a in args)})"
        if count > 1:
            first = (f'<table:table-cell table:formula="{formula}" office:value-type="float" '
                     f'office:value="0" table:number-matrix-columns-spanned="{count}" '
                     'table:number-matrix-rows-spanned="1"/>')
            first += ('<table:covered-table-cell office:value-type="float" '
                      'office:value="0"/>') * (count - 1)
        else:
            first = (f'<table:table-cell table:formula="{formula}" office:value-type="float" '
                     'office:value="0"/>')
        body.append(f"<table:table-row>{first}</table:table-row>")
    return (f'<?xml version="1.0" encoding="UTF-8"?><office:document {ns} '
            'office:version="1.3" office:mimetype="application/vnd.oasis.opendocument.spreadsheet">'
            f'<office:body><office:spreadsheet><table:table table:name="T">{"".join(body)}'
            '</table:table></office:spreadsheet></office:body></office:document>')


@unittest.skipUnless(shutil.which("soffice") and shutil.which("unopkg") and LIB,
                     "LibreOffice test not run: soffice is not installed")
class LibreOfficeTest(unittest.TestCase):
    """The extension inside a headless LibreOffice."""

    def test_each_function_gives_the_expected_cells(self) -> None:
        """Each function gives the expected cells in a headless LibreOffice."""
        cases = []
        for fid, entry in psychro_table.FUNCTIONS.items():
            row = next(rows(fid))
            args = [float(row["inputs"][n]) for n in entry["inputs"]]
            want = [float(row["expected"][n]) for n in entry["outputs"] if n in row["expected"]]
            if len(want) == len(entry["outputs"]):
                cases.append((fid, args, len(entry["outputs"]), want))
        with tempfile.TemporaryDirectory() as tmp_name:
            tmp = Path(tmp_name)
            oxt = tmp / "psychro.oxt"
            # The commands below are this interpreter, a tool of this repository and the
            # LibreOffice programs; no outside input reaches them.
            run_ok([sys.executable, "-I", str(ROOT / "tools/build_oxt.py"), "--out",
                    str(oxt), "--lib", f"{bridge.platform_tag()}={LIB}"])
            profile = f"-env:UserInstallation={(tmp / 'profile').as_uri()}"
            run_ok([UNOPKG, "add", "-f", "-s", profile, str(oxt)], timeout=300)
            doc = tmp / "cells.fods"
            doc.write_text(fods_for([(f, a, n) for f, a, n, _ in cases]), encoding="utf-8")
            run_ok([SOFFICE, profile, "--headless", "--convert-to", "csv",
                    "--outdir", str(tmp), str(doc)], timeout=300)
            table = list(csv.reader((tmp / "cells.csv").read_text(encoding="utf-8").splitlines()))
        assert len(table) == len(cases)
        for (fid, _, _, want), got in zip(cases, table, strict=False):
            for i, value in enumerate(want):
                assert not re.search(r"^(Err|#)", got[i]), f"{fid}[{i}] {got[i]}"
                have = float(got[i])
                assert abs(have - value) <= 0.0001 * (abs(value) + 0.001), f"{fid}[{i}]"


if __name__ == "__main__":
    if not shutil.which("soffice"):
        print("LibreOffice test not run: soffice is not installed")
    unittest.main()
