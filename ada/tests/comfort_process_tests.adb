with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Psychro; use Ricemath_Psychro;
with Ricemath_Psychro.Comfort;
with Ricemath_Psychro.Comfort_Uncertain;
with Ricemath_Psychro.Process;
with Ricemath_Psychro.Si_Units;

package body Comfort_Process_Tests is

   package C is new Ricemath_Psychro.Comfort (Long_Float);
   package C32 is new Ricemath_Psychro.Comfort (Float);
   package U is new Ricemath_Psychro.Comfort_Uncertain (Long_Float);
   package P is new Ricemath_Psychro.Process (Long_Float);
   package S is new Ricemath_Psychro.Si_Units (Long_Float);

   use type C.Humidex_Band;

   Fixture : constant String := "tests/fixtures/comfort/comfort.tsv";

   function Close (Got, Want, Rel : Long_Float) return Boolean
   is (abs (Got - Want) <= Rel * Long_Float'Max (abs Want, 1.0e-3));

   --  The numbers of one tab separated line after its first column.
   type Numbers is array (1 .. 8) of Long_Float;

   procedure Split (Line : String; Name : out String; Last : out Natural;
                    Values : out Numbers; Count : out Natural)
   is
      Start : Positive := Line'First;
      Col   : Natural := 0;
   begin
      Count := 0;
      Values := [others => 0.0];
      Name := [others => ' '];
      Last := 0;
      for I in Line'Range loop
         if Line (I) = ASCII.HT or else I = Line'Last then
            declare
               Stop : constant Positive :=
                 (if Line (I) = ASCII.HT then I - 1 else I);
               Part : constant String := Line (Start .. Stop);
            begin
               if Col = 0 then
                  Last := Part'Length;
                  Name (Name'First .. Name'First + Last - 1) := Part;
               else
                  Count := Count + 1;
                  Values (Count) := Long_Float'Value (Part);
               end if;
               Col := Col + 1;
               Start := I + 1;
            end;
         end if;
      end loop;
   end Split;

   procedure Run_Comfort (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Seen  : Natural := 0;
      From_Rh : Natural := 0;
      Fns   : constant array (1 .. 5) of String (1 .. 12) :=
        ["heat_index_f", "heat_index_c", "wind_chill_f", "wind_chill_c",
         "humidex     "];
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line   : constant String := Ada.Text_IO.Get_Line (File);
            Name   : String (1 .. 40);
            Len    : Natural;
            V      : Numbers;
            N      : Natural;
            R      : C.Value;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Name, Len, V, N);
               for K in Fns'Range loop
                  if Ada.Strings.Fixed.Trim (Fns (K), Ada.Strings.Both) =
                    Name (1 .. Len)
                  then
                     R :=
                       (case K is
                          when 1 => C.Heat_Index_F (V (1), V (2)),
                          when 2 => C.Heat_Index_C (V (1), V (2)),
                          when 3 => C.Wind_Chill_F (V (1), V (2)),
                          when 4 => C.Wind_Chill_C (V (1), V (2)),
                          when others => C.Humidex (V (1), V (2)));
                     Assert (R.Ok and then Close (R.Data, V (3), 1.0e-9),
                             "comfort row differs: " & Name (1 .. Len));
                     Seen := Seen + 1;
                     if K = 5 then
                        --  humidex_from_rh: rh = pws(dew) / pws(t) must give
                        --  the humidex row (dew point inverted by bisection).
                        declare
                           Pd : constant S.Value := S.Sat_Vap_Pres (V (2));
                           Pt : constant S.Value := S.Sat_Vap_Pres (V (1));
                        begin
                           if Pd.Ok and then Pt.Ok and then V (2) < V (1) then
                              R := C.Humidex_From_Rh (V (1), Pd.Data / Pt.Data);
                              Assert (R.Ok and then Close (R.Data, V (3), 1.0e-9),
                                      "humidex_from_rh differs from the row");
                              From_Rh := From_Rh + 1;
                           end if;
                        end;
                     end if;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 1000, "too few comfort rows");
      Assert (From_Rh >= 100, "too few humidex_from_rh rows");
      --  Invalid inputs.
      declare
         Big : Long_Float := Long_Float'Last;
         A : constant C.Value := C.Heat_Index_F (70.0, 0.5);
         B : constant C.Value := C.Humidex (20.0, 25.0);
         D : C.Value;
      begin
         Big := Big * 2.0;
         D := C.Wind_Chill_F (Big, 10.0);
         Assert (not A.Ok and then A.Failure.Kind = Out_Of_Range
                 and then A.Failure.Input (1 .. 3) = "t_f", "below the fit");
         Assert (not B.Ok and then B.Failure.Kind = Inconsistent_Inputs,
                 "dew point above air");
         Assert (not C.Humidex_From_Rh (30.0, 1.5).Ok
                 and then C.Humidex_From_Rh (30.0, 1.5).Failure.Kind
                          = Out_Of_Range,
                 "humidex_from_rh: rel_hum above 1");
         Assert (C.Humidex_From_Rh (30.0, 1.0).Ok, "humidex_from_rh at rh 1");
         Assert (not D.Ok and then D.Failure.Kind = Non_Finite, "infinity");
      end;
      Assert (C.Heat_Index_F_Or_Air (70.0, 0.5).Data = 70.0, "or air");
      Assert (C.Band (33.0) = C.From_30_To_39, "band");
      Assert (C32.Heat_Index_F (90.0, 0.85).Ok, "32-bit form");
   end Run_Comfort;

   procedure Run_Process (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      M : constant P.Mix_Result :=
        P.Mix_Streams (1.0, 50.0, 0.004, 1.0, 80.0, 0.012, 14.696);
   begin
      Assert (M.Ok, "mix");
      Assert (M.Data.T_Dry_Bulb > 50.0 and then M.Data.T_Dry_Bulb < 80.0,
              "mix temperature between the streams");
      Assert (abs (M.Data.Hum_Ratio - 0.008) < 1.0e-12, "water balance");
      declare
         Bad : constant P.Mix_Result :=
           P.Mix_Streams (0.0, 50.0, 0.004, 1.0, 80.0, 0.012, 14.696);
         Eq  : constant P.Value := P.Mix_Fraction_For_Humidity (0.1, 0.1, 0.1);
         Ad  : constant P.State_Result :=
           P.Humidify_Adiabatic (80.0, 0.008, 1.0, 14.696);
         Bp  : constant P.State_Result :=
           P.Coil_Bypass (80.0, 0.012, 50.0, 0.0, 14.696);
         Fr  : constant P.Value :=
           P.Mix_Fraction_For_Temperature
             (50.0, 0.004, 80.0, 0.012, 65.0, 14.696);
      begin
         Assert (not Bad.Ok and then Bad.Failure.Kind = Out_Of_Range,
                 "zero flow");
         Assert (not Eq.Ok and then Eq.Failure.Kind = Inconsistent_Inputs,
                 "equal humidity ratios");
         Assert (Ad.Ok and then Ad.Data.T_Dry_Bulb < 80.0
                 and then Ad.Data.Hum_Ratio > 0.008, "adiabatic humidifier");
         Assert (Bp.Ok and then abs (Bp.Data.T_Dry_Bulb - 50.0) < 1.0e-9,
                 "coil at the dew point with bypass factor 0");
         Assert (Fr.Ok and then Fr.Data > 0.0 and then Fr.Data < 1.0,
                 "fraction for temperature");
      end;
   end Run_Process;

   procedure Run_Uncertain (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File : Ada.Text_IO.File_Type;
      Seen : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Fixture);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
            Name : String (1 .. 40);
            Len  : Natural;
            V    : Numbers;
            N    : Natural;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Split (Line, Name, Len, V, N);
               if Len > 2 and then Name (Len - 1 .. Len) = "_u" then
                  declare
                     A : constant U.Measured := (V (1), V (3));
                     B : constant U.Measured := (V (2), V (4));
                     R : constant U.Result :=
                       (if Name (1 .. Len) = "heat_index_f_u"
                        then U.Heat_Index_F_U (A, B, V (5))
                        elsif Name (1 .. Len) = "wind_chill_f_u"
                        then U.Wind_Chill_F_U (A, B, V (5))
                        elsif Name (1 .. Len) = "wind_chill_c_u"
                        then U.Wind_Chill_C_U (A, B, V (5))
                        else U.Humidex_U (A, B, V (5)));
                  begin
                     Assert (R.Ok and then Close (R.Data.Std_Dev, V (6), 1.0e-8),
                             "uncertain comfort row differs: " & Name (1 .. Len));
                     Seen := Seen + 1;
                  end;
               end if;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Seen >= 80, "too few uncertain comfort rows");
      declare
         function M (X, S : Long_Float) return U.Measured is ((X, S));
         Hi  : constant U.Result := U.Heat_Index_C_U (M (35.0, 0.5), M (0.6, 0.03), 0.7);
         Hx  : constant U.Result :=
           U.Humidex_From_Rh_U (M (30.0, 0.5), M (0.5, 0.05), 0.0);
         Mx  : constant U.Mix_Result_U :=
           U.Mix_Streams_U
             (M (1.0, 0.01), M (50.0, 0.2), M (0.004, 0.0002),
              M (2.0, 0.01), M (80.0, 0.2), M (0.01, 0.0002), 14.7);
         Ex  : constant U.Mix_Result_U :=
           U.Mix_Streams_U
             (M (1.0, 0.0), M (50.0, 0.0), M (0.004, 0.0),
              M (2.0, 0.0), M (80.0, 0.0), M (0.01, 0.0), 14.7);
         Cl  : constant U.Coil_Result_U :=
           U.Coil_Loads_U
             (M (1.0, 0.01), M (85.0, 0.2), M (0.014, 0.0002),
              M (54.0, 0.2), M (0.0085, 0.0002), M (54.0, 0.5));
         Hv  : constant C.Value := C.Heat_Index_C (35.0, 0.6);
      begin
         Assert (Hi.Ok and then Hv.Ok and then Hi.Data.Value = Hv.Data
                 and then Hi.Data.Std_Dev >= 0.7, "heat_index_c_u");
         Assert (Hx.Ok and then Hx.Data.Std_Dev > 0.0, "humidex_from_rh_u");
         Assert (Mx.Ok and then Mx.Data.Hum_Ratio.Std_Dev > 0.0
                 and then Mx.Data.Enthalpy.Std_Dev > 0.0, "mix_streams_u");
         Assert (Ex.Ok and then Ex.Data.T_Dry_Bulb.Std_Dev = 0.0,
                 "exact inputs give 0");
         Assert (Cl.Ok and then Cl.Data.Total.Std_Dev > 0.0, "coil_loads_u");
         --  Invalid input: values, never exceptions.
         Assert (not U.Heat_Index_F_U (M (90.0, 1.0), M (0.85, 0.03), -1.0).Ok,
                 "negative fit uncertainty");
         Assert (not U.Heat_Index_F_U (M (70.0, 1.0), M (0.5, 0.03), 0.0).Ok,
                 "below the fit");
         Assert (not U.Humidex_U (M (20.0, 1.0), M (25.0, 1.0), 0.0).Ok
                 and then U.Humidex_U (M (20.0, 1.0), M (25.0, 1.0), 0.0)
                            .Failure.Kind = Ricemath_Psychro.Inconsistent_Inputs,
                 "dew point above air");
         Assert (not U.Wind_Chill_F_U (M (20.0, -1.0), M (10.0, 1.0), 0.0).Ok,
                 "negative std_dev");
         Assert (not U.Coil_Loads_U
                       (M (0.0, 0.0), M (85.0, 0.2), M (0.014, 0.0),
                        M (54.0, 0.2), M (0.0085, 0.0), M (54.0, 0.5)).Ok,
                 "coil: no flow");
      end;
   end Run_Uncertain;

end Comfort_Process_Tests;
