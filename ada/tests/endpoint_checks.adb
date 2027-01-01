with Ada.Text_IO;
with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Ricemath_Psychro.Inch_Pound;
with Ricemath_Psychro.Inch_Pound_32;
with Ricemath_Psychro.Si_Units;
package body Endpoint_Checks is
   package S64 is new Ricemath_Psychro.Si_Units (Long_Float);
   package S32 is new Ricemath_Psychro.Si_Units (Float);
   package P64 is new Ricemath_Psychro.Inch_Pound (Long_Float);
   package P32 is new Ricemath_Psychro.Inch_Pound_32 (Float);
   use AUnit.Assertions;
   use type Ricemath_Psychro.Error_Kind;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Tab : constant String := [1 => Ada.Characters.Latin_1.HT];
   begin
      --  Given independently generated endpoints, equality is exact in both types.
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File,
                        "tests/sverif/generated/vap_pres_ends.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line (Line'First) /= '#' then
               declare
                  A : constant Positive := Ada.Strings.Fixed.Index (Line, Tab);
                  B : constant Positive := Ada.Strings.Fixed.Index (Line, Tab, A + 1);
                  C : constant Positive := Ada.Strings.Fixed.Index (Line, Tab, B + 1);
                  Si : constant Boolean := Line (1 .. A - 1) = "si";
                  Single : constant Boolean := Line (A + 1 .. B - 1) = "f32";
                  Temp : constant Long_Float := Long_Float'Value (Line (B + 1 .. C - 1));
                  Want : constant Long_Float := Long_Float'Value (Line (C + 1 .. Line'Last));
                  V : P64.Value;
                  Narrow : P32.Value;
               begin
                  if Si and Single then
                     Assert (S32.Sat_Vap_Pres (Float (Temp)).Data = Float (Want), Line);
                  elsif Si then
                     Assert (S64.Sat_Vap_Pres (Temp).Data = Want, Line);
                  elsif Single then
                     Assert (P32.Sat_Vap_Pres (Float (Temp)).Data = Float (Want), Line);
                     Narrow := P32.T_Dew_Point_From_Vap_Pres (392.0, Float (Want));
                     Assert (Narrow.Ok, Line & " inclusive");
                     Narrow := P32.T_Dew_Point_From_Vap_Pres
                       (392.0, Float'Adjacent (Float (Want),
                        (if Temp < 0.0 then 0.0 else Float'Last)));
                     Assert (not Narrow.Ok and then Narrow.Failure.Kind =
                             Ricemath_Psychro.Out_Of_Range, Line & " outside");
                  else
                     Assert (P64.Sat_Vap_Pres (Temp).Data = Want, Line);
                     V := P64.T_Dew_Point_From_Vap_Pres (392.0, Want);
                     Assert (V.Ok, Line & " inclusive");
                     V := P64.T_Dew_Point_From_Vap_Pres
                       (392.0, Long_Float'Adjacent (Want,
                        (if Temp < 0.0 then 0.0 else Long_Float'Last)));
                     Assert (not V.Ok and then V.Failure.Kind =
                             Ricemath_Psychro.Out_Of_Range, Line & " outside");
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      --  Given a saturated upper endpoint at twice its pressure, both inverse
      --  chains accept the humidity ratio without rounding pressure out of range.
      declare
         Pressure : constant Long_Float := 2.0 * P64.Sat_Vap_Pres (392.0).Data;
         Hum : constant P64.Value := P64.Sat_Hum_Ratio (392.0, Pressure);
      begin
         Assert (Hum.Ok, "IP saturated upper endpoint humidity");
         Assert (P64.T_Dew_Point_From_Hum_Ratio
                   (392.0, Hum.Data, Pressure).Ok, "IP endpoint dew round trip");
         Assert (P64.T_Wet_Bulb_From_Hum_Ratio
                   (392.0, Hum.Data, Pressure).Ok, "IP endpoint wet round trip");
      end;
      --  Given fixed pressure, accept the endpoint ratio but reject its next neighbor.
      declare
         Pressure : constant Long_Float := 2_000.0;
         Hum : constant P64.Value := P64.Sat_Hum_Ratio (392.0, Pressure);
         Outside : constant Long_Float := Long_Float'Adjacent (Hum.Data, Long_Float'Last);
         V : P64.Value;
      begin
         Assert (Hum.Ok, "IP fixed-pressure endpoint humidity");
         Assert (P64.T_Dew_Point_From_Hum_Ratio
                   (392.0, Hum.Data, Pressure).Ok, "IP fixed-pressure dew round trip");
         Assert (P64.T_Wet_Bulb_From_Hum_Ratio
                   (392.0, Hum.Data, Pressure).Ok, "IP fixed-pressure wet round trip");
         V := P64.T_Dew_Point_From_Hum_Ratio (392.0, Outside, Pressure);
         Assert (not V.Ok and then V.Failure.Kind = Ricemath_Psychro.Out_Of_Range,
                 "IP next humidity ratio outside endpoint");
      end;
   end Run;
end Endpoint_Checks;
