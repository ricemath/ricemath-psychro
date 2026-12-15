with Ada.Strings.Unbounded;
with Ada.Directories; with Ada.Strings.Fixed; with Ada.Text_IO;
with Ada.Unchecked_Conversion; with Interfaces;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Inch_Pound;
with Ricemath_Psychro.Inch_Pound_32;
package body Ip_Replay is
   package P is new Ricemath_Psychro.Inch_Pound (Long_Float);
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
   function Pack (V : P.Value) return Answer is
     (if V.Ok then (True, [1 => V.Data, others => 0.0]) else (False, V.Failure));
   function Pack (V : S.Value) return Answer is
     (if V.Ok then (True, [1 => Long_Float (V.Data), others => 0.0]) else (False, V.Failure));
   function Pack (V : P.State_Result) return Answer is
     (if V.Ok then (True, [Long_Float (V.Value.Degree_Of_Saturation), Long_Float (V.Value.Hum_Ratio), Long_Float (V.Value.Moist_Air_Enthalpy), Long_Float (V.Value.Moist_Air_Volume), Long_Float (V.Value.Rel_Hum), Long_Float (V.Value.T_Dew_Point), Long_Float (V.Value.T_Wet_Bulb), Long_Float (V.Value.Vap_Pres)]) else (False, V.Failure));
   function Pack (V : S.State_Result) return Answer is
     (if V.Ok then (True, [Long_Float (V.Value.Degree_Of_Saturation), Long_Float (V.Value.Hum_Ratio), Long_Float (V.Value.Moist_Air_Enthalpy), Long_Float (V.Value.Moist_Air_Volume), Long_Float (V.Value.Rel_Hum), Long_Float (V.Value.T_Dew_Point), Long_Float (V.Value.T_Wet_Bulb), Long_Float (V.Value.Vap_Pres)]) else (False, V.Failure));
   function Call_Tail (Row : Document; Fn : String; Narrow, Rounded : Boolean; Bad_Name : String := "";
      Bad : Long_Float := 0.0) return Answer is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Long_Float is
        (if Name = Bad_Name then Bad elsif Rounded then Long_Float (Float (Number (Get (Inputs, Name))))
         else Number (Get (Inputs, Name)));
   begin
      if Fn = "sat_air_enthalpy" then
         return (if Narrow then Pack (S.Sat_Air_Enthalpy (Float (A ("t_dry_bulb")), Float (A ("pressure")))) else Pack (P.Sat_Air_Enthalpy (A ("t_dry_bulb"), A ("pressure"))));
      elsif Fn = "sat_hum_ratio" then
         return (if Narrow then Pack (S.Sat_Hum_Ratio (Float (A ("t_dry_bulb")), Float (A ("pressure")))) else Pack (P.Sat_Hum_Ratio (A ("t_dry_bulb"), A ("pressure"))));
      elsif Fn = "sat_vap_pres" then
         return (if Narrow then Pack (S.Sat_Vap_Pres (Float (A ("t_dry_bulb")))) else Pack (P.Sat_Vap_Pres (A ("t_dry_bulb"))));
      elsif Fn = "sea_level_pressure" then
         return (if Narrow then Pack (S.Sea_Level_Pressure (Float (A ("station_pressure")), Float (A ("altitude")), Float (A ("t_dry_bulb")))) else Pack (P.Sea_Level_Pressure (A ("station_pressure"), A ("altitude"), A ("t_dry_bulb"))));
      elsif Fn = "specific_hum_from_hum_ratio" then
         return (if Narrow then Pack (S.Specific_Hum_From_Hum_Ratio (Float (A ("hum_ratio")))) else Pack (P.Specific_Hum_From_Hum_Ratio (A ("hum_ratio"))));
      elsif Fn = "standard_atm_pressure" then
         return (if Narrow then Pack (S.Standard_Atm_Pressure (Float (A ("altitude")))) else Pack (P.Standard_Atm_Pressure (A ("altitude"))));
      elsif Fn = "standard_atm_temperature" then
         return (if Narrow then Pack (S.Standard_Atm_Temperature (Float (A ("altitude")))) else Pack (P.Standard_Atm_Temperature (A ("altitude"))));
      elsif Fn = "station_pressure" then
         return (if Narrow then Pack (S.Station_Pressure (Float (A ("sea_level_pressure")), Float (A ("altitude")), Float (A ("t_dry_bulb")))) else Pack (P.Station_Pressure (A ("sea_level_pressure"), A ("altitude"), A ("t_dry_bulb"))));
      elsif Fn = "t_dew_point_from_hum_ratio" then
         return (if Narrow then Pack (S.T_Dew_Point_From_Hum_Ratio (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.T_Dew_Point_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "t_dew_point_from_rel_hum" then
         return (if Narrow then Pack (S.T_Dew_Point_From_Rel_Hum (Float (A ("t_dry_bulb")), Float (A ("rel_hum")))) else Pack (P.T_Dew_Point_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))));
      elsif Fn = "t_dew_point_from_t_wet_bulb" then
         return (if Narrow then Pack (S.T_Dew_Point_From_T_Wet_Bulb (Float (A ("t_dry_bulb")), Float (A ("t_wet_bulb")), Float (A ("pressure")))) else Pack (P.T_Dew_Point_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))));
      elsif Fn = "t_dew_point_from_vap_pres" then
         return (if Narrow then Pack (S.T_Dew_Point_From_Vap_Pres (Float (A ("t_dry_bulb")), Float (A ("vap_pres")))) else Pack (P.T_Dew_Point_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))));
      elsif Fn = "t_dry_bulb_from_enthalpy_and_hum_ratio" then
         return (if Narrow then Pack (S.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (Float (A ("enthalpy")), Float (A ("hum_ratio")))) else Pack (P.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (A ("enthalpy"), A ("hum_ratio"))));
      elsif Fn = "t_dry_bulb_from_moist_air_volume_and_hum_ratio" then
         return (if Narrow then Pack (S.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio (Float (A ("volume")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio (A ("volume"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "t_fahrenheit_from_t_rankine" then
         return (if Narrow then Pack (S.T_Fahrenheit_From_T_Rankine (Float (A ("t_rankine")))) else Pack (P.T_Fahrenheit_From_T_Rankine (A ("t_rankine"))));
      elsif Fn = "t_rankine_from_t_fahrenheit" then
         return (if Narrow then Pack (S.T_Rankine_From_T_Fahrenheit (Float (A ("t_fahrenheit")))) else Pack (P.T_Rankine_From_T_Fahrenheit (A ("t_fahrenheit"))));
      elsif Fn = "t_wet_bulb_from_hum_ratio" then
         return (if Narrow then Pack (S.T_Wet_Bulb_From_Hum_Ratio (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.T_Wet_Bulb_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "t_wet_bulb_from_rel_hum" then
         return (if Narrow then Pack (S.T_Wet_Bulb_From_Rel_Hum (Float (A ("t_dry_bulb")), Float (A ("rel_hum")), Float (A ("pressure")))) else Pack (P.T_Wet_Bulb_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))));
      elsif Fn = "t_wet_bulb_from_t_dew_point" then
         return (if Narrow then Pack (S.T_Wet_Bulb_From_T_Dew_Point (Float (A ("t_dry_bulb")), Float (A ("t_dew_point")), Float (A ("pressure")))) else Pack (P.T_Wet_Bulb_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"), A ("pressure"))));
      elsif Fn = "vap_pres_from_hum_ratio" then
         return (if Narrow then Pack (S.Vap_Pres_From_Hum_Ratio (Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Vap_Pres_From_Hum_Ratio (A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "vap_pres_from_rel_hum" then
         return (if Narrow then Pack (S.Vap_Pres_From_Rel_Hum (Float (A ("t_dry_bulb")), Float (A ("rel_hum")))) else Pack (P.Vap_Pres_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))));
      elsif Fn = "vap_pres_from_t_dew_point" then
         return (if Narrow then Pack (S.Vap_Pres_From_T_Dew_Point (Float (A ("t_dew_point")))) else Pack (P.Vap_Pres_From_T_Dew_Point (A ("t_dew_point"))));
      elsif Fn = "vapor_pressure_deficit" then
         return (if Narrow then Pack (S.Vapor_Pressure_Deficit (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Vapor_Pressure_Deficit (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      else raise Fixture_Error with "unknown IP32 function " & Fn;
      end if;
   end Call_Tail;
   function Call (Row : Document; Fn : String; Narrow, Rounded : Boolean; Bad_Name : String := "";
      Bad : Long_Float := 0.0) return Answer is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Long_Float is
        (if Name = Bad_Name then Bad elsif Rounded then Long_Float (Float (Number (Get (Inputs, Name))))
         else Number (Get (Inputs, Name)));
   begin
      if Fn = "calc_from_rel_hum" then
         return (if Narrow then Pack (S.Calc_From_Rel_Hum (Float (A ("t_dry_bulb")), Float (A ("rel_hum")), Float (A ("pressure")))) else Pack (P.Calc_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))));
      elsif Fn = "calc_from_t_dew_point" then
         return (if Narrow then Pack (S.Calc_From_T_Dew_Point (Float (A ("t_dry_bulb")), Float (A ("t_dew_point")), Float (A ("pressure")))) else Pack (P.Calc_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"), A ("pressure"))));
      elsif Fn = "calc_from_t_wet_bulb" then
         return (if Narrow then Pack (S.Calc_From_T_Wet_Bulb (Float (A ("t_dry_bulb")), Float (A ("t_wet_bulb")), Float (A ("pressure")))) else Pack (P.Calc_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))));
      elsif Fn = "degree_of_saturation" then
         return (if Narrow then Pack (S.Degree_Of_Saturation (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Degree_Of_Saturation (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "dry_air_density" then
         return (if Narrow then Pack (S.Dry_Air_Density (Float (A ("t_dry_bulb")), Float (A ("pressure")))) else Pack (P.Dry_Air_Density (A ("t_dry_bulb"), A ("pressure"))));
      elsif Fn = "dry_air_enthalpy" then
         return (if Narrow then Pack (S.Dry_Air_Enthalpy (Float (A ("t_dry_bulb")))) else Pack (P.Dry_Air_Enthalpy (A ("t_dry_bulb"))));
      elsif Fn = "dry_air_volume" then
         return (if Narrow then Pack (S.Dry_Air_Volume (Float (A ("t_dry_bulb")), Float (A ("pressure")))) else Pack (P.Dry_Air_Volume (A ("t_dry_bulb"), A ("pressure"))));
      elsif Fn = "hum_ratio_from_enthalpy_and_t_dry_bulb" then
         return (if Narrow then Pack (S.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (Float (A ("enthalpy")), Float (A ("t_dry_bulb")))) else Pack (P.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (A ("enthalpy"), A ("t_dry_bulb"))));
      elsif Fn = "hum_ratio_from_rel_hum" then
         return (if Narrow then Pack (S.Hum_Ratio_From_Rel_Hum (Float (A ("t_dry_bulb")), Float (A ("rel_hum")), Float (A ("pressure")))) else Pack (P.Hum_Ratio_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))));
      elsif Fn = "hum_ratio_from_specific_hum" then
         return (if Narrow then Pack (S.Hum_Ratio_From_Specific_Hum (Float (A ("specific_hum")))) else Pack (P.Hum_Ratio_From_Specific_Hum (A ("specific_hum"))));
      elsif Fn = "hum_ratio_from_t_dew_point" then
         return (if Narrow then Pack (S.Hum_Ratio_From_T_Dew_Point (Float (A ("t_dew_point")), Float (A ("pressure")))) else Pack (P.Hum_Ratio_From_T_Dew_Point (A ("t_dew_point"), A ("pressure"))));
      elsif Fn = "hum_ratio_from_t_wet_bulb" then
         return (if Narrow then Pack (S.Hum_Ratio_From_T_Wet_Bulb (Float (A ("t_dry_bulb")), Float (A ("t_wet_bulb")), Float (A ("pressure")))) else Pack (P.Hum_Ratio_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))));
      elsif Fn = "hum_ratio_from_vap_pres" then
         return (if Narrow then Pack (S.Hum_Ratio_From_Vap_Pres (Float (A ("vap_pres")), Float (A ("pressure")))) else Pack (P.Hum_Ratio_From_Vap_Pres (A ("vap_pres"), A ("pressure"))));
      elsif Fn = "moist_air_density" then
         return (if Narrow then Pack (S.Moist_Air_Density (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Moist_Air_Density (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "moist_air_enthalpy" then
         return (if Narrow then Pack (S.Moist_Air_Enthalpy (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")))) else Pack (P.Moist_Air_Enthalpy (A ("t_dry_bulb"), A ("hum_ratio"))));
      elsif Fn = "moist_air_volume" then
         return (if Narrow then Pack (S.Moist_Air_Volume (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Moist_Air_Volume (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "rel_hum_from_hum_ratio" then
         return (if Narrow then Pack (S.Rel_Hum_From_Hum_Ratio (Float (A ("t_dry_bulb")), Float (A ("hum_ratio")), Float (A ("pressure")))) else Pack (P.Rel_Hum_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))));
      elsif Fn = "rel_hum_from_t_dew_point" then
         return (if Narrow then Pack (S.Rel_Hum_From_T_Dew_Point (Float (A ("t_dry_bulb")), Float (A ("t_dew_point")))) else Pack (P.Rel_Hum_From_T_Dew_Point (A ("t_dry_bulb"), A ("t_dew_point"))));
      elsif Fn = "rel_hum_from_t_wet_bulb" then
         return (if Narrow then Pack (S.Rel_Hum_From_T_Wet_Bulb (Float (A ("t_dry_bulb")), Float (A ("t_wet_bulb")), Float (A ("pressure")))) else Pack (P.Rel_Hum_From_T_Wet_Bulb (A ("t_dry_bulb"), A ("t_wet_bulb"), A ("pressure"))));
      elsif Fn = "rel_hum_from_vap_pres" then
         return (if Narrow then Pack (S.Rel_Hum_From_Vap_Pres (Float (A ("t_dry_bulb")), Float (A ("vap_pres")))) else Pack (P.Rel_Hum_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))));
      else return Call_Tail (Row, Fn, Narrow, Rounded, Bad_Name, Bad);
      end if;
   end Call;
   function Trimmed (E : Error) return Error is
      N : constant String := Ada.Strings.Fixed.Trim (E.Input, Ada.Strings.Right);
   begin
      return (N'Length, E.Kind, N);
   end Trimmed;
   function Ulps (Fn, Route : String) return Long_Float is
      File : Ada.Text_IO.File_Type;
      Active : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "spec/psychro/" & Fn & ".yaml");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Pos : constant Natural := Ada.Strings.Fixed.Index (Line, "f32_ulps:");
         begin
            if Ada.Strings.Fixed.Index (Line, "- kind:") > 0 then
               Active := Ada.Strings.Fixed.Index (Line, "- kind: " & Route) > 0;
            elsif Active and then Pos > 0 then
               Ada.Text_IO.Close (File);
               return Long_Float'Value (Line (Pos + 9 .. Line'Last));
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      raise Fixture_Error with "missing f32 tolerance " & Fn & Route;
   end Ulps;
   procedure Check_Row (Row, Config : Document; Fn : String) is
      V : constant Answer := Call (Row, Fn, False, False);
      S32 : constant Answer := Call (Row, Fn, True, True);
      Ref : constant Answer := Call (Row, Fn, False, True);
      Inputs : constant Document := Get (Row, "inputs");
      Exact : Boolean := True;
      Id : constant String := Fn & " " & Text (Get (Row, "id"));

   begin
      for I in 1 .. Length (Inputs) loop
         declare
            X : constant Long_Float := Number (Get (Inputs, Key (Inputs, I)));
         begin
            Exact := Exact and then (X /= X or else Long_Float (Float (X)) = X);
         end;
      end loop;
      if V.Ok then
         declare
            Expected : constant Document := Get (Row, "expected");
         begin
            for I in 1 .. Length (Expected) loop
               declare
                  Q : constant String := Key (Expected, I);
                  Index : constant Positive :=
                    (if Fn (Fn'First .. Fn'First + 3) /= "calc" then 1 else
                     (if Q = "degree_of_saturation" then 1 elsif Q = "hum_ratio" then 2
                      elsif Q = "moist_air_enthalpy" then 3 elsif Q = "moist_air_volume" then 4
                      elsif Q = "rel_hum" then 5 elsif Q = "t_dew_point" then 6
                      elsif Q = "t_wet_bulb" then 7 else 8));
               begin
                  Assert (Matches (Row, Config, Fn, Q, V.Data (Index)), Id & " f64 " & Q);
                  if Exact then
                     declare
                        Want : constant Long_Float := Number (Get (Expected, Q));
                        X : constant Float := abs Float (Want);
                        ULP : constant Long_Float := Long_Float (Float'Adjacent (X, Float'Last))
                          - Long_Float (X);
                     begin
                        Assert (S32.Ok and then (Matches (Row, Config, Fn, Q, S32.Data (Index))
                          or else abs (S32.Data (Index) - Want) <= Ulps (Fn, Text (Get (Row, "route"))) * ULP), Id & " f32 fixture");
                     end;
                  end if;
               end;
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
   function Read_Config return Document is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "wasm/replay-config.json");
      declare
         Line : Ada.Strings.Unbounded.Unbounded_String;
         use Ada.Strings.Unbounded;
      begin
         while not Ada.Text_IO.End_Of_File (File) loop
            Append (Line, Ada.Text_IO.Get_Line (File));
         end loop;
         Ada.Text_IO.Close (File);
         return Parse (To_String (Line));
      end;
   end Read_Config;
   procedure Nonfinite (Row : Document; Fn : String) is
      Inputs : constant Document := Get (Row, "inputs");
      Bad_Values : constant array (1 .. 3) of Long_Float :=
        [Number (Parse ("""NaN""")), Number (Parse ("""inf""")), Number (Parse ("""-inf"""))];
   begin
      for I in 1 .. Length (Inputs) loop
         for Bad of Bad_Values loop
            declare
               Name : constant String := Key (Inputs, I);
               A : constant Answer := Call (Row, Fn, True, True, Name, Bad);
               B : constant Answer := Call (Row, Fn, False, True, Name, Bad);
            begin
               Assert (not A.Ok and then not B.Ok and then A.Failure = B.Failure
                 and then A.Failure.Kind = Non_Finite, Fn & " nonfinite " & Name);
            end;
         end loop;
      end loop;
   end Nonfinite;
   procedure Edges is
      function From_Bits is new Ada.Unchecked_Conversion (Interfaces.Unsigned_32, Float);
      Tiny : constant Float := From_Bits (1);
      Huge : constant Float := Float'Last;
      V : S.Value;
      Endpoints : constant array (1 .. 2) of Float := [-148.0, 392.0];
      Humidities : constant array (1 .. 6) of Float :=
        [-Tiny, 0.0, Tiny, Float'Adjacent (1.0, 0.0), 1.0, Float'Adjacent (1.0, 2.0)];
      Pressures : constant array (1 .. 4) of Float := [-Tiny, -0.0, 0.0, Tiny];
   begin
      --  Given coefficient arithmetic, when narrowed, then round once.
      Assert (Bits (S.Dry_Air_Enthalpy (Tiny).Data) = 0, "positive underflow");
      Assert (Bits (S.Dry_Air_Enthalpy (-Tiny).Data) = 16#8000_0000#, "negative underflow");
      V := S.Moist_Air_Enthalpy (Huge, Huge);
      Assert (V.Ok and then Bits (V.Data) = 16#7F80_0000#, "overflow rounds to infinity");
      for Endpoint of Endpoints loop
         V := S.Sat_Vap_Pres (Endpoint);
         Assert (V.Ok, "closed endpoint");
         V := S.Sat_Vap_Pres (Float'Adjacent (Endpoint, 0.0));
         Assert (V.Ok, "inside endpoint");
         V := S.Sat_Vap_Pres (Float'Adjacent (Endpoint, Endpoint * 2.0));
         Assert (not V.Ok and then V.Failure.Kind = Out_Of_Range, "outside endpoint");
      end loop;
      for RH of Humidities loop
         V := S.Vap_Pres_From_Rel_Hum (25.0, RH);
         Assert (V.Ok = (RH >= 0.0 and then RH <= 1.0), "relative humidity boundary");
      end loop;
      for Pressure of Pressures loop
         V := S.Dry_Air_Density (25.0, Pressure);
         Assert (V.Ok = (Pressure > 0.0), "pressure boundary");
      end loop;
   end Edges;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Config : constant Document := Read_Config;
      Search : Ada.Directories.Search_Type;
      Entry_Item : Ada.Directories.Directory_Entry_Type;
      type Str is access constant String;
      Dirs : constant array (1 .. 3) of Str :=
        [new String'("oracle"), new String'("psychrolib"), new String'("table")];
      Count : Natural := 0;
   begin
      for Route of Dirs loop
         Ada.Directories.Start_Search (Search, "tests/fixtures/" & Route.all, "*.jsonl");
         while Ada.Directories.More_Entries (Search) loop
            Ada.Directories.Get_Next_Entry (Search, Entry_Item);
            declare
               Name : constant String := Ada.Directories.Simple_Name (Entry_Item);
               Checked : Boolean := False;
            begin
               for Row of Read_Rows (Ada.Directories.Full_Name (Entry_Item)) loop
                  if Text (Get (Row, "variant")) = "ip" then
                     Check_Row (Row, Config, Name (1 .. Name'Last - 6));
                     if not Checked then
                        Nonfinite (Row, Name (1 .. Name'Last - 6)); Checked := True;
                     end if;
                     Count := Count + 1;
                  end if;
               end loop;
            end;
         end loop;
         Ada.Directories.End_Search (Search);
      end loop;
      Assert (Count > 0, "no IP32 fixtures");
      Edges;
      Assert (Bits (S.Dry_Air_Enthalpy (1.5).Data) /= Bits (Multiply (0.240, 1.5)), "wide coefficient");
      Ada.Text_IO.Put_Line ("IP32 replay and round-once rows:" & Count'Image);
   end Run;
end Ip_Replay;
