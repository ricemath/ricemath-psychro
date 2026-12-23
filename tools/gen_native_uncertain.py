"""Generate array-based uncertainty adapters beside the plain native bindings."""

import importlib.util
from collections.abc import Callable
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parents[1]


def load_fortran() -> ModuleType:
    """Load the existing plain-header parser without external dependencies."""
    spec = importlib.util.spec_from_file_location("plain", ROOT / "fortran/tools/gen_fortran.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fortran_parts(protos: list, wrap: Callable) -> tuple[str, str, str]:
    """Build generic interfaces, C imports and measured overloads for both widths."""
    declarations = [
        "    public :: measured, measured32, measured_result, measured_result32, psychro_note_text",
        "    public :: psychro_uncertain_error_text",
    ]
    for suffix, kind in (("", "c_double"), ("32", "c_float")):
        declarations += [
            f"    type :: measured{suffix}",
            f"        real({kind}) :: value, std_dev",
            "    end type",
            f"    type :: measured_result{suffix}",
            f"        real({kind}) :: value = 0, std_dev = 0",
            f"        real({kind}), allocatable :: gradient(:)",
            "        integer(c_int32_t) :: note = 0",
            '        character(len=64) :: input = ""',
            "    end type",
        ]
    imports, bodies = [], []
    for i, (name, ret, args) in enumerate(protos):
        if ret != "int32_t" or name == "rm_psychro_error_kind":
            continue
        fname = name[3:]
        ins = [a[2] for a in args if not a[1]]
        outs = [a[2] for a in args if a[1]]
        n, m = len(ins), len(outs)
        suffix = "32" if name.endswith("_f32") else ""
        kind = "c_float" if suffix else "c_double"
        declarations += [
            f"    interface {fname}",
            f"        procedure :: plain_{i}, uncertain_{i}",
            "    end interface",
        ]
        imports += [
            f"        function propagate_{i}(v, s, r, ov, os, note, g) &",
            f'            bind(C, name="{name}_propagate") result(code)',
            "            import :: c_ptr, c_int32_t",
            "            type(c_ptr), value :: v, s, r, ov, os, note, g",
            "            integer(c_int32_t) :: code",
            "        end function",
        ]
        bodies += [
            wrap(
                f"    function uncertain_{i}(",
                ins + outs + ["correlation"],
                ") result(code)",
                "        ",
            ),
            wrap(f"        type(measured{suffix}), intent(in) :: ", ins, "", "            "),
            wrap(
                f"        type(measured_result{suffix}), intent(inout) :: ",
                outs,
                "",
                "            ",
            ),
            f"        real({kind}), optional, intent(in) :: correlation(:,:)",
            "        integer(c_int32_t) :: code",
            f"        real({kind}), target :: v({n}), s({n}), r({n},{n}), &",
            f"            ov({m}), os({m}), g({n},{m})",
            f"        integer(c_int32_t), target :: note({m})",
            "        type(c_ptr) :: rp",
            "        rp = c_null_ptr",
            "        if (present(correlation)) then",
            f"            if (any(shape(correlation) /= [{n}, {n}])) then",
            "                code = 7",
            "                return",
            "            end if",
            "            r = transpose(correlation)",
            "            rp = c_loc(r)",
            "        end if",
            "        v = [" + ", ".join(x + "%value" for x in ins) + "]",
            "        s = [" + ", ".join(x + "%std_dev" for x in ins) + "]",
            f"        code = propagate_{i}(c_loc(v), c_loc(s), rp, &",
            "            c_loc(ov), c_loc(os), c_loc(note), c_loc(g))",
            "        if (code /= 0) return",
        ]
        for j, out in enumerate(outs, 1):
            bodies += [
                f"        {out}%value = ov({j}); {out}%std_dev = os({j})",
                f"        {out}%gradient = g(:,{j}); {out}%note = note({j})",
                f'        {out}%input = ""',
                f"        select case (note({j}) / 256)",
            ]
            for k, inp in enumerate(ins, 1):
                bodies += [f"        case ({k})", f'            {out}%input = "{inp}"']
            bodies += ["        end select"]
        bodies += [f"    end function uncertain_{i}", ""]
    imports += [
        '        function c_note_text(note) bind(C, name="rm_psychro_note_text") result(p)',
        "            import :: c_ptr, c_int32_t",
        "            integer(c_int32_t), value :: note",
        "            type(c_ptr) :: p",
        "        end function",
    ]
    # The generic accepts either result width or the raw ABI note.
    declarations += [
        "    interface psychro_note_text",
        "        module procedure result_note, result_note32, raw_note",
        "    end interface",
    ]
    for suffix in ("", "32"):
        bodies += [
            f"    function result_note{suffix}(output) result(s)",
            f"        type(measured_result{suffix}), intent(in) :: output",
            "        character(len=:), allocatable :: s",
            "        s = raw_note(output%note)",
            "        if (mod(output%note, 256) == 1 .and. len_trim(output%input) > 0) &",
            '            s = "near_limit: " // trim(output%input)',
            f"    end function result_note{suffix}",
        ]
    bodies += [
        "    function raw_note(note) result(s)",
        "        integer(c_int32_t), intent(in) :: note",
        "        character(len=:), allocatable :: s",
        "        s = from_c(c_note_text(note))",
        "    end function raw_note",
        "    function psychro_uncertain_error_text(code) result(s)",
        "        integer(c_int32_t), intent(in) :: code",
        "        character(len=:), allocatable :: s",
        "        select case (mod(code, 256))",
        "        case (6)",
        '            s = "bad_std_dev"',
        "        case (7)",
        '            s = "bad_correlation"',
        "        case (8)",
        '            s = "unavailable: jump at formula seam"',
        "        case default",
        "            s = psychro_error_text(psychro_error_kind(code))",
        "        end select",
        "    end function psychro_uncertain_error_text",
    ]
    return "\n".join(declarations) + "\n", "\n".join(imports) + "\n", "\n".join(bodies) + "\n"


def cobol(protos: list) -> None:
    """Generate named -U paragraphs that pass arrays by reference to C."""
    fields = [
        "*> Generated by tools/gen_native_uncertain.py. Do not edit by hand.",
        "01 RM-VALUE-U.",
        "   05 RM-INPUT-U COMP-2 OCCURS 3 TIMES.",
        "01 RM-STD-DEVS-U.",
        "   05 RM-STD-DEV-U COMP-2 OCCURS 3 TIMES.",
        "01 RM-CORRELATION-U USAGE POINTER VALUE NULL.",
        "01 RM-CORRELATIONS-U.",
        "   05 RM-CORR-U COMP-2 OCCURS 9 TIMES.",
        "01 RM-OUTPUTS-U.",
        "   05 RM-OUTPUT-U COMP-2 OCCURS 7 TIMES.",
        "01 RM-OUTPUT-STDS-U.",
        "   05 RM-OUTPUT-STD-U COMP-2 OCCURS 7 TIMES.",
        "01 RM-NOTES-U.",
        "   05 RM-NOTE-U BINARY-LONG SIGNED OCCURS 7 TIMES.",
        "01 RM-GRADIENTS-U.",
        "   05 RM-GRADIENT-U COMP-2 OCCURS 21 TIMES.",
        "78 RM-BAD-STD-DEV-U VALUE 6.",
        "78 RM-BAD-CORRELATION-U VALUE 7.",
        "78 RM-UNAVAILABLE-U VALUE 8.",
        "01 RM-STATUS-U BINARY-LONG SIGNED.",
        "01 RM-ERROR-TEXT-U PIC X(160).",
        "01 RM-NOTE-INDEX-U BINARY-LONG VALUE 1.",
        "01 RM-NOTE-TEXT-POINTER-U USAGE POINTER.",
        "01 RM-NOTE-TEXT-U PIC X(80).",
        "01 RM-C-NOTE-CHAR-U PIC X BASED.",
        "01 RM-TEXT-POS-U BINARY-LONG.",
        "01 RM-INPUT-POS-U BINARY-LONG.",
        "01 RM-VALUE32-U.",
        "   05 RM-INPUT32-U COMP-1 OCCURS 3 TIMES.",
        "01 RM-STD-DEVS32-U.",
        "   05 RM-STD-DEV32-U COMP-1 OCCURS 3 TIMES.",
        "01 RM-CORRELATIONS32-U.",
        "   05 RM-CORR32-U COMP-1 OCCURS 9 TIMES.",
        "01 RM-OUTPUTS32-U.",
        "   05 RM-OUTPUT32-U COMP-1 OCCURS 7 TIMES.",
        "01 RM-OUTPUT-STDS32-U.",
        "   05 RM-OUTPUT-STD32-U COMP-1 OCCURS 7 TIMES.",
        "01 RM-GRADIENTS32-U.",
        "   05 RM-GRADIENT32-U COMP-1 OCCURS 21 TIMES.",
        "01 RM-CORRELATION32-U USAGE POINTER.",
        "01 RM-CONVERT-INDEX-U BINARY-LONG.",
        "01 RM-INPUT-NAMES-U.",
        "   05 RM-INPUT-NAME-U PIC X(64) OCCURS 3 TIMES.",
    ]
    paragraphs = ["*> Generated by tools/gen_native_uncertain.py. Do not edit by hand."]
    for name, ret, args in protos:
        if ret != "int32_t" or name == "rm_psychro_error_kind":
            continue
        label = name.removeprefix("rm_psychro_").replace("_", "-").upper() + "-U"
        inputs = [a for a in args if not a[1]]
        outputs = [a for a in args if a[1]]
        narrow = name.endswith("_f32")
        paragraphs += [
            label + ".",
            *[
                f'    MOVE "{arg}" TO RM-INPUT-NAME-U({j})'
                for j, (_, _, arg) in enumerate(inputs, 1)
            ],
        ]
        if narrow:
            paragraphs += [
                "    PERFORM VARYING RM-CONVERT-INDEX-U FROM 1 BY 1",
                f"        UNTIL RM-CONVERT-INDEX-U > {len(inputs)}",
                "        MOVE RM-INPUT-U(RM-CONVERT-INDEX-U)",
                "            TO RM-INPUT32-U(RM-CONVERT-INDEX-U)",
                "        MOVE RM-STD-DEV-U(RM-CONVERT-INDEX-U)",
                "            TO RM-STD-DEV32-U(RM-CONVERT-INDEX-U)",
                "    END-PERFORM",
                "    SET RM-CORRELATION32-U TO NULL",
                "    IF RM-CORRELATION-U NOT = NULL",
                "        PERFORM VARYING RM-CONVERT-INDEX-U FROM 1 BY 1",
                f"            UNTIL RM-CONVERT-INDEX-U > {len(inputs) ** 2}",
                "            MOVE RM-CORR-U(RM-CONVERT-INDEX-U)",
                "                TO RM-CORR32-U(RM-CONVERT-INDEX-U)",
                "        END-PERFORM",
                "        SET RM-CORRELATION32-U TO ADDRESS OF RM-CORRELATIONS32-U",
                "    END-IF",
            ]
        width = "32" if narrow else ""
        paragraphs += [
            f'    CALL "{name}_propagate"',
            f"        USING BY REFERENCE RM-VALUE{width}-U RM-STD-DEVS{width}-U",
            f"              BY VALUE RM-CORRELATION{width}-U",
            f"              BY REFERENCE RM-OUTPUTS{width}-U RM-OUTPUT-STDS{width}-U",
            f"                           RM-NOTES-U RM-GRADIENTS{width}-U",
            "        RETURNING RM-STATUS-U",
            "    END-CALL",
        ]
        if narrow:
            paragraphs += [
                "    IF RM-STATUS-U = 0",
                "        PERFORM VARYING RM-CONVERT-INDEX-U FROM 1 BY 1",
                f"            UNTIL RM-CONVERT-INDEX-U > {len(outputs)}",
                "            MOVE RM-OUTPUT32-U(RM-CONVERT-INDEX-U)",
                "                TO RM-OUTPUT-U(RM-CONVERT-INDEX-U)",
                "            MOVE RM-OUTPUT-STD32-U(RM-CONVERT-INDEX-U)",
                "                TO RM-OUTPUT-STD-U(RM-CONVERT-INDEX-U)",
                "        END-PERFORM",
                "        PERFORM VARYING RM-CONVERT-INDEX-U FROM 1 BY 1",
                f"            UNTIL RM-CONVERT-INDEX-U > {len(outputs) * len(inputs)}",
                "            MOVE RM-GRADIENT32-U(RM-CONVERT-INDEX-U)",
                "                TO RM-GRADIENT-U(RM-CONVERT-INDEX-U)",
                "        END-PERFORM",
                "    END-IF",
            ]
        paragraphs[-1] += "."
    paragraphs += [
        "NOTE-TEXT-U.",
        '    CALL "rm_psychro_note_text"',
        "        USING BY VALUE RM-NOTE-U(RM-NOTE-INDEX-U)",
        "        RETURNING RM-NOTE-TEXT-POINTER-U",
        "    END-CALL",
        "    MOVE SPACES TO RM-NOTE-TEXT-U",
        "    MOVE 1 TO RM-TEXT-POS-U",
        "    SET ADDRESS OF RM-C-NOTE-CHAR-U TO RM-NOTE-TEXT-POINTER-U",
        '    PERFORM UNTIL RM-C-NOTE-CHAR-U = X"00" OR RM-TEXT-POS-U > 80',
        "        MOVE RM-C-NOTE-CHAR-U TO RM-NOTE-TEXT-U(RM-TEXT-POS-U:1)",
        "        ADD 1 TO RM-TEXT-POS-U",
        "        SET RM-NOTE-TEXT-POINTER-U UP BY 1",
        "        SET ADDRESS OF RM-C-NOTE-CHAR-U TO RM-NOTE-TEXT-POINTER-U",
        "    END-PERFORM",
        "    COMPUTE RM-INPUT-POS-U =",
        "        FUNCTION INTEGER(RM-NOTE-U(RM-NOTE-INDEX-U) / 256)",
        "    IF FUNCTION MOD(RM-NOTE-U(RM-NOTE-INDEX-U), 256) = 1",
        "        AND RM-INPUT-POS-U > 0 AND RM-INPUT-POS-U < 4",
        "        MOVE SPACES TO RM-NOTE-TEXT-U",
        '        STRING "near_limit: "',
        "            FUNCTION TRIM(RM-INPUT-NAME-U(RM-INPUT-POS-U))",
        "            INTO RM-NOTE-TEXT-U END-STRING",
        "    END-IF.",
    ]
    paragraphs += [
        "ERROR-TEXT-U.",
        "    MOVE SPACES TO RM-ERROR-TEXT-U",
        "    EVALUATE FUNCTION MOD(RM-STATUS-U, 256)",
        '        WHEN 1 MOVE "out_of_range" TO RM-ERROR-TEXT-U',
        '        WHEN 2 MOVE "inconsistent_inputs" TO RM-ERROR-TEXT-U',
        '        WHEN 3 MOVE "no_convergence" TO RM-ERROR-TEXT-U',
        '        WHEN 4 MOVE "non_finite" TO RM-ERROR-TEXT-U',
        '        WHEN 6 MOVE "bad_std_dev: std_dev" TO RM-ERROR-TEXT-U',
        '        WHEN 7 MOVE "bad_correlation" TO RM-ERROR-TEXT-U',
        '        WHEN 8 MOVE "unavailable: jump at formula seam" TO RM-ERROR-TEXT-U',
        '        WHEN OTHER MOVE "unknown status" TO RM-ERROR-TEXT-U',
        "    END-EVALUATE",
        "    COMPUTE RM-INPUT-POS-U = FUNCTION INTEGER(RM-STATUS-U / 256)",
        "    IF RM-INPUT-POS-U > 0 AND RM-INPUT-POS-U < 4",
        "        MOVE FUNCTION LENGTH(FUNCTION TRIM(RM-ERROR-TEXT-U))",
        "            TO RM-TEXT-POS-U",
        "        ADD 1 TO RM-TEXT-POS-U",
        '        STRING " " FUNCTION TRIM(RM-INPUT-NAME-U(RM-INPUT-POS-U))',
        "            INTO RM-ERROR-TEXT-U WITH POINTER RM-TEXT-POS-U",
        "        END-STRING",
        "    END-IF.",
    ]
    for path, lines in [("cobol/copy/RMPSYU.cpy", fields), ("cobol/copy/RMPSYUC.cpy", paragraphs)]:
        (ROOT / path).write_text("\n".join(lines) + "\n")


def main() -> None:
    """Regenerate native adapters using the unchanged plain header as the inventory."""
    plain = load_fortran()
    protos = plain.parse((ROOT / "capi/generated/ricemath_psychro.h").read_text())
    cobol(protos)


if __name__ == "__main__":
    main()
