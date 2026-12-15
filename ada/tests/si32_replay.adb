with Ada.Directories; with Ada.Strings.Fixed; with Ada.Text_IO;
with Ada.Unchecked_Conversion; with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Si_Units_32;
package body Si32_Replay is
   package S is new Ricemath_Psychro.Si_Units_32 (Float);
   use type Interfaces.Unsigned_32;
   function Bits is new Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   type Str is access constant String;
   Names : constant array (1 .. 9) of Str :=
     [new String'("sat_vap_pres"), new String'("vap_pres_from_rel_hum"),
      new String'("rel_hum_from_vap_pres"), new String'("vap_pres_from_t_dew_point"),
      new String'("hum_ratio_from_vap_pres"), new String'("vap_pres_from_hum_ratio"),
      new String'("hum_ratio_from_rel_hum"), new String'("rel_hum_from_hum_ratio"),
      new String'("hum_ratio_from_t_dew_point")];
   function Call (Row : Document; Fn : String; Bad_Name : String := "";
      Bad : Float := 0.0) return S.Value is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Float is
        (if Name = Bad_Name then Bad else Float (Number (Get (Inputs, Name))));
   begin
      return
        (if Fn = "sat_vap_pres" then S.Sat_Vap_Pres (A ("t_dry_bulb"))
         elsif Fn = "vap_pres_from_rel_hum" then S.Vap_Pres_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
         elsif Fn = "rel_hum_from_vap_pres" then S.Rel_Hum_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
         elsif Fn = "vap_pres_from_t_dew_point" then S.Vap_Pres_From_T_Dew_Point (A ("t_dew_point"))
         elsif Fn = "hum_ratio_from_vap_pres" then S.Hum_Ratio_From_Vap_Pres (A ("vap_pres"), A ("pressure"))
         elsif Fn = "vap_pres_from_hum_ratio" then S.Vap_Pres_From_Hum_Ratio (A ("hum_ratio"), A ("pressure"))
         elsif Fn = "hum_ratio_from_rel_hum" then S.Hum_Ratio_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))
         elsif Fn = "rel_hum_from_hum_ratio" then S.Rel_Hum_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "hum_ratio_from_t_dew_point" then S.Hum_Ratio_From_T_Dew_Point (A ("t_dew_point"), A ("pressure"))
         else raise Fixture_Error with "unknown SI32 function " & Fn);
   end Call;
   function Trimmed (E : Error) return Error is
      N : constant String := Ada.Strings.Fixed.Trim (E.Input, Ada.Strings.Right);
   begin return (Length => N'Length, Kind => E.Kind, Input => N);
   end Trimmed;
   --  Given a fixture row with inputs exact in f32, when replayed in f32,
   --  then it is within relative 1.0e-3 of the expected value (stated bound),
   --  and an error row keeps its kind and input name.
   procedure Check_Row (Row : Document; Fn : String) is
      Inputs : constant Document := Get (Row, "inputs");
      Id : constant String := Fn & " " & Text (Get (Row, "id"));
      Exact : constant Boolean := (for all I in 1 .. Length (Inputs) =>
        Number (Get (Inputs, Key (Inputs, I))) =
          Long_Float (Float (Number (Get (Inputs, Key (Inputs, I))))));
      V : constant S.Value := Call (Row, Fn);
   begin
      if not Exact then return; end if;
      if not V.Ok then
         Assert (Matches_Error (Row, Trimmed (V.Failure)), Id & " error");
      else
         declare Want : constant Long_Float := Number (Get (Get (Row, "expected"), Key (Get (Row, "expected"), 1)));
         begin Assert (V.Ok and then abs (Long_Float (V.Data) - Want) <= 1.0e-3 * abs Want + 1.0e-6, Id & " f32");
         end;
      end if;
   end Check_Row;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Count : Natural := 0;
   begin
      for Fn of Names loop
         declare Path : constant String := "tests/fixtures/oracle/" & Fn.all & ".jsonl";
         begin
            for Row of Read_Rows (Path) loop
               if Text (Get (Row, "variant")) = "si" then
                  Check_Row (Row, Fn.all);
                  Count := Count + 1;
               end if;
            end loop;
         end;
      end loop;
      Assert (Count > 0, "no SI32 rows replayed");
      --  Given a binary64 midpoint, when narrowed, then ties go to even.
      Assert (Bits (S.Round (S.Wide.Value'(True, 1.0 + 2.0 ** (-24))).Data) = 16#3F80_0000#, "even midpoint");
      Assert (Bits (S.Round (S.Wide.Value'(True, 1.0 + 2.0 ** (-24) + 2.0 ** (-23))).Data) = 16#3F80_0002#, "even upper");
      --  Given a closed endpoint, when outside, then out_of_range.
      Assert (S.Sat_Vap_Pres (-100.0).Ok and then S.Sat_Vap_Pres (200.0).Ok, "endpoints");
      Assert (not S.Sat_Vap_Pres (200.5).Ok, "outside");
      Ada.Text_IO.Put_Line ("SI32 replay rows:" & Count'Image);
   end Run;
end Si32_Replay;
