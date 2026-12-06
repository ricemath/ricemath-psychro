"""Generate independent probes; run with target/sverif-venv/bin/python -I.

Inputs are deterministic, rejected on fixture overlap in both caller widths.
The optional upstream checkout must be the provenance-pinned PsychroLib commit.
"""
import argparse
import datetime as dt
import importlib
import json
import math
import subprocess
import sys
from collections.abc import Iterator
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools/oracle"))
fx = importlib.import_module("functions")
gf = importlib.import_module("gen_fixtures")
mpmath = importlib.import_module("mpmath")
page_text = importlib.import_module("page_text")
pm = importlib.import_module("psychro_model")
sg = importlib.import_module("specgen")


def key(args: dict, width: str) -> tuple:
    """Normalize a tuple to its caller precision."""
    return tuple((n, sg.to_f32(float(v)) if width == "f32" else float(v))
                 for n, v in sorted(args.items()))

def fixture_inputs() -> set:
    """Read fixture tuples without invoking the library."""
    seen = set()
    for path in sorted((ROOT / "tests/fixtures").glob("*/*.jsonl")):
        for line in path.read_text().splitlines()[1:]:
            row = json.loads(line)
            seen.update((path.stem, row["variant"], width, key(row["inputs"], width))
                        for width in ("f64", "f32"))
    return seen

def candidates(f: dict, unit: str) -> Iterator[tuple[str, dict]]:
    """Draw near-boundary and interior candidates deterministically."""
    base = gf.nominal_dict(f, unit)
    # Perturb every nominal input so single-input calls are fresh too.
    shift = 0.001 + 0.000013 * fx.FUNCTIONS.index(f)
    base = {n: v * (1 + shift) + 0.000123 for n, v in base.items()}
    yield "interior", base
    for side in (0, 1):
        for n, kind in f["inputs"]:
            bounds = gf.stated_range(f, n, kind, unit)
            if bounds is None:
                bounds = (*gf.tested_range(n, unit), False)
            edge = bounds[side]
            if edge is not None:
                # Near, but distinct from, the endpoint at either caller width.
                direction = 1 if side == 0 else -1
                value = edge + direction * max(abs(edge), 1) * 0.0000031
                yield f"edge-{n}-{side}", {**base, n: value}
    for threshold in ("t_freeze", "t_triple"):
        for sign in (-1, 1):
            for n, _ in f["inputs"]:
                if n in ("t_dry_bulb", "t_wet_bulb", "t_dew_point"):
                    value = float(pm.CONSTANTS[unit][threshold]) + sign * 0.000031
                    yield f"{threshold}-{sign}", {**base, n: value}
    for i in range(100):
        yield f"interior-{i}", {n: v * (0.91 + i * 0.0017) for n, v in base.items()}

def collect(upstream: object) -> list[str]:
    """Collect six successful probes per function, units and width."""
    seen, rows = fixture_inputs(), []
    for f in fx.FUNCTIONS:
        for unit in gf.variants_of(f):
            for width in ("f64", "f32"):
                count = 0
                for label, candidate in candidates(f, unit):
                    args = {n: sg.to_f32(v) if width == "f32" else v
                            for n, v in candidate.items()}
                    identity = (f["name"], unit, width, key(args, width))
                    if any((f["name"], unit, w, key(args, w)) in seen
                           for w in ("f64", "f32")):
                        continue
                    result = pm.evaluate(unit, f["name"], args)
                    if result[0] != "ok":
                        continue
                    seen.add(identity)
                    other = gf.psy_call(upstream, unit, f, args) if upstream else None
                    inputs = [f"{n}={v!r}" for n, v in args.items()]
                    for output, value in result[1].items():
                        x = ("unavailable:no-upstream" if upstream is None else
                             "unavailable:upstream-rejected" if other is None else
                             "unavailable:upstream-nonfinite" if not math.isfinite(other[output]) else
                             format(other[output], ".17g"))
                        rows.append("\t".join([f["name"], unit, width, label, *inputs,
                                               *(["-"] * (3 - len(inputs))), output,
                                               pm.fmt(value, 17), x]))
                    count += 1
                    if count == 6:
                        break
                if count != 6:
                    raise RuntimeError(f["name"])
    return rows

def main() -> None:
    """Write the fresh oracle output table."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--upstream-src", type=Path)
    options = parser.parse_args()
    upstream = None
    if options.upstream_src:
        head = subprocess.check_output(
            ["/usr/bin/git", "rev-parse", "HEAD"], cwd=options.upstream_src, text=True,
        ).strip()
        if head != fx.UPSTREAM_COMMIT:
            parser.error("upstream commit differs from PROVENANCE.md")
        # A correct HEAD alone does not pin an edited working-tree module.
        source = "src/python/psychrolib/__init__.py"
        committed = subprocess.check_output(
            ["/usr/bin/git", "show", f"{head}:{source}"], cwd=options.upstream_src,
        )
        if (options.upstream_src / source).read_bytes() != committed:
            parser.error("upstream Python source differs from the pinned commit")
        upstream = gf.load_psychrolib(options.upstream_src)
    rows = collect(upstream)
    destination = ROOT / "tests/sverif/generated/fresh_points.tsv"
    version = fx.UPSTREAM_COMMIT if upstream else "none"
    header = (f"# generator: tools/sverif/fresh_points.py v2 {dt.datetime.now(dt.UTC).date()} "
              f"mpmath {mpmath.__version__} upstream {version}; precision {pm.WORKING_DIGITS}\n")
    destination.write_text(header + "\n".join(rows) + "\n")
    # Importing the page module also checks the metadata dependency is available.
    print(f"{len(rows)} outputs; {page_text.tolerance_unit(fx.FUNCTIONS[0], 'O')}")

if __name__ == "__main__":
    main()
