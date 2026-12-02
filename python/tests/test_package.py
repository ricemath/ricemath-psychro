"""Check public metadata, annotations and deterministic loader failures."""

import ast
import dataclasses
import inspect
import os
import re
import subprocess
import sys
from pathlib import Path

import pytest
import ricemath_psychro as psy

ROOT = Path(__file__).resolve().parents[2]


def test_public_contract() -> None:
    """Given public exports, when compared to stubs and sources, then signatures agree."""
    tree = ast.parse((ROOT / "python/ricemath_psychro/__init__.pyi").read_text())
    nodes = {
        node.name: node for node in tree.body if isinstance(node, (ast.ClassDef, ast.FunctionDef))
    }
    variables = {node.target.id for node in tree.body if isinstance(node, ast.AnnAssign)}
    for name in psy.__all__:
        assert name in nodes or name in variables
        obj = getattr(psy, name)
        if inspect.isfunction(obj):
            assert list(inspect.signature(obj).parameters) == [
                arg.arg for arg in nodes[name].args.args
            ]
        if dataclasses.is_dataclass(obj):
            assert list(inspect.signature(obj).parameters) == [
                node.target.id for node in nodes[name].body if isinstance(node, ast.AnnAssign)
            ]
    version = re.search(r'^version = "([^"]+)"', (ROOT / "Cargo.toml").read_text(), re.MULTILINE)
    assert psy.__version__ == version[1]
    assert len(psy.names) == 45
    assert psy.names == tuple(sorted(psy.functions))
    header = (ROOT / "capi/generated/ricemath_psychro.h").read_text()
    for name, variant, suffix, params in re.findall(
        r"int32_t rm_psychro_(\w+)_(si|ip)(_f32)?\(([^)]+)\);", header
    ):
        info = psy.functions[name]
        assert psy.has(name, variant)
        assert suffix in ("", "_f32")
        inputs, outputs = [], []
        for param in params.split(","):
            key = param.split()[-1]
            (outputs if key.startswith("*") else inputs).append(key.removeprefix("*out_"))
        assert info.inputs == tuple(inputs)
        assert info.outputs == tuple(outputs)
    with pytest.raises(TypeError):
        psy.functions["x"] = psy.functions[psy.names[0]]
    with pytest.raises(dataclasses.FrozenInstanceError):
        psy.functions[psy.names[0]].index = 1
    assert not psy.has("x", "si")
    assert not psy.has("sat_vap_pres", "cgs")


def test_missing_library(tmp_path: Path) -> None:
    """Given an explicit missing library, when imported, then loading fails with both locations."""
    env = {**os.environ, "RICEMATH_PSYCHRO_LIB": str(tmp_path / "missing.so")}
    result = subprocess.run(
        [sys.executable, "-c", "import ricemath_psychro"],
        env=env,
        capture_output=True,
        text=True,
        check=False,
    )
    assert result.returncode != 0
    assert "LibraryNotFoundError" in result.stderr
    assert env["RICEMATH_PSYCHRO_LIB"] in result.stderr
    assert str(ROOT / "target/release") in result.stderr
