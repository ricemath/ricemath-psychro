with Ada.Strings.Unbounded;
with Ada.Directories; with Ada.Strings.Fixed; with Ada.Text_IO;
with Ada.Unchecked_Conversion; with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Inch_Pound_32;
package body Ip_Replay is
   package S is new Ricemath_Psychro.Inch_Pound_32 (Float);
   use type Interfaces.Unsigned_32;
   function Multiply (A, B : Float) return Float is (A * B);
   function Bits is new Ada.Unchecked_Conversion (Float, Interfaces.Unsigned_32);
   type Values is array (Positive range 1 .. 8) of Long_Float;
   type Answer (Ok : Boolean := False) is record
      case Ok is
         when True => Data : Values;
         when False => Failure : Error (Max_Name);
      end case;
   end record;
   generic
      type Real is digits <>;
      with package P is new Ricemath_Psychro.Inch_Pound_32 (Real);
   function Dispatch (Row : Document; Fn : String; Round : Boolean) return Answer;
   function Dispatch (Row : Document; Fn : String; Round : Boolean) return Answer is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Real is
        (if Round then Real (Float (Number (Get (Inputs, Name))))
         else Real (Number (Get (Inputs, Name))));
      function Pack (V : P.Value) return Answer is
        (if V.Ok then (True, [1 => Long_Float (V.Data), others => 0.0])
         else (False, V.Failure));
      function Pack (V : P.State_Result) return Answer is
        (if V.Ok then (True, [Long_Float (V.Value.Degree_Of_Saturation), Long_Float (V.Value.Hum_Ratio), Long_Float (V.Value.Moist_Air_Enthalpy), Long_Float (V.Value.Moist_Air_Volume), Long_Float (V.Value.Rel_Hum), Long_Float (V.Value.T_Dew_Point), Long_Float (V.Value.T_Wet_Bulb), Long_Float (V.Value.Vap_Pres)])
         else (False, V.Failure));
   begin if Fn = "calc_from_rel_hum" then
         return Pack (P.Calc_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure")));
      elsif Fn = "calc_from_t_dew_point" then
         return Pack (P.Calc_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"), A ("pressure")));
      elsif Fn = "calc_from_t_wet_bulb" then
         return Pack (P.Calc_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure")));
      else
         return Pack
           (if Fn = "degree_of_saturation" then P.Degree_Of_Saturation (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "dry_air_density" then P.Dry_Air_Density (A ("t_dry_bulb"), A ("pressure"))
            elsif Fn = "dry_air_enthalpy" then P.Dry_Air_Enthalpy (A ("t_dry_bulb"))
            elsif Fn = "dry_air_volume" then P.Dry_Air_Volume (A ("t_dry_bulb"), A ("pressure"))
            elsif Fn = "hum_ratio_from_enthalpy_and_t_dry_bulb" then P.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (A ("enthalpy"), A ("t_dry_bulb"))
            elsif Fn = "hum_ratio_from_rel_hum" then P.Hum_Ratio_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))
            elsif Fn = "hum_ratio_from_specific_hum" then P.Hum_Ratio_From_Specific_Hum (A ("specific_hum"))
            elsif Fn = "hum_ratio_from_t_dew_point" then P.Hum_Ratio_From_T_Dew_Point (A ("t_dew_point"), A ("pressure"))
            elsif Fn = "hum_ratio_from_t_wet_bulb" then P.Hum_Ratio_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))
            elsif Fn = "hum_ratio_from_vap_pres" then P.Hum_Ratio_From_Vap_Pres (A ("vap_pres"), A ("pressure"))
            elsif Fn = "moist_air_density" then P.Moist_Air_Density (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "moist_air_enthalpy" then P.Moist_Air_Enthalpy (A ("t_dry_bulb"), A ("hum_ratio"))
            elsif Fn = "moist_air_volume" then P.Moist_Air_Volume (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "rel_hum_from_hum_ratio" then P.Rel_Hum_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "rel_hum_from_t_dew_point" then P.Rel_Hum_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"))
            elsif Fn = "rel_hum_from_t_wet_bulb" then P.Rel_Hum_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))
            elsif Fn = "rel_hum_from_vap_pres" then P.Rel_Hum_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
            elsif Fn = "sat_air_enthalpy" then P.Sat_Air_Enthalpy (A ("t_dry_bulb"), A ("pressure"))
            elsif Fn = "sat_hum_ratio" then P.Sat_Hum_Ratio (A ("t_dry_bulb"), A ("pressure"))
            elsif Fn = "sat_vap_pres" then P.Sat_Vap_Pres (A ("t_dry_bulb"))
            elsif Fn = "sea_level_pressure" then P.Sea_Level_Pressure (A ("station_pressure"), A ("altitude"), A ("t_dry_bulb"))
            elsif Fn = "specific_hum_from_hum_ratio" then P.Specific_Hum_From_Hum_Ratio (A ("hum_ratio"))
            elsif Fn = "standard_atm_pressure" then P.Standard_Atm_Pressure (A ("altitude"))
            elsif Fn = "standard_atm_temperature" then P.Standard_Atm_Temperature (A ("altitude"))
            elsif Fn = "station_pressure" then P.Station_Pressure (A ("sea_level_pressure"), A ("altitude"), A ("t_dry_bulb"))
            elsif Fn = "t_dew_point_from_hum_ratio" then P.T_Dew_Point_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "t_dew_point_from_rel_hum" then P.T_Dew_Point_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
            elsif Fn = "t_dew_point_from_t_wet_bulb" then P.T_Dew_Point_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))
            elsif Fn = "t_dew_point_from_vap_pres" then P.T_Dew_Point_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
            elsif Fn = "t_dry_bulb_from_enthalpy_and_hum_ratio" then P.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (A ("enthalpy"), A ("hum_ratio"))
            elsif Fn = "t_dry_bulb_from_moist_air_volume_and_hum_ratio" then P.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio (A ("volume"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "t_fahrenheit_from_t_rankine" then P.T_Fahrenheit_From_T_Rankine (A ("t_rankine"))
            elsif Fn = "t_rankine_from_t_fahrenheit" then P.T_Rankine_From_T_Fahrenheit (A ("t_fahrenheit"))
            elsif Fn = "t_wet_bulb_from_hum_ratio" then P.T_Wet_Bulb_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            elsif Fn = "t_wet_bulb_from_rel_hum" then P.T_Wet_Bulb_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))
            elsif Fn = "t_wet_bulb_from_t_dew_point" then P.T_Wet_Bulb_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"), A ("pressure"))
            elsif Fn = "vap_pres_from_hum_ratio" then P.Vap_Pres_From_Hum_Ratio (A ("hum_ratio"), A ("pressure"))
            elsif Fn = "vap_pres_from_rel_hum" then P.Vap_Pres_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
            elsif Fn = "vap_pres_from_t_dew_point" then P.Vap_Pres_From_T_Dew_Point (A ("t_dew_point"))
            elsif Fn = "vapor_pressure_deficit" then P.Vapor_Pressure_Deficit (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
            else raise Fixture_Error with "unknown IP32 function " & Fn);
      end if;
   end Dispatch;
   package P64 is new Ricemath_Psychro.Inch_Pound_32 (Long_Float);
   function Call_32 is new Dispatch (Float, S);
   function Call_64 is new Dispatch (Long_Float, P64);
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
   --  The error of a row, with the input name cut to its own length.
   function Trimmed (E : Error) return Error is
      Name : constant String := Ada.Strings.Fixed.Trim (E.Input, Ada.Strings.Right);
   begin return (Length => Name'Length, Kind => E.Kind, Input => Name);
   end Trimmed;
   function Ulps (Fn, Route : String) return Long_Float is
      Spec : constant String := Read_All ("spec/psychro/" & Fn & ".yaml");
      Start : constant Positive := Ada.Strings.Fixed.Index (Spec, "- kind: " & Route);
      Pos : constant Positive := Ada.Strings.Fixed.Index (Spec, "f32_ulps:", Start) + 9;
      Last : Positive := Pos;
   begin
      while Spec (Last) in ' ' | '0' .. '9' | '.' | 'e' | 'E' | '+' | '-' loop Last := Last + 1; end loop;
      return Long_Float'Value (Spec (Pos .. Last - 1));
   end Ulps;
   procedure Check_Row (Row, Config : Document; Fn : String) is
      V : constant Answer := Call_64 (Row, Fn, False);
      S32 : constant Answer := Call_32 (Row, Fn, True);
      Ref : constant Answer := Call_64 (Row, Fn, True);
      Inputs : constant Document := Get (Row, "inputs");
      Exact : constant Boolean := (for all I in 1 .. Length (Inputs) =>
        Number (Get (Inputs, Key (Inputs, I))) =
          Long_Float (Float (Number (Get (Inputs, Key (Inputs, I))))));
      Id : constant String := Fn & " " & Text (Get (Row, "id"));
   begin
      if V.Ok then
         declare Expected : constant Document := Get (Row, "expected");
         begin for I in 1 .. Length (Expected) loop
               declare Q : constant String := Key (Expected, I);
                  Index : constant Positive :=
                    (if Fn (Fn'First .. Fn'First + 3) /= "calc" then 1 else
                     (if Q = "degree_of_saturation" then 1 elsif Q = "hum_ratio" then 2
                      elsif Q = "moist_air_enthalpy" then 3 elsif Q = "moist_air_volume" then 4
                      elsif Q = "rel_hum" then 5 elsif Q = "t_dew_point" then 6
                      elsif Q = "t_wet_bulb" then 7 else 8));
               begin Assert (Matches (Row, Config, Fn, Q, V.Data (Index)), Id & " f64 " & Q);
                  if Exact then
                     declare Want : constant Long_Float := Number (Get (Expected, Q));
                        X : constant Float := abs Float (Want);
                        ULP : constant Long_Float := Long_Float (Float'Adjacent (X, Float'Last))
                          - Long_Float (X);
                     begin Assert (S32.Ok and then (Matches (Row, Config, Fn, Q, S32.Data (Index))
                          or else abs (S32.Data (Index) - Want) <= Ulps (Fn, Text (Get (Row, "route"))) * ULP), Id & " f32 fixture");
                     end;
                  end if; end;
            end loop;
         end;
      else
         Assert (Matches_Error (Row, Trimmed (V.Failure)), Id & " f64 error");
      end if;
      Assert (S32.Ok = Ref.Ok, Id & " f32 kind");
      if Ref.Ok then
         for I in 1 .. 8 loop
            Assert (Bits (Float (S32.Data (I))) = Bits (Float (Ref.Data (I))), Id & " round once");
         end loop;
      else
         Assert (S32.Failure = Ref.Failure, Id & " f32 error kind and input");
      end if;
   end Check_Row;
   procedure Nonfinite_Inputs (Row : Document; Fn : String) is
      Inputs : constant Document := Get (Row, "inputs");
      Bad : constant array (1 .. 3) of Document :=
        [Parse ("""NaN"""), Parse ("""Infinity"""), Parse ("""-Infinity""")];
   begin
      --  Given each argument, when non-finite, then preserve kind and name.
      for I in 1 .. Length (Inputs) loop
         for X of Bad loop
            declare
               Changed : Ada.Strings.Unbounded.Unbounded_String;
            begin
               Ada.Strings.Unbounded.Append (Changed, "{""inputs"":{");
               for J in 1 .. Length (Inputs) loop
                  if J > 1 then Ada.Strings.Unbounded.Append (Changed, ","); end if;
                  Ada.Strings.Unbounded.Append (Changed, """" & Key (Inputs, J) & """:");
                  Ada.Strings.Unbounded.Append (Changed,
                    Ada.Strings.Unbounded.To_String
                      (Ada.Strings.Unbounded.Unbounded_String
                         (if I = J then X else Get (Inputs, Key (Inputs, J)))));
               end loop;
               Ada.Strings.Unbounded.Append (Changed, "}}");
               declare
                  Probe : constant Document := Document (Changed);
                  V : constant Answer := Call_32 (Probe, Fn, True);
                  Ref : constant Answer := Call_64 (Probe, Fn, True);
               begin
                  Assert (not V.Ok and then not Ref.Ok, Fn & " non-finite accepted");
                  Assert (V.Failure = Ref.Failure and then V.Failure.Kind = Non_Finite
                    and then Trimmed (V.Failure).Input = Key (Inputs, I),
                    Fn & " non-finite kind and input");
               end;
            end;
         end loop;
      end loop;
   end Nonfinite_Inputs;
   procedure Edges is
      function From_Bits is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      Tiny : constant Float := From_Bits (1);
      Huge : constant Float := Float'Last;
      V : S.Value;
      Halfway : constant Long_Float := 1.0 + 2.0 ** (-24);
      Endpoints : constant array (1 .. 2) of Float := [-148.0, 392.0];
      Humidities : constant array (1 .. 6) of Float :=
        [-Tiny, 0.0, Tiny, Float'Adjacent (1.0, 0.0), 1.0, Float'Adjacent (1.0, 2.0)];
      Pressures : constant array (1 .. 4) of Float := [-Tiny, -0.0, 0.0, Tiny];
   begin
      --  Given a binary64 midpoint, when narrowed, then ties go to even.
      Assert (Bits (S.Round (S.Wide.Value'(True, Halfway)).Data) =
        16#3F80_0000#, "even lower midpoint");
      Assert (Bits (S.Round (S.Wide.Value'(True, Halfway + 2.0 ** (-23))).Data) =
        16#3F80_0002#, "even upper midpoint");
      --  Given coefficient arithmetic, when narrowed, then round once.
      Assert (Bits (S.Dry_Air_Enthalpy (Tiny).Data) = 0, "positive underflow");
      Assert (Bits (S.Dry_Air_Enthalpy (-Tiny).Data) = 16#8000_0000#, "negative underflow");
      V := S.Moist_Air_Enthalpy (Huge, Huge);
      Assert (V.Ok and then Bits (V.Data) = 16#7F80_0000#, "overflow rounds to infinity");
      --  Given wet > dry and invalid pressure, composites check wet first.
      Assert (S.Rel_Hum_From_T_Wet_Bulb (25.0, 26.0, 0.0).Failure.Kind = Inconsistent_Inputs, "wet first");
      Assert (S.T_Dew_Point_From_T_Wet_Bulb (25.0, 26.0, 0.0).Failure.Kind = Inconsistent_Inputs, "dew wet first");
      Assert (S.Calc_From_T_Wet_Bulb (25.0, 26.0, 0.0).Failure.Kind = Out_Of_Range, "bundle pressure first");
      for Endpoint of Endpoints loop
         Assert (S.Sat_Vap_Pres (Endpoint).Ok, "closed endpoint");
         Assert (S.Sat_Vap_Pres (Float'Adjacent (Endpoint, 0.0)).Ok, "inside endpoint");
         V := S.Sat_Vap_Pres (Float'Adjacent (Endpoint, Endpoint * 2.0));
         Assert (not V.Ok and then V.Failure.Kind = Out_Of_Range, "outside endpoint");
      end loop;
      for RH of Humidities loop
         Assert (S.Vap_Pres_From_Rel_Hum (25.0, RH).Ok = (RH >= 0.0 and then RH <= 1.0), "relative humidity boundary");
      end loop;
      for Pressure of Pressures loop
         Assert (S.Dry_Air_Density (25.0, Pressure).Ok = (Pressure > 0.0), "pressure boundary");
      end loop;
   end Edges;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Config : constant Document := Parse (Read_All ("wasm/replay-config.json"));
      Search : Ada.Directories.Search_Type;
      Entry_Item : Ada.Directories.Directory_Entry_Type;
      type Str is access constant String;
      Dirs : constant array (1 .. 3) of Str :=
        [new String'("oracle"), new String'("psychrolib"), new String'("table")];
      Count, Functions : Natural := 0;
   begin for Route of Dirs loop
         Ada.Directories.Start_Search (Search, "tests/fixtures/" & Route.all, "*.jsonl");
         while Ada.Directories.More_Entries (Search) loop
            Ada.Directories.Get_Next_Entry (Search, Entry_Item);
            declare Name : constant String := Ada.Directories.Simple_Name (Entry_Item);
               Checked : Boolean := False;
            begin for Row of Read_Rows (Ada.Directories.Full_Name (Entry_Item)) loop
                  if Text (Get (Row, "variant")) = "ip" then
                     if Route.all = "oracle" and then not Checked then
                        Nonfinite_Inputs (Row, Name (1 .. Name'Last - 6));
                        Functions := Functions + 1;
                        Checked := True;
                     end if;
                     Check_Row (Row, Config, Name (1 .. Name'Last - 6));
                     Count := Count + 1;
                  end if; end loop;
            end;
         end loop;
         Ada.Directories.End_Search (Search);
      end loop;
      Assert (Functions = 43, "IP32 public inventory differs");
      Assert (Count > 0, "no IP32 fixtures");
      Edges;
      Assert (Bits (S.Dry_Air_Enthalpy (1.5).Data) /= Bits (Multiply (0.240, 1.5)), "wide coefficient");
      Ada.Text_IO.Put_Line ("IP32 replay and round-once rows:" & Count'Image);
   end Run;
end Ip_Replay;
