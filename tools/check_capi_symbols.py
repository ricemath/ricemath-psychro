#!/usr/bin/env python3
r"""Header declarations against the exported symbols of C static libraries.

Usage: python3 -I tools/check_capi_symbols.py <header> <archive.a> [<archive.a> ...]

The header must declare exactly 876 names across the plain, optional, comfort,
comfort uncertainty, whole-task and number-form headers, each matching
``^(?:int32_t |const char \*)(rm_psychro_\w+)\(`` at the start of a line,
with no repeated name. Each archive is GNU ar (``!<arch>\n``). The
symbol index is the first member, named ``/`` (32-bit big-endian count and
offsets) or ``/SYM64/`` (64-bit). Exported names are the index names that
start with ``rm_psychro_``. They must equal the header names. The ELF
``e_machine`` of the first member whose data starts with the ELF magic is
printed with each archive: 40 is arm, 62 is x86_64, 183 is aarch64, and any
other value is printed as a number.

Exit 1 on the first failed archive (or a bad header). Exit 0 when every
archive matches.
"""

import re
import sys
from pathlib import Path
from typing import NoReturn

# 4 helpers, 172 plain functions, 24 batches, 12 batches with statistics, 2 statistics helpers,
# 344 optional uncertainty functions, 44 comfort and process functions, 1 whole-task function
# and 14 comfort and process functions with an uncertainty, and 259 number-form functions
# (`_f32`, `_ratio`, `_i64`).
EXPECTED = 876
HEADER_DECL = re.compile(r"^(?:int32_t |const char \*)(rm_psychro_\w+)\(", re.MULTILINE)
AR_MAGIC = b"!<arch>\n"
HEADER_LEN = 60
MACHINES = {40: "arm", 62: "x86_64", 183: "aarch64"}


def die(message: str) -> NoReturn:
    """Print the message to stderr and exit 1."""
    print(message, file=sys.stderr)
    raise SystemExit(1)


def path_comfort(path: str) -> Path:
    """Return the header of the comfort indices and air processes."""
    return Path(path).with_name("ricemath_psychro_comfort.h")


def header_names(path: str) -> tuple[list[str], bool]:
    """Return the declared names and whether the header itself is acceptable."""
    try:
        text = Path(path).read_text(encoding="utf-8")
    except OSError as exc:
        die(f"{path}: {exc.strerror}")
    optional = Path(path).with_name("ricemath_psychro_uncertain.h")
    text += optional.read_text(encoding="utf-8")
    text += path_comfort(path).read_text(encoding="utf-8")
    comfort_u = path_comfort(path).with_name("ricemath_psychro_comfort_uncertain.h")
    text += comfort_u.read_text(encoding="utf-8")
    whole = path_comfort(path).with_name("ricemath_psychro_whole_task.h")
    text += whole.read_text(encoding="utf-8")
    forms = path_comfort(path).with_name("ricemath_psychro_forms.h")
    text += forms.read_text(encoding="utf-8")
    names = HEADER_DECL.findall(text)
    seen: set[str] = set()
    repeats: list[str] = []
    for name in names:
        if name in seen and name not in repeats:
            repeats.append(name)
        seen.add(name)
    ok = True
    for name in repeats:
        print(f"{path}: repeated declaration: {name}", file=sys.stderr)
        ok = False
    if len(names) != EXPECTED:
        print(
            f"{path}: expected {EXPECTED} rm_psychro_ declarations, found {len(names)}",
            file=sys.stderr,
        )
        ok = False
    return names, ok


def next_member(path: str, data: bytes, pos: int) -> tuple[str, bytes, int]:
    """One member (name and size from the 60-byte header) and the next offset."""
    if pos + HEADER_LEN > len(data):
        die(f"{path}: truncated ar archive")
    header = data[pos : pos + HEADER_LEN]
    if header[58:60] != b"`\n":
        die(f"{path}: bad ar member header")
    try:
        name = header[:16].decode("ascii").rstrip(" ")
        size = int(header[48:58].decode("ascii").strip())
    except (UnicodeDecodeError, ValueError):
        die(f"{path}: bad ar member header")
    if size < 0:
        die(f"{path}: bad ar member header")
    start = pos + HEADER_LEN
    if start + size > len(data):
        die(f"{path}: truncated ar member")
    end = start + size
    # GNU ar pads each member so the next header starts at an even offset.
    if end % 2 == 1 and end < len(data):
        end += 1
    return name, data[start : start + size], end


def archive_members(path: str) -> list[tuple[str, bytes]]:
    """Read a GNU ar file. Member data is padded so the next header is even."""
    try:
        data = Path(path).read_bytes()
    except OSError as exc:
        die(f"{path}: {exc.strerror}")
    if not data.startswith(AR_MAGIC):
        die(f"{path}: not an ar archive")
    members: list[tuple[str, bytes]] = []
    pos = len(AR_MAGIC)
    while pos < len(data):
        name, blob, pos = next_member(path, data, pos)
        members.append((name, blob))
    if not members:
        die(f"{path}: no symbol index")
    return members


def symbol_width(path: str, name: str) -> int:
    """Byte width of one symbol-index count or offset."""
    if name == "/":
        return 4
    if name == "/SYM64/":
        return 8
    die(f"{path}: no symbol index")


def index_names(path: str, name: str, blob: bytes) -> set[str]:
    """NUL-terminated names from a ``/`` or ``/SYM64/`` symbol index."""
    width = symbol_width(path, name)
    if len(blob) < width:
        die(f"{path}: truncated symbol index")
    count = int.from_bytes(blob[:width], "big")
    table = width + count * width
    if table > len(blob):
        die(f"{path}: truncated symbol index")
    names = blob[table:]
    found: list[bytes] = []
    start = 0
    for _ in range(count):
        end = names.find(b"\x00", start)
        if end < 0:
            die(f"{path}: truncated symbol index")
        found.append(names[start:end])
        start = end + 1
    exported: set[str] = set()
    for raw in found:
        try:
            text = raw.decode("ascii")
        except UnicodeDecodeError:
            continue
        if text.startswith("rm_psychro_"):
            exported.add(text)
    return exported


def machine_of(path: str, members: list[tuple[str, bytes]]) -> str:
    """ELF e_machine of the first member that starts with the ELF magic."""
    for _name, blob in members:
        if not blob.startswith(b"\x7fELF"):
            continue
        if len(blob) < 20:
            die(f"{path}: truncated ELF member")
        value = int.from_bytes(blob[18:20], "little")
        return MACHINES.get(value, str(value))
    die(f"{path}: no ELF member")


def main(argv: list[str]) -> int:
    """Check each archive against the header; return the exit code."""
    if len(argv) < 3:
        die("usage: check_capi_symbols.py <header> <archive.a> [<archive.a> ...]")
    declared, header_ok = header_names(argv[1])
    declared_set = set(declared)
    for archive in argv[2:]:
        members = archive_members(archive)
        exported = index_names(archive, members[0][0], members[0][1])
        machine = machine_of(archive, members)
        missing = sorted(declared_set - exported)
        extra = sorted(exported - declared_set)
        if not header_ok or missing or extra:
            for name in missing:
                print(f"{archive}: declared and not exported: {name}", file=sys.stderr)
            for name in extra:
                print(f"{archive}: exported and not declared: {name}", file=sys.stderr)
            return 1
        count = len(exported)
        print(f"{archive}: {count} rm_psychro_ symbols equal the header ({machine})")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
