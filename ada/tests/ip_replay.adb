with Ada.Characters.Handling;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Inch_Pound;

package body Ip_Replay is

   package P32 is new Ricemath_Psychro.Inch_Pound (Float);
   package P64 is new Ricemath_Psychro.Inch_Pound (Long_Float);

   Names : constant array (Positive range <>) of access constant String :=
     [new String'("sat_vap_pres"), new String'("vap_pres_from_rel_hum"),
      new String'("rel_hum_from_vap_pres"), new String'("vap_pres_from_t_dew_point"),
      new String'("hum_ratio_from_vap_pres"), new String'("vap_pres_from_hum_ratio"),
      new String'("hum_ratio_from_rel_hum"), new String'("rel_hum_from_hum_ratio"),
      new String'("specific_hum_from_hum_ratio"), new String'("hum_ratio_from_specific_hum"),
      new String'("sat_hum_ratio"), new String'("moist_air_enthalpy"),
      new String'("sat_air_enthalpy"), new String'("degree_of_saturation"),
      new String'("vapor_pressure_deficit"), new String'("dry_air_enthalpy"),
      new String'("dry_air_volume"), new String'("dry_air_density"),
      new String'("moist_air_volume"), new String'("moist_air_density"),
      new String'("t_dry_bulb_from_enthalpy_and_hum_ratio"),
      new String'("hum_ratio_from_enthalpy_and_t_dry_bulb"),
      new String'("standard_atm_pressure"), new String'("standard_atm_temperature"),
      new String'("sea_level_pressure"), new String'("station_pressure"),
      new String'("t_fahrenheit_from_t_rankine"), new String'("t_rankine_from_t_fahrenheit")];

   function Read_All (Path : String) return String is
      File : Ada.Text_IO.File_Type;
      Text : Ada.Strings.Unbounded.Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Ada.Strings.Unbounded.Append (Text, Ada.Text_IO.Get_Line (File));
      end loop;
      Ada.Text_IO.Close (File);
      return Ada.Strings.Unbounded.To_String (Text);
   end Read_All;

   --  The error of a row, with the input name cut to its own length.
   function Trimmed (E : Error) return Error is
      Name : constant String := Ada.Strings.Fixed.Trim (E.Input, Ada.Strings.Right);
   begin
      return (Length => Name'Length, Kind => E.Kind, Input => Name);
   end Trimmed;

   generic
      type Real is digits <>;
      with package P is new Ricemath_Psychro.Inch_Pound (Real);
   procedure Replay_One (Row, Config : Document; Fn : String; Count : in out Natural);

   procedure Replay_One (Row, Config : Document; Fn : String; Count : in out Natural) is
      Inputs : constant Document := Get (Row, "inputs");
      function A (Name : String) return Real is (Real (Number (Get (Inputs, Name))));
      function Call return P.Value is
        (if Fn = "sat_vap_pres" then P.Sat_Vap_Pres (A ("t_dry_bulb"))
         elsif Fn = "vap_pres_from_rel_hum" then P.Vap_Pres_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"))
         elsif Fn = "rel_hum_from_vap_pres" then P.Rel_Hum_From_Vap_Pres (A ("t_dry_bulb"), A ("vap_pres"))
         elsif Fn = "vap_pres_from_t_dew_point" then P.Vap_Pres_From_T_Dew_Point (A ("t_dew_point"))
         elsif Fn = "hum_ratio_from_vap_pres" then P.Hum_Ratio_From_Vap_Pres (A ("vap_pres"), A ("pressure"))
         elsif Fn = "vap_pres_from_hum_ratio" then P.Vap_Pres_From_Hum_Ratio (A ("hum_ratio"), A ("pressure"))
         elsif Fn = "hum_ratio_from_rel_hum" then
           P.Hum_Ratio_From_Rel_Hum (A ("t_dry_bulb"), A ("rel_hum"), A ("pressure"))
         elsif Fn = "rel_hum_from_hum_ratio" then
           P.Rel_Hum_From_Hum_Ratio (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "specific_hum_from_hum_ratio" then P.Specific_Hum_From_Hum_Ratio (A ("hum_ratio"))
         elsif Fn = "hum_ratio_from_specific_hum" then P.Hum_Ratio_From_Specific_Hum (A ("specific_hum"))
         elsif Fn = "sat_hum_ratio" then P.Sat_Hum_Ratio (A ("t_dry_bulb"), A ("pressure"))
         elsif Fn = "moist_air_enthalpy" then P.Moist_Air_Enthalpy (A ("t_dry_bulb"), A ("hum_ratio"))
         elsif Fn = "sat_air_enthalpy" then P.Sat_Air_Enthalpy (A ("t_dry_bulb"), A ("pressure"))
         elsif Fn = "degree_of_saturation" then
           P.Degree_Of_Saturation (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "vapor_pressure_deficit" then
           P.Vapor_Pressure_Deficit (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "dry_air_enthalpy" then P.Dry_Air_Enthalpy (A ("t_dry_bulb"))
         elsif Fn = "dry_air_volume" then P.Dry_Air_Volume (A ("t_dry_bulb"), A ("pressure"))
         elsif Fn = "dry_air_density" then P.Dry_Air_Density (A ("t_dry_bulb"), A ("pressure"))
         elsif Fn = "moist_air_volume" then
           P.Moist_Air_Volume (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "moist_air_density" then
           P.Moist_Air_Density (A ("t_dry_bulb"), A ("hum_ratio"), A ("pressure"))
         elsif Fn = "t_dry_bulb_from_enthalpy_and_hum_ratio" then
           P.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (A ("enthalpy"), A ("hum_ratio"))
         elsif Fn = "hum_ratio_from_enthalpy_and_t_dry_bulb" then
           P.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (A ("enthalpy"), A ("t_dry_bulb"))
         elsif Fn = "standard_atm_pressure" then P.Standard_Atm_Pressure (A ("altitude"))
         elsif Fn = "standard_atm_temperature" then P.Standard_Atm_Temperature (A ("altitude"))
         elsif Fn = "sea_level_pressure" then
           P.Sea_Level_Pressure (A ("station_pressure"), A ("altitude"), A ("t_dry_bulb"))
         elsif Fn = "station_pressure" then
           P.Station_Pressure (A ("sea_level_pressure"), A ("altitude"), A ("t_dry_bulb"))
         elsif Fn = "t_fahrenheit_from_t_rankine" then P.T_Fahrenheit_From_T_Rankine (A ("t_rankine"))
         else P.T_Rankine_From_T_Fahrenheit (A ("t_fahrenheit")));
      V : constant P.Value := Call;
      Id : constant String := Text (Get (Row, "id"));
   begin
      Count := Count + 1;
      if Length (Get (Row, "error")) > 0 or else Text (Get (Row, "error")) /= "" then
         null;
      end if;
      if V.Ok then
         declare
            Quantity : constant String := Key (Get (Row, "expected"), 1);
         begin
            Assert (Matches (Row, Config, Fn, Quantity, Long_Float (V.Data)), Id);
         end;
      else
         Assert (Matches_Error (Row, Trimmed (V.Failure)), Id & ": error kind or input");
      end if;
   end Replay_One;

   procedure Run_32 is new Replay_One (Float, P32);
   procedure Run_64 is new Replay_One (Long_Float, P64);

   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Config : constant Document := Parse (Read_All ("wasm/replay-config.json"));
      Dirs   : constant array (1 .. 3) of access constant String :=
        [new String'("tests/fixtures/oracle"), new String'("tests/fixtures/table"),
         new String'("tests/fixtures/psychrolib")];
      Count  : Natural := 0;
   begin
      for Dir of Dirs loop
         for Name of Names loop
            declare
               Path : constant String := Dir.all & "/" & Name.all & ".jsonl";
            begin
               if Ada.Directories.Exists (Path) then
                  for Row of Read_Rows (Path) loop
                     if Text (Get (Row, "variant")) = "ip" then
                        Run_64 (Row, Config, Name.all, Count);
                        Run_32 (Row, Config, Name.all, Count);
                     end if;
                  end loop;
               end if;
            end;
         end loop;
      end loop;
      Ada.Text_IO.Put_Line ("IP replay rows (f64 and f32):" & Count'Image);
      Assert (Count > 0, "no IP fixture row replayed");
   end Run;

end Ip_Replay;
