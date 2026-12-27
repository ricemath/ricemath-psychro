"""Write licence texts for third-party crates linked into release binaries.

The root C and wasm packages and the separate PyO3 package are the compiled deliverables.
--write updates NOTICE; --check reports when its generated section is stale.
"""

import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
MARK = "==== Licence texts of the code that compiled packages contain ===="
STD = """Rust standard library (https://github.com/rust-lang/rust), MIT OR Apache-2.0
Copyright (c) The Rust Project Contributors
The permission notice is the MIT text of LICENSE-MIT."""
DELIVERABLES = {
    ROOT: ("ricemath-psychro-capi", "ricemath-psychro-wasm"),
    ROOT / "python/pyo3": ("pyrmathpsychro-pyo3",),
}


def run(args: list[str], folder: Path) -> str:
    """Run a locked Cargo metadata command without network access."""
    return subprocess.run(
        ["/usr/bin/env", "cargo", *args, "--locked", "--offline"],
        cwd=folder,
        capture_output=True,
        text=True,
        check=True,
    ).stdout


def compiled_crates() -> dict[tuple[str, str], tuple[str, Path]]:
    """Return registry crates in release package dependency trees."""
    found = {}
    for folder, roots in DELIVERABLES.items():
        for root_name in roots:
            lines = run(
                ["tree", "--edges=normal", "--prefix=none", "-p", root_name], folder
            ).splitlines()
            used = {tuple(line.split()[:2]) for line in lines if line.strip()}
            metadata = json.loads(run(["metadata", "--format-version=1"], folder))
            for package in metadata["packages"]:
                key = (package["name"], "v" + package["version"])
                if package["source"] is not None and key in used:
                    found[(package["name"], package["version"])] = (
                        package["license"] or "see the text",
                        Path(package["manifest_path"]).parent,
                    )
    return found


def licence_text(folder: Path, licence: str) -> str:
    """Return the applicable licence text shipped by a dependency."""
    names = ("LICEN", "COPY", "NOTICE")
    files = sorted(
        p for p in folder.iterdir() if p.is_file() and p.name.upper().startswith(names)
    )
    if not files:
        raise SystemExit(
            f"third_party_notices: {folder.name} has no licence file; add its text"
        )
    if licence == "MIT":
        mit = [p for p in files if "MIT" in p.name.upper()]
        # libm calls its MIT-only licence LICENSE.txt; its Cargo metadata identifies MIT.
        files = mit or [p for p in files if p.name.upper() == "LICENSE.TXT"]
        if not files:
            raise SystemExit(
                f"third_party_notices: {folder.name} has no MIT licence text"
            )
    return "\n\n".join(p.read_text(encoding="utf-8").strip() for p in files)


def notice() -> str:
    """Return root NOTICE with the generated last section."""
    head = (ROOT / "NOTICE").read_text(encoding="utf-8").split(MARK)[0].rstrip()
    parts = [MARK, STD]
    for (name, version), (licence, folder) in sorted(compiled_crates().items()):
        parts.append(
            f"---- {name} {version} ({licence}) ----\n\n{licence_text(folder, licence)}"
        )
    lines = "\n\n".join([head, *parts]).splitlines()
    return "\n".join(line.rstrip() for line in lines) + "\n"


def main() -> int:
    """Write or check NOTICE."""
    path, new = ROOT / "NOTICE", notice()
    if "--write" in sys.argv:
        path.write_text(new, encoding="utf-8")
    elif path.read_text(encoding="utf-8") != new:
        print("NOTICE is old; run python3 -I tools/third_party_notices.py --write")
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
