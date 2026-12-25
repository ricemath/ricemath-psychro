"""Read the comfort and air process functions from the C header (the list is never stored).

Used by the generators of the MATLAB, R, Fortran, COBOL and XLL bindings. The header is
capi/generated/ricemath_psychro_comfort.h. Standard library only.
"""

import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
HEADER = ROOT / "capi" / "generated" / "ricemath_psychro_comfort.h"
PREFIX = "rm_psychro_"
FUNC = re.compile(r"/\* ([^*]*?) \*/\nint32_t (rm_psychro_\w+)\(([^)]*)\);")
STRUCT = re.compile(r"typedef struct \{(.*?)\} (rm_psychro_\w+);", re.DOTALL)


def structs(text: str) -> dict[str, list[tuple[str, str]]]:
    """Return the result structs: name -> [(C type, field)]."""
    found = {}
    for body, name in STRUCT.findall(text):
        if name.endswith("_u"):
            continue  # uncertain structs: not read by the scalar generators
        fields = []
        for decl in body.split(";"):
            parts = decl.split(None, 1)
            if len(parts) == 2:
                fields += [(parts[0], n.strip()) for n in parts[1].split(",")]
        found[name] = fields
    return found


def parse(text: str | None = None) -> list[dict]:
    """Return one record per function: short name, desc, inputs, outputs, scalar C types.

    inputs: [name]; outputs: [(field, C type)]; ctype: double or float; struct: name or None;
    out_type: the C type of the one output pointer.
    """
    text = HEADER.read_text(encoding="utf-8") if text is None else text
    known = structs(text)
    found = []
    for desc, name, params in FUNC.findall(text):
        if name.endswith(("_u", "_u_f32")):
            continue  # uncertain exports: not read by the scalar generators
        ins, out_type = [], ""
        for param in (p.strip() for p in params.split(",")):
            if "*" in param:
                out_type = param.split("*")[0].strip()
            else:
                ins.append(param.split()[-1])
        short = name[len(PREFIX):]
        ctype = "float" if short.endswith("_f32") else "double"
        if out_type in known:
            outs, struct = known[out_type], out_type
        else:
            outs, struct = [(out_type, "result")], None
        found.append({
            "c": name, "short": short, "desc": desc.strip().rstrip("."), "ins": ins,
            "outs": outs, "ctype": ctype, "struct": struct, "out_type": out_type,
            "f32": short.endswith("_f32"),
        })
    return found
