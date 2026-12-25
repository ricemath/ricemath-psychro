#!/usr/bin/env python3
"""Check the contents of the Python source package.

Usage: python3 -I tools/python/check_sdist.py <package.tar.gz>

The package must hold the Rust sources of the root crate, of capi/ and of python/pyo3/, the
lock file and both licence files, and no built library (.so, .dylib, .dll, .a, .lib, .pyd).
"""

import sys
import tarfile
from pathlib import PurePosixPath

BUILT = {".so", ".dylib", ".dll", ".a", ".lib", ".pyd"}
REQUIRED = (
    "src/lib.rs",
    "capi/src/lib.rs",
    "python/pyo3/src/lib.rs",
    "python/pyo3/src/keep.rs",
    "python/pyo3/Cargo.lock",
    "Cargo.lock",
    "LICENSE-MIT",
    "LICENSE-APACHE",
)


def problems(names: list[str]) -> list[str]:
    """Return the faults of the member names (the top folder is removed)."""
    members = {"/".join(PurePosixPath(name).parts[1:]) for name in names}
    faults = [f"missing: {need}" for need in REQUIRED if need not in members]
    faults.extend(
        f"built file: {name}"
        for name in sorted(members)
        if PurePosixPath(name).suffix in BUILT or ".so." in name
    )
    return faults


def main() -> int:
    """Check the archive named on the command line."""
    if len(sys.argv) != 2:
        print(__doc__, file=sys.stderr)
        return 2
    with tarfile.open(sys.argv[1]) as archive:
        faults = problems(archive.getnames())
    for fault in faults:
        print(f"check_sdist: {fault}", file=sys.stderr)
    return 1 if faults else 0


if __name__ == "__main__":
    sys.exit(main())
