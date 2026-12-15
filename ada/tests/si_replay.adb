with Ada.Directories; with Ada.Strings.Fixed; with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Si_Units;
package body Si_Replay is
   package S64 is new Ricemath_Psychro.Si_Units (Long_Float);
   package S32 is new Ricemath_Psychro.Si_Units (Float);
   type Str is access constant String;
   Names : constant array (1 .. 17) of Str :=
     [new String'("sat_vap_pres"), new String'("vap_pres_from_rel_hum"),
      new String'("rel_hum_from_vap_pres"), new String'("vap_pres_from_t_dew_point"),
      new String'("hum_ratio_from_vap_pres"), new String'("vap_pres_from_hum_ratio"),
      new String'("hum_ratio_from_rel_hum"), new String'("rel_hum_from_hum_ratio"),
      new String'("hum_ratio_from_t_dew_point"),
      new String'("rel_hum_from_t_dew_point"),
      new String'("t_dew_point_from_vap_pres"),
      new String'("t_dew_point_from_rel_hum"),
      new String'("t_dew_point_from_hum_ratio"),
      new String'("specific_hum_from_hum_ratio"),
      new String'("hum_ratio_from_specific_hum"),
      new String'("t_kelvin_from_t_celsius"),
      new String'("t_celsius_from_t_kelvin")];
   Routes : constant array (1 .. 4) of Str :=
     [new String'("oracle"), new String'("psychrolib"), new String'("table"), new String'("coolprop")];
   generic
      type Real is digits <>;
      with package P is new Ricemath_Psychro.Si_Units (Real);
   function Call (Row : Document; Fn : String; Round : Boolean;
      Bad_Name : String := ""; Bad_Value : Long_Float := 0.0) return P.Value;
   function Call (Row : Document; Fn : String; Round : Boolean;
      Bad_Name : String := ""; Bad_Value : Long_Float := 0.0) return P.Value is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Real is
        (if Name = Bad_Name then Real (Bad_Value)
         elsif Round then Real (Float (Number (Get (Inputs, Name))))
         else Real (Number (Get (Inputs, Name))));
   begin
      return
        (if Fn = "sat_vap_pres" then P.Sat_Vap_Pres (A ("t_dry_bulb"))
         elsif Fn = "vap_pres_from_rel_hum" then P.Vap_Pres_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
         elsif Fn = "rel_hum_from_vap_pres" then P.Rel_Hum_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
         elsif Fn = "vap_pres_from_t_dew_point" then P.Vap_Pres_From_T_Dew_Point (A ("t_dew_point"))
         elsif Fn = "hum_ratio_from_vap_pres" then P.Hum_Ratio_From_Vap_Pres (A ("vap_pres"), A ("pressure"))
         elsif Fn = "vap_pres_from_hum_ratio" then P.Vap_Pres_From_Hum_Ratio (A ("hum_ratio"), A ("pressure"))
         elsif Fn = "hum_ratio_from_rel_hum" then P.Hum_Ratio_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))
         elsif Fn = "rel_hum_from_hum_ratio" then P.Rel_Hum_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "hum_ratio_from_t_dew_point" then P.Hum_Ratio_From_T_Dew_Point (A ("t_dew_point"), A ("pressure"))
         elsif Fn = "rel_hum_from_t_dew_point" then P.Rel_Hum_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"))
         elsif Fn = "t_dew_point_from_vap_pres" then P.T_Dew_Point_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
         elsif Fn = "t_dew_point_from_rel_hum" then P.T_Dew_Point_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
         elsif Fn = "t_dew_point_from_hum_ratio" then P.T_Dew_Point_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "specific_hum_from_hum_ratio" then P.Specific_Hum_From_Hum_Ratio (A ("hum_ratio"))
         elsif Fn = "hum_ratio_from_specific_hum" then P.Hum_Ratio_From_Specific_Hum (A ("specific_hum"))
         elsif Fn = "t_kelvin_from_t_celsius" then P.T_Kelvin_From_T_Celsius (A ("t_celsius"))
         elsif Fn = "t_celsius_from_t_kelvin" then P.T_Celsius_From_T_Kelvin (A ("t_kelvin"))
         else raise Fixture_Error with "unknown SI function " & Fn);
   end Call;
   function C64 is new Call (Long_Float, S64);
   function C32 is new Call (Float, S32);
   function Read_All (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Ada.Strings.Unbounded.Unbounded_String;
   begin Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Ada.Strings.Unbounded.Append (Text, Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Ada.Strings.Unbounded.To_String (Text);
   end Read_All;
   function Trimmed (E : Error) return Error is
      N : constant String := Ada.Strings.Fixed.Trim (E.Input, Ada.Strings.Right);
   begin return (Length => N'Length, Kind => E.Kind, Input => N);
   end Trimmed;
   --  Given a fixture row, when replayed in f64 and f32, then it passes.
   procedure Check_Row (Row, Config : Document; Fn : String) is
      V : constant S64.Value := C64 (Row, Fn, False);
      W : constant S32.Value := C32 (Row, Fn, True);
      Inputs : constant Document := Get (Row, "inputs");
      Id : constant String := Fn & " " & Text (Get (Row, "id"));
      Exact : constant Boolean := (for all I in 1 .. Length (Inputs) =>
        Number (Get (Inputs, Key (Inputs, I))) =
          Long_Float (Float (Number (Get (Inputs, Key (Inputs, I))))));
   begin
      if V.Ok then
         declare Expected : constant Document := Get (Row, "expected");
            Q : constant String := Key (Expected, 1);
         begin
            Assert (Matches (Row, Config, Fn, Q, V.Data), Id & " f64");
            --  Stated f32 bound: within relative 1.0e-3 of the f64 value, inputs exact in f32.
            if Exact then
               Assert (W.Ok and then abs (Long_Float (W.Data) - V.Data) <= 1.0e-3 * abs V.Data + 1.0e-6,
                       Id & " f32");
            end if;
         end;
      else
         Assert (Matches_Error (Row, Trimmed (V.Failure)), Id & " f64 error");
         if Exact then
            Assert (not W.Ok and then Trimmed (W.Failure) = Trimmed (V.Failure), Id & " f32 error");
         end if;
      end if;
   end Check_Row;
   procedure Nonfinite_Inputs (Row : Document; Fn : String) is
      Inputs : constant Document := Get (Row, "inputs");
      Bad : constant array (1 .. 3) of Long_Float :=
        [Number (Parse ("""NaN""")), Number (Parse ("""Infinity""")),
         Number (Parse ("""-Infinity"""))];
      V : S64.Value;
      W : S32.Value;
   begin
      --  Given any argument, when non-finite, then both types name that input.
      for I in 1 .. Length (Inputs) loop
         for X of Bad loop
            V := C64 (Row, Fn, False, Key (Inputs, I), X);
            W := C32 (Row, Fn, True, Key (Inputs, I), X);
            Assert (not V.Ok and then not W.Ok and then
              V.Failure.Kind = Non_Finite and then W.Failure.Kind = Non_Finite
              and then Trimmed (V.Failure).Input = Key (Inputs, I)
              and then Trimmed (W.Failure).Input = Key (Inputs, I),
              Fn & " non-finite kind and input");
         end loop;
      end loop;
   end Nonfinite_Inputs;
   generic
      type Real is digits <>;
      with package P is new Ricemath_Psychro.Si_Units (Real);
   procedure Edges;
   procedure Edges is
      Low : constant P.Value := P.Sat_Vap_Pres (-100.0);
      High : constant P.Value := P.Sat_Vap_Pres (200.0);
      V, Q : P.Value;
      W : Real;
      procedure Error_Is (X : P.Value; Kind : Error_Kind; Name : String) is
      begin
         Assert (not X.Ok and then X.Failure.Kind = Kind
           and then Trimmed (X.Failure).Input = Name, "SI error " & Name);
      end Error_Is;
   begin
      --  Given endpoint pressures, when inverted, then both ends are valid.
      --  Port of tests/hardening.rs endpoint acceptance and rejection.
      V := P.T_Dew_Point_From_Vap_Pres (200.0, Low.Data);
      Assert (V.Ok and then abs (V.Data + 100.0) <= Real'Max (1.0e-9, 1600.0 * Real'Model_Epsilon),
        "lowest dew point");
      V := P.T_Dew_Point_From_Vap_Pres (200.0, High.Data);
      Assert (V.Ok and then abs (V.Data - 200.0) <= Real'Max (1.0e-9, 1600.0 * Real'Model_Epsilon),
        "highest dew point");
      Error_Is (P.T_Dew_Point_From_Vap_Pres
        (200.0, Real'Adjacent (Low.Data, 0.0)), Out_Of_Range, "vap_pres");
      Error_Is (P.T_Dew_Point_From_Vap_Pres
        (200.0, Real'Adjacent (High.Data, Real'Last)), Out_Of_Range, "vap_pres");
      --  Given conflicting invalid inputs, when checked, then Rust order holds.
      Error_Is (P.T_Dew_Point_From_Vap_Pres (201.0, 0.0), Out_Of_Range, "vap_pres");
      Error_Is (P.T_Dew_Point_From_Vap_Pres (201.0, 1000.0), Out_Of_Range, "t_dry_bulb");
      Error_Is (P.Rel_Hum_From_T_Dew_Point (201.0, 202.0), Inconsistent_Inputs, "t_dew_point");
      Error_Is (P.T_Dew_Point_From_Hum_Ratio (201.0, -1.0, 0.0), Out_Of_Range, "hum_ratio");
      Error_Is (P.T_Dew_Point_From_Rel_Hum (20.0, 0.0), Out_Of_Range, "rel_hum");
      Error_Is (P.Hum_Ratio_From_Specific_Hum (1.0), Out_Of_Range, "specific_hum");
      --  Given humidity ratios, when converted and inverted, then mass is kept.
      --  Port of tests/properties.rs specific_hum_round_trip, at each precision.
      for I in 1 .. 100 loop
         W := Real (I) / 1000.0;
         Q := P.Specific_Hum_From_Hum_Ratio (W);
         V := P.Hum_Ratio_From_Specific_Hum (Q.Data);
         Assert (V.Ok and then abs (V.Data - W) <=
           8.0 * Real'Model_Epsilon * W * (1.0 + W), "specific humidity round trip");
      end loop;
      V := P.T_Celsius_From_T_Kelvin (P.T_Kelvin_From_T_Celsius (20.0).Data);
      Assert (V.Ok and then V.Data = 20.0, "temperature round trip");
   end Edges;
   procedure Edges_64 is new Edges (Long_Float, S64);
   procedure Edges_32 is new Edges (Float, S32);
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Config : constant Document := Parse (Read_All ("wasm/replay-config.json"));
      Count : Natural := 0;
   begin
      Edges_64;
      Edges_32;
      for Fn of Names loop
         declare Tested_Nonfinite : Boolean := False;
         begin
         for Route of Routes loop
            declare Path : constant String := "tests/fixtures/" & Route.all & "/" & Fn.all & ".jsonl";
            begin
               if Ada.Directories.Exists (Path) then
                  for Row of Read_Rows (Path) loop
                     if Text (Get (Row, "variant")) = "si" then
                        if not Tested_Nonfinite then
                           Nonfinite_Inputs (Row, Fn.all);
                           Tested_Nonfinite := True;
                        end if;
                        Check_Row (Row, Config, Fn.all);
                        Count := Count + 1;
                     end if;
                  end loop;
               end if;
            end;
         end loop;
         end;
      end loop;
      Assert (Count > 0, "no SI rows replayed");
      Ada.Text_IO.Put_Line ("SI replay rows:" & Count'Image);
   end Run;
end Si_Replay;
