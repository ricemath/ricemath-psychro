# Copyright (c) 2026 ricemath contributors
"""Build the LibreOffice extension (.oxt) with fixed times, so two builds have equal bytes.

Usage: build_oxt.py --out FILE [--lib PLATFORM=LIBRARY_FILE ...]
The platforms that get no library file are named on standard error.
"""

from __future__ import annotations

import argparse
import re
import sys
import zipfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "libreoffice"
PLATFORMS = ("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64", "windows-x86_64")
FIXED_TIME = (1980, 1, 1, 0, 0, 0)
FILES = ["META-INF/manifest.xml", "XAddIn.idl", "addin.py", "addin.xcu", "bridge.py",
         "generated/psychro_table.py", "generated/psychro_methods.py"]
TARGET = {"generated/psychro_table.py": "psychro_table.py",
          "generated/psychro_methods.py": "psychro_methods.py"}


def version() -> str:
    """Return the package version of Cargo.toml."""
    text = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
    if not match:
        msg = "build_oxt: no version in Cargo.toml"
        raise SystemExit(msg)
    return match.group(1)


def description() -> str:
    """Return description.xml."""
    return ('<?xml version="1.0" encoding="UTF-8"?>\n'
            '<description xmlns="http://openoffice.org/extensions/description/2006"'
            ' xmlns:xlink="http://www.w3.org/1999/xlink">\n'
            '  <identifier value="com.ricemath.psychro"/>\n'
            f'  <version value="{version()}"/>\n'
            '  <display-name><name lang="en">'
            'psychro: psychrometric functions</name></display-name>\n'
            '</description>\n')


def entries(libs: dict[str, Path]) -> dict[str, bytes]:
    """Return the archive: name to bytes, in the order of writing."""
    out = {name: (SRC / name).read_bytes() for name in FILES[:1]}
    out["description.xml"] = description().encode("utf-8")
    for name in FILES[1:]:
        out[TARGET.get(name, name)] = (SRC / name).read_bytes()
    for tag, path in sorted(libs.items()):
        out[f"lib/{tag}/{path.name}"] = path.read_bytes()
    for name in ("LICENSE-MIT", "LICENSE-APACHE"):
        out[name] = (ROOT / name).read_bytes()
    return out


def write(path: Path, libs: dict[str, Path]) -> None:
    """Write the .oxt: sorted names, fixed times, fixed permissions."""
    path.parent.mkdir(parents=True, exist_ok=True)
    data = entries(libs)
    with zipfile.ZipFile(path, "w", zipfile.ZIP_DEFLATED, compresslevel=9) as zf:
        for name in sorted(data):
            info = zipfile.ZipInfo(name, FIXED_TIME)
            for attr, value in (("external_attr", 0o644 << 16), ("create_system", 3)):
                setattr(info, attr, value)
            zf.writestr(info, data[name], compress_type=zipfile.ZIP_DEFLATED, compresslevel=9)


def main(argv: list[str]) -> int:
    """Parse the arguments and build."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--out", required=True)
    parser.add_argument("--lib", action="append", default=[], metavar="PLATFORM=FILE")
    args = parser.parse_args(argv)
    libs: dict[str, Path] = {}
    for item in args.lib:
        tag, _, file = item.partition("=")
        if tag not in PLATFORMS or not Path(file).is_file():
            print(f"build_oxt: bad --lib {item}: platform one of {PLATFORMS}, file must exist",
                  file=sys.stderr)
            return 2
        libs[tag] = Path(file)
    write(Path(args.out), libs)
    missing = [p for p in PLATFORMS if p not in libs]
    if missing:
        print("build_oxt: no library for: " + ", ".join(missing), file=sys.stderr)
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
