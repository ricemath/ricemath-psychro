# Copyright (c) 2026 ricemath contributors
"""Call the C library of ricemath-psychro from Calc through ctypes (standard library only).

The library file is lib/<platform>/<file> beside this module. The environment variable
RICEMATH_PSYCHRO_LIB names a file for tests and for a build tree. The library loads once.
A library error comes back as text that starts with "#" and names the argument, because a UNO
exception shows only a number code in a cell.
"""

import ctypes
import os
import platform
import sys
import threading
from pathlib import Path
from typing import Any

import psychro_table  # pyright: ignore[reportMissingImports]

PLATFORMS = ("linux-x86_64", "linux-aarch64", "macos-x86_64", "macos-arm64",
             "windows-x86_64")
_LOCK = threading.Lock()
_STATE: dict = {"lib": None, "error": None}


def platform_tag() -> str:
    """Return the platform folder name, for example linux-x86_64."""
    machine = platform.machine().lower()
    arch = {"amd64": "x86_64", "x86_64": "x86_64", "arm64": "arm64",
            "aarch64": "aarch64"}.get(machine, machine)
    if sys.platform.startswith("win"):
        return "windows-" + arch
    if sys.platform == "darwin":
        return "macos-" + ("arm64" if arch in ("arm64", "aarch64") else arch)
    return "linux-" + arch


def library_file(tag: str) -> str:
    """Return the file name of the library for a platform tag."""
    if tag.startswith("windows"):
        return "ricemath_psychro_capi.dll"
    if tag.startswith("macos"):
        return "libricemath_psychro_capi.dylib"
    return "libricemath_psychro_capi.so"


def _open() -> ctypes.CDLL:
    """Load the library and declare the error-name function."""
    path = os.environ.get("RICEMATH_PSYCHRO_LIB")
    if not path:
        tag = platform_tag()
        path = str(Path(__file__).resolve().parent / "lib" / tag / library_file(tag))
    lib = ctypes.CDLL(path)
    lib.rm_psychro_error_kind_name.restype = ctypes.c_char_p
    lib.rm_psychro_error_kind_name.argtypes = [ctypes.c_int32]
    return lib


def load() -> ctypes.CDLL:
    """Return the library, loading it on the first call only."""
    with _LOCK:
        if _STATE["lib"] is _STATE["error"] is None:
            try:
                _STATE["lib"] = _open()
            except OSError as exc:
                _STATE["error"] = "#LIBRARY: " + str(exc)
    if _STATE["lib"] is None:
        raise OSError(_STATE["error"])
    return _STATE["lib"]


def _error_text(lib: ctypes.CDLL, code: int, names: list[str]) -> str:
    """Return the cell text of an error code: #KIND, with the argument when it is named."""
    kind = lib.rm_psychro_error_kind_name(code)
    text = "#" + (kind.decode("ascii") if kind else "ERROR").upper()
    index = (code >> 8) - 1
    if 0 <= index < len(names):
        text += ": " + names[index]
    return text


def _scalar(lib: ctypes.CDLL, entry: dict, values: list) -> Any:  # noqa: ANN401 - number, tuple or text
    """Call one function with plain numbers; return a number, or a tuple for several outputs."""
    names = entry["inputs"]
    for name, value in zip(names, values, strict=False):
        if value is None:
            return "#MISSING: " + name
        if isinstance(value, bool) or not isinstance(value, (int, float)):
            return "#NOT_A_NUMBER: " + name
    func = getattr(lib, entry["symbol"])
    count = len(entry["outputs"])
    func.restype = ctypes.c_int32
    func.argtypes = [ctypes.c_double] * len(names) + [ctypes.POINTER(ctypes.c_double)] * count
    outs = [ctypes.c_double() for _ in range(count)]
    code = func(*[float(v) for v in values], *[ctypes.byref(o) for o in outs])
    if code != 0:
        return _error_text(lib, code, names)
    if count == 1:
        return outs[0].value
    return tuple(o.value for o in outs)


def call(function_id: str, args: tuple | list) -> Any:  # noqa: ANN401 - number, text or rows
    """Evaluate a function of the table for Calc.

    Scalar arguments give a number; a function with several results gives a tuple holding one
    row tuple. A range comes as a tuple of row tuples; the result has the same form (the first
    result only, for a function with several results). An argument that is left out comes as
    None and gives "#MISSING: <name>".
    """
    try:
        lib = load()
    except OSError as exc:
        return str(exc)
    entry = psychro_table.FUNCTIONS[function_id]
    shapes = [a for a in args if isinstance(a, (tuple, list))]
    if not shapes:
        out = _scalar(lib, entry, args)
        return (out,) if isinstance(out, tuple) else out
    rows = len(shapes[0])
    cols = len(shapes[0][0]) if rows and isinstance(shapes[0][0], (tuple, list)) else 0
    for shape in shapes:
        if len(shape) != rows or any(len(r) != cols for r in shape):
            return "#SIZE: arguments have different sizes"
    result = []
    for i in range(rows):
        row = []
        for j in range(cols):
            vals = [a[i][j] if isinstance(a, (tuple, list)) else a for a in args]
            cell = _scalar(lib, entry, vals)
            row.append(cell[0] if isinstance(cell, tuple) else cell)
        result.append(tuple(row))
    return tuple(result)
