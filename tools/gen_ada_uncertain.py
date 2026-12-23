"""Generate measured overloads for the functions already implemented in Ada."""

import re
from pathlib import Path

from gen_native_uncertain import ROOT, load_fortran


def main() -> None:
    """Keep the plain Ada declarations and bodies outside generated markers."""
    parser = load_fortran()
    protos = parser.parse((ROOT / "capi/generated/ricemath_psychro.h").read_text())
    for package, unit, narrow in (
        ("si_units", "si", False),
        ("inch_pound", "ip", False),
        ("si_units_32", "si", True),
        ("inch_pound_32", "ip", True),
    ):
        path = ROOT / f"ada/src/ricemath_psychro-{package}"
        spec = Path(str(path) + ".ads")
        body = Path(str(path) + ".adb")
        s, b = spec.read_text(), body.read_text()
        start = "   --  BEGIN GENERATED UNCERTAINTY\n"
        end = "   --  END GENERATED UNCERTAINTY\n"
        for text, dest in ((s, spec), (b, body)):
            if start in text:
                text = text.split(start)[0] + text.split(end)[1]
            if dest == spec:
                s = text
            else:
                b = text
        if "with Ricemath_Psychro.Uncertainty;" not in s:
            s = "with Interfaces.C;\nwith Ricemath_Psychro.Uncertainty;\n" + s
        if "with System;" not in b:
            b = "with Interfaces.C;\nwith System;\n" + b
        ctype = "Interfaces.C.C_float" if narrow else "Interfaces.C.double"
        declarations = [
            f"   package U is new Uncertainty (Real, {ctype}, {unit.title()});",
            "   subtype Measured is U.Measured;",
            "   subtype Measured_Result is U.Result;",
            "   subtype Correlation is U.Correlation;",
            "   function Image (Output : Measured_Result) return String renames U.Image;",
            "   type Measured_State is record",
        ]
        fields = [
            "Hum_Ratio",
            "T_Wet_Bulb",
            "T_Dew_Point",
            "Rel_Hum",
            "Vap_Pres",
            "Moist_Air_Enthalpy",
            "Moist_Air_Volume",
            "Degree_Of_Saturation",
        ]
        declarations += [f"      {field} : Measured_Result;" for field in fields]
        declarations += ["   end record;"]
        definitions = []
        native = {
            m.group(1).lower(): m.group(2)
            for m in re.finditer(
                r"function\s+(\w+)\s*\(([^)]+)\)\s*return\s+(?:Value|State_Result)", s
            )
        }
        for name, ret, args in protos:
            match = re.fullmatch(r"rm_psychro_(\w+)_(si|ip)(_f32)?", name)
            if ret != "int32_t" or not match or match[2] != unit or bool(match[3]) != narrow:
                continue
            fn = match[1]
            if fn not in native:
                continue
            ins = [a[2] for a in args if not a[1]]
            outs = [a[2].removeprefix("out_") for a in args if a[1]]
            n, m = len(ins), len(outs)
            ada_fn = fn.title()
            formal = ", ".join(x.title() for x in ins) + " : Measured;"
            signature = [
                f"   function {ada_fn}",
                f"     ({formal}",
                "      Links : Correlation := U.Independent)",
                "      return " + ("Measured_State" if m > 1 else "Measured_Result"),
            ]
            declarations += signature[:-1] + [signature[-1] + ";"]
            definitions += signature + [
                "   is",
                "      function C_Call",
                "        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int",
                "        with Import, Convention => C,",
                f'        External_Name => "{name}_propagate";',
                "      type Local_Handler is access function",
                "        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int",
                "        with Convention => C;",
                "      function Invoke",
                "        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int",
                "      is (C_Call (V, S, R, Ov, Os, Notes, G));",
                "      --  The callback is used only during Apply; it never escapes.",
                "      Callback : constant U.Handler := Invoke'Unrestricted_Access;",
                "      Plain : constant " + ("State_Result" if m > 1 else "Value") + " :=",
                f"        {ada_fn} (" + ", ".join(x.title() + ".Value" for x in ins) + ");",
                f"      Nominal : U.Vector (1 .. {m}) := [others => 0.0];",
                f"      Answer : U.Results (1 .. {m});",
                "   begin",
                "      if Plain.Ok then",
            ]
            if m == 1:
                definitions += ["         Nominal (1) := Plain.Data;"]
            else:
                definitions += [
                    f"         Nominal ({i}) := Plain.Value.{out.title()};"
                    for i, out in enumerate(outs, 1)
                ]
            definitions += [
                "      end if;",
                "      Answer := U.Apply",
                "        (Callback,",
                f'         "{fn}:"',
                '         & "' + ",".join(ins) + '",',
                "         [" + ", ".join(x.title() for x in ins) + "], Nominal,",
                "         ["
                + ", ".join(str(fields.index(x.title()) + 1) if m > 1 else "1" for x in outs)
                + "], Links);",
            ]
            if m == 1:
                definitions += ["      return Answer (1);"]
            else:
                definitions += [
                    "      return ("
                    + ", ".join(
                        f"{field} => Answer ({outs.index(field.lower()) + 1})"
                        if field.lower() in outs
                        else f"{field} => (Available => True, Value => Plain.Value.{field}, others => <>)"
                        for field in fields
                    )
                    + ");"
                ]
            definitions += [f"   end {ada_fn};"]
        # The external callback has C convention; GNAT accepts access to the import directly.
        text = "\n".join(definitions)
        # Drop the unused local access type and use the imported function address.
        text = re.sub(
            r"      type Local_Handler.*?with Convention => C;\n", "", text, flags=re.DOTALL
        )
        text = re.sub(r"      function Invoke.*?never escapes\.\n", "", text, flags=re.DOTALL)
        text = text.replace("Invoke'Unrestricted_Access", "C_Call'Unrestricted_Access")
        # Remove the orphan signature of the removed local type.
        text = text.replace("      type Local_Handler is access function\n", "")
        pos = s.rfind("end Ricemath_Psychro.")
        spec.write_text(s[:pos] + start + "\n".join(declarations) + "\n" + end + s[pos:])
        pos = b.rfind("end Ricemath_Psychro.")
        body.write_text(b[:pos] + start + text + "\n" + end + b[pos:])


if __name__ == "__main__":
    main()
