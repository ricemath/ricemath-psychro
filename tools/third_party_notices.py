"""Write licence texts for third-party crates linked into release binaries.

The root C and wasm packages and the separate PyO3 package are the compiled deliverables.
--write updates NOTICE; --check reports when its generated section is stale.
"""

import json
import os
import shutil
import sys
import tempfile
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
    exe = shutil.which("cargo")
    if exe is None:
        print("third_party_notices: cargo is not installed")
        raise SystemExit(1)
    argv = [exe, *args, "--locked", "--offline"]
    with tempfile.TemporaryFile() as out:
        actions = [(os.POSIX_SPAWN_DUP2, out.fileno(), 1)]
        old = Path.cwd()
        os.chdir(folder)
        try:
            pid = os.posix_spawn(exe, argv, os.environ.copy(), file_actions=actions)
        finally:
            os.chdir(old)
        _, status = os.waitpid(pid, 0)
        out.seek(0)
        stdout = out.read().decode("utf-8", "replace")
    code = os.waitstatus_to_exitcode(status)
    if code != 0:
        raise SystemExit(code)
    return stdout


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
        print(f"third_party_notices: {folder.name} has no licence file; add its text")
        raise SystemExit(1)
    if licence == "MIT":
        mit = [p for p in files if "MIT" in p.name.upper()]
        # libm calls its MIT-only licence LICENSE.txt; its Cargo metadata identifies MIT.
        files = mit or [p for p in files if p.name.upper() == "LICENSE.TXT"]
        if not files:
            print(f"third_party_notices: {folder.name} has no MIT licence text")
            raise SystemExit(1)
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
