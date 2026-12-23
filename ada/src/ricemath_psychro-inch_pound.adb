with Interfaces.C;
with System;
with Ricemath_Psychro.Math;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Inch_Pound
  with SPARK_Mode => Off
is

   package M is new Ricemath_Psychro.Math (Real);
   package Wide_Math is new Ricemath_Psychro.Math (Long_Float);

   --  Keep binary64 intermediates where the deficit cancels near saturation,
   --  as in the Rust f32 API. Round only the final deficit to Real.
   function Wide_Pws (Temperature : Real) return Long_Float is
      T                  : constant Long_Float :=
        Long_Float (Temperature) + 459.67;
      Poly, Log_Pressure : Long_Float;
   begin
      if Temperature >= Real (32.018) then
         Poly :=
           T
           * (-2.702_235_5E-02
              + T * (1.289_036_0E-05 + T * (-2.478_068_1E-09 + T * 0.0)));
         Log_Pressure :=
           -1.044_039_7E+04 / T
           - 1.129_465_0E+01
           + Poly
           + 6.545_967_3 * Wide_Math.Ln (T);
      else
         Poly :=
           T
           * (-5.376_579_4E-03
              + T
                * (1.920_237_7E-07
                   + T * (3.557_583_2E-10 + T * (-9.034_468_8E-14))));
         Log_Pressure :=
           -1.021_416_5E+04 / T
           - 4.893_242_8
           + Poly
           + 4.163_501_9 * Wide_Math.Ln (T);
      end if;
      return Wide_Math.Exp (Log_Pressure);
   end Wide_Pws;

   --  Constants that Rust builds from an f64 are built from a Long_Float.
   Zero_Offset  : constant Real := Real (459.67);
   R_Da         : constant Real := Real (53.350);
   T_Min        : constant Real := Real (-148.0);
   T_Max        : constant Real := Real (392.0);
   T_Triple     : constant Real := Real (32.018);
   Pressure_Fac : constant Real := Real (144.0);
   Cp_Air       : constant Real := Real (0.240);
   Latent_Heat  : constant Real := Real (1061.0);
   Cp_Vapour    : constant Real := Real (0.444);
   Molar_Ratio  : constant Real := Real (0.621_945);
   Volume_Fac   : constant Real := Real (1.607_858);
   Min_Hum      : constant Real := Real (1.0e-7);
   Std_P0       : constant Real := Real (14.696);
   Std_Pk       : constant Real := Real (6.8754e-06);
   Std_T0       : constant Real := Real (59.0);
   Std_Tk       : constant Real := Real (0.003_566_20);
   Lapse_Half   : constant Real := Real (0.0036);
   Scale_R      : constant Real := Real (53.351);

   Ice_Inv   : constant Real := Real (-1.021_416_5E+04);
   Ice_Const : constant Real := Real (-4.893_242_8);
   Ice_Lin   : constant Real := Real (-5.376_579_4E-03);
   Ice_Sq    : constant Real := Real (1.920_237_7E-07);
   Ice_Cube  : constant Real := Real (3.557_583_2E-10);
   Ice_Four  : constant Real := Real (-9.034_468_8E-14);
   Ice_Log   : constant Real := Real (4.163_501_9);
   Wat_Inv   : constant Real := Real (-1.044_039_7E+04);
   Wat_Const : constant Real := Real (-1.129_465_0E+01);
   Wat_Lin   : constant Real := Real (-2.702_235_5E-02);
   Wat_Sq    : constant Real := Real (1.289_036_0E-05);
   Wat_Cube  : constant Real := Real (-2.478_068_1E-09);
   Wat_Log   : constant Real := Real (6.545_967_3);

   function Fail (Kind : Error_Kind; Name : String) return Value is
      Text : String (1 .. Max_Name) := [others => ' '];
   begin
      Text (1 .. Name'Length) := Name;
      return
        (Ok      => False,
         Failure => (Length => Max_Name, Kind => Kind, Input => Text));
   end Fail;

   function Good (X : Real) return Value
   is (Ok => True, Data => X);

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   --  The first input that is NaN or infinite gives non_finite.
   function Check
     (N1 : String;
      V1 : Real;
      N2 : String := "";
      V2 : Real := 0.0;
      N3 : String := "";
      V3 : Real := 0.0) return Value
   is (if not Finite (V1)
       then Fail (Non_Finite, N1)
       elsif not Finite (V2)
       then Fail (Non_Finite, N2)
       elsif not Finite (V3)
       then Fail (Non_Finite, N3)
       else Good (0.0));

   function Not_Negative (Name : String; V : Real) return Value
   is (if V < 0.0 then Fail (Out_Of_Range, Name) else Good (0.0));

   function Pressure_Ok (P : Real) return Value
   is (if P <= 0.0 then Fail (Out_Of_Range, "pressure") else Good (0.0));

   function Hum_Checks
     (Name : String; X, Hum : Real; P : Real := 0.0) return Value
   is
      C : constant Value := Check (Name, X, "hum_ratio", Hum, "pressure", P);
   begin
      return (if C.Ok then Not_Negative ("hum_ratio", Hum) else C);
   end Hum_Checks;

   function Pressure_Checks (Name : String; Moisture, P : Real) return Value is
      C : Value := Check (Name, Moisture, "pressure", P);
   begin
      C := (if C.Ok then Not_Negative (Name, Moisture) else C);
      return (if C.Ok then Pressure_Ok (P) else C);
   end Pressure_Checks;

   function Rel_Hum_Ok (Rel_Hum : Real) return Value
   is (if Rel_Hum < 0.0 or else Rel_Hum > 1.0
       then Fail (Out_Of_Range, "rel_hum")
       else Good (0.0));

   function Finite_Result (X : Real; Name : String) return Value
   is (if Finite (X) then Good (X) else Fail (Out_Of_Range, Name));

   function Floor_Hum (W : Real) return Real
   is (if W > Min_Hum then W else Min_Hum);

   function Hum_Result (X : Real; Name : String) return Value
   is (if Finite (X) then Good (Floor_Hum (X)) else Fail (Out_Of_Range, Name));

   --  ln p_ws at the absolute temperature T, in the order of src/system.rs.
   function Ln_Pws (T : Real; Water : Boolean) return Real is
      Poly : Real;
   begin
      if Water then
         Poly := T * (Wat_Lin + T * (Wat_Sq + T * (Wat_Cube + T * 0.0)));
         return Wat_Inv / T + Wat_Const + Poly + Wat_Log * M.Ln (T);
      end if;
      Poly := T * (Ice_Lin + T * (Ice_Sq + T * (Ice_Cube + T * Ice_Four)));
      return Ice_Inv / T + Ice_Const + Poly + Ice_Log * M.Ln (T);
   end Ln_Pws;

   function Pws (T : Real; Name : String) return Value is
   begin
      if T < T_Min or else T > T_Max then
         return Fail (Out_Of_Range, Name);
      end if;
      return Good (M.Exp (Ln_Pws (T + Zero_Offset, T >= T_Triple)));
   end Pws;

   function Absolute (T_Dry_Bulb : Real) return Value is
      T : constant Real := T_Dry_Bulb + Zero_Offset;
   begin
      return
        (if T <= 0.0 then Fail (Out_Of_Range, "t_dry_bulb") else Good (T));
   end Absolute;

   function Hum_Ratio_From_Pw (Pw, Pressure : Real) return Value is
   begin
      if Pw >= Pressure then
         return Fail (Inconsistent_Inputs, "pressure");
      end if;
      return Hum_Result (Molar_Ratio * Pw / (Pressure - Pw), "pressure");
   end Hum_Ratio_From_Pw;

   function Pw_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Real is
      W      : constant Real := Floor_Hum (Hum_Ratio);
      Direct : constant Real := Pressure * W / (Molar_Ratio + W);
   begin
      return
        (if Finite (Direct)
         then Direct
         else Pressure * (W / (Molar_Ratio + W)));
   end Pw_From_Hum_Ratio;

   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value is
      C : constant Value := Check ("t_dry_bulb", T_Dry_Bulb);
   begin
      return (if C.Ok then Pws (T_Dry_Bulb, "t_dry_bulb") else C);
   end Sat_Vap_Pres;

   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "rel_hum", Rel_Hum);
   begin
      C := (if C.Ok then Rel_Hum_Ok (Rel_Hum) else C);
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return (if C.Ok then Good (Rel_Hum * C.Data) else C);
   end Vap_Pres_From_Rel_Hum;

   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "vap_pres", Vap_Pres);
   begin
      C := (if C.Ok then Not_Negative ("vap_pres", Vap_Pres) else C);
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return
        (if C.Ok then Finite_Result (Vap_Pres / C.Data, "vap_pres") else C);
   end Rel_Hum_From_Vap_Pres;

   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value is
      C : constant Value := Check ("t_dew_point", T_Dew_Point);
   begin
      return (if C.Ok then Pws (T_Dew_Point, "t_dew_point") else C);
   end Vap_Pres_From_T_Dew_Point;

   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value is
      C : constant Value := Pressure_Checks ("vap_pres", Vap_Pres, Pressure);
   begin
      return (if C.Ok then Hum_Ratio_From_Pw (Vap_Pres, Pressure) else C);
   end Hum_Ratio_From_Vap_Pres;

   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value
   is
      C : constant Value := Pressure_Checks ("hum_ratio", Hum_Ratio, Pressure);
   begin
      return
        (if C.Ok then Good (Pw_From_Hum_Ratio (Hum_Ratio, Pressure)) else C);
   end Vap_Pres_From_Hum_Ratio;

   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb", T_Dry_Bulb, "rel_hum", Rel_Hum, "pressure", Pressure);
   begin
      C := (if C.Ok then Rel_Hum_Ok (Rel_Hum) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      C := (if C.Ok then Pws (T_Dry_Bulb, "t_dry_bulb") else C);
      return
        (if C.Ok then Hum_Ratio_From_Pw (Rel_Hum * C.Data, Pressure) else C);
   end Hum_Ratio_From_Rel_Hum;

   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value := Hum_Checks ("t_dry_bulb", T_Dry_Bulb, Hum_Ratio, Pressure);
   begin
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      C := (if C.Ok then Pws (T_Dry_Bulb, "t_dry_bulb") else C);
      return
        (if C.Ok
         then
           Finite_Result
             (Pw_From_Hum_Ratio (Hum_Ratio, Pressure) / C.Data, "pressure")
         else C);
   end Rel_Hum_From_Hum_Ratio;

   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value is
      C : Value := Check ("hum_ratio", Hum_Ratio);
      W : constant Real := Floor_Hum (Hum_Ratio);
   begin
      C := (if C.Ok then Not_Negative ("hum_ratio", Hum_Ratio) else C);
      return (if C.Ok then Good (W / (1.0 + W)) else C);
   end Specific_Hum_From_Hum_Ratio;

   function Hum_Ratio_From_Specific_Hum (Specific_Hum : Real) return Value is
      C : constant Value := Check ("specific_hum", Specific_Hum);
   begin
      if not C.Ok then
         return C;
      elsif Specific_Hum < 0.0 or else Specific_Hum >= 1.0 then
         return Fail (Out_Of_Range, "specific_hum");
      end if;
      return Good (Floor_Hum (Specific_Hum / (1.0 - Specific_Hum)));
   end Hum_Ratio_From_Specific_Hum;

   function Sat_Hum_Ratio (T_Dry_Bulb, Pressure : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "pressure", Pressure);
   begin
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      C := (if C.Ok then Pws (T_Dry_Bulb, "t_dry_bulb") else C);
      return (if C.Ok then Hum_Ratio_From_Pw (C.Data, Pressure) else C);
   end Sat_Hum_Ratio;

   function Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio : Real) return Value is
      C : constant Value := Hum_Checks ("t_dry_bulb", T_Dry_Bulb, Hum_Ratio);
      W : constant Real := Floor_Hum (Hum_Ratio);
   begin
      if not C.Ok then
         return C;
      end if;
      return
        Finite_Result
          (1.0
           * (Cp_Air
              * T_Dry_Bulb
              + W * (Latent_Heat + Cp_Vapour * T_Dry_Bulb)),
           "t_dry_bulb");
   end Moist_Air_Enthalpy;

   function Sat_Air_Enthalpy (T_Dry_Bulb, Pressure : Real) return Value is
      C : constant Value := Sat_Hum_Ratio (T_Dry_Bulb, Pressure);
   begin
      return (if C.Ok then Moist_Air_Enthalpy (T_Dry_Bulb, C.Data) else C);
   end Sat_Air_Enthalpy;

   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value := Hum_Checks ("t_dry_bulb", T_Dry_Bulb, Hum_Ratio, Pressure);
   begin
      C := (if C.Ok then Sat_Hum_Ratio (T_Dry_Bulb, Pressure) else C);
      return
        (if C.Ok
         then Finite_Result (Floor_Hum (Hum_Ratio) / C.Data, "hum_ratio")
         else C);
   end Degree_Of_Saturation;

   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C                               : constant Value :=
        Rel_Hum_From_Hum_Ratio (T_Dry_Bulb, Hum_Ratio, Pressure);
      Pws_Wide, Pw, Relative_Humidity : Long_Float;
      W                               : constant Long_Float :=
        Long_Float'Max (Long_Float (Hum_Ratio), 1.0E-7);
   begin
      if not C.Ok then
         return C;
      end if;
      Pws_Wide := Wide_Pws (T_Dry_Bulb);
      Pw := Long_Float (Pressure) * W / (0.621_945 + W);
      if Pw /= Pw or else abs Pw > Long_Float'Last then
         Pw := Long_Float (Pressure) * (W / (0.621_945 + W));
      end if;
      Relative_Humidity := Pw / Pws_Wide;
      return
        Finite_Result
          (Real (Pws_Wide * (1.0 - Relative_Humidity)), "pressure");
   end Vapor_Pressure_Deficit;

   function Dry_Air_Enthalpy (T_Dry_Bulb : Real) return Value is
      C : constant Value := Check ("t_dry_bulb", T_Dry_Bulb);
   begin
      return
        (if C.Ok
         then Finite_Result (1.0 * Cp_Air * T_Dry_Bulb, "t_dry_bulb")
         else C);
   end Dry_Air_Enthalpy;

   --  The shared checks of the dry-air volume and density.
   function Dry_Air_Checks (T_Dry_Bulb, Pressure : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "pressure", Pressure);
   begin
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      return (if C.Ok then Absolute (T_Dry_Bulb) else C);
   end Dry_Air_Checks;

   function Dry_Air_Volume (T_Dry_Bulb, Pressure : Real) return Value is
      C : constant Value := Dry_Air_Checks (T_Dry_Bulb, Pressure);
   begin
      return
        (if C.Ok
         then
           Finite_Result
             (R_Da * C.Data / (Pressure_Fac * Pressure), "pressure")
         else C);
   end Dry_Air_Volume;

   function Dry_Air_Density (T_Dry_Bulb, Pressure : Real) return Value is
      C : constant Value := Dry_Air_Checks (T_Dry_Bulb, Pressure);
   begin
      return
        (if C.Ok
         then
           Finite_Result
             (Pressure_Fac * Pressure / (R_Da * C.Data), "pressure")
         else C);
   end Dry_Air_Density;

   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value := Hum_Checks ("t_dry_bulb", T_Dry_Bulb, Hum_Ratio, Pressure);
   begin
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      C := (if C.Ok then Absolute (T_Dry_Bulb) else C);
      return
        (if C.Ok
         then
           Finite_Result
             (R_Da
              * C.Data
              * (1.0 + Volume_Fac * Floor_Hum (Hum_Ratio))
              / (Pressure_Fac * Pressure),
              "pressure")
         else C);
   end Moist_Air_Volume;

   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : constant Value := Moist_Air_Volume (T_Dry_Bulb, Hum_Ratio, Pressure);
      W : constant Real := Floor_Hum (Hum_Ratio);
   begin
      return
        (if C.Ok then Finite_Result ((1.0 + W) / C.Data, "pressure") else C);
   end Moist_Air_Density;

   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Real) return Value
   is
      C : constant Value := Hum_Checks ("enthalpy", Enthalpy, Hum_Ratio);
      W : constant Real := Floor_Hum (Hum_Ratio);
   begin
      if not C.Ok then
         return C;
      end if;
      return
        Finite_Result
          ((Enthalpy / 1.0 - Latent_Heat * W) / (Cp_Air + Cp_Vapour * W),
           "enthalpy");
   end T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio;

   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Real) return Value
   is
      C           : constant Value :=
        Check ("enthalpy", Enthalpy, "t_dry_bulb", T_Dry_Bulb);
      Denominator : constant Real := Latent_Heat + Cp_Vapour * T_Dry_Bulb;
   begin
      if not C.Ok then
         return C;
      elsif Denominator <= 0.0 then
         return Fail (Out_Of_Range, "t_dry_bulb");
      end if;
      return
        Hum_Result
          ((Enthalpy / 1.0 - Cp_Air * T_Dry_Bulb) / Denominator, "enthalpy");
   end Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb;

   function Standard_Atm_Pressure (Altitude : Real) return Value is
      C    : constant Value := Check ("altitude", Altitude);
      Base : constant Real := 1.0 - Std_Pk * Altitude;
   begin
      if not C.Ok then
         return C;
      elsif Base < 0.0 then
         return Fail (Out_Of_Range, "altitude");
      end if;
      return Finite_Result (Std_P0 * M.Pow (Base, Real (5.2559)), "altitude");
   end Standard_Atm_Pressure;

   function Standard_Atm_Temperature (Altitude : Real) return Value is
      C : constant Value := Check ("altitude", Altitude);
   begin
      return
        (if C.Ok
         then Finite_Result (Std_T0 - Std_Tk * Altitude, "altitude")
         else C);
   end Standard_Atm_Temperature;

   --  Scale height of the mean temperature of the air column.
   function Scale_Height (Altitude, T_Dry_Bulb : Real) return Value is
      T_Column : constant Real := T_Dry_Bulb + Lapse_Half * Altitude / 2.0;
      T        : constant Value := Absolute (T_Column);
   begin
      return (if T.Ok then Good (Scale_R * T.Data / 1.0) else T);
   end Scale_Height;

   function Barometric (P, Z, Dry : Real; Inverse : Boolean) return Value is
      Name   : constant String :=
        (if Inverse then "sea_level_pressure" else "station_pressure");
      C      : Value := Check (Name, P, "altitude", Z, "t_dry_bulb", Dry);
      Factor : Real;
   begin
      C := (if C.Ok then Scale_Height (Z, Dry) else C);
      if not C.Ok then
         return C;
      end if;
      Factor := M.Exp (Z / C.Data);
      return
        Finite_Result
          ((if Inverse then P / Factor else P * Factor), "altitude");
   end Barometric;
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is (Barometric (Station_Pressure, Altitude, T_Dry_Bulb, False));
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is (Barometric (Sea_Level_Pressure, Altitude, T_Dry_Bulb, True));

   function T_Fahrenheit_From_T_Rankine (T_Rankine : Real) return Value is
      C : constant Value := Check ("t_rankine", T_Rankine);
   begin
      return
        (if C.Ok
         then Finite_Result (T_Rankine + (-Zero_Offset), "t_rankine")
         else C);
   end T_Fahrenheit_From_T_Rankine;

   function T_Rankine_From_T_Fahrenheit (T_Fahrenheit : Real) return Value is
      C : constant Value := Check ("t_fahrenheit", T_Fahrenheit);
   begin
      return
        (if C.Ok
         then Finite_Result (T_Fahrenheit + Zero_Offset, "t_fahrenheit")
         else C);
   end T_Rankine_From_T_Fahrenheit;

   function Coeff (X : Long_Float) return Real
   is (Real (X));
   function Renamed (V : Value; Old, Name : String) return Value
   is (if not V.Ok
         and then V.Failure.Input (1 .. Old'Length) = Old
         and then V.Failure.Input (Old'Length + 1) = ' '
       then Fail (V.Failure.Kind, Name)
       else V);
   function Dew (Dry, Pw : Real; Name : String) return Value is
      Lo  : Real := T_Min;
      Hi  : Real := T_Max;
      Mid : Real;
   begin
      if Pw < Pws (T_Min, Name).Data or else Pw > Pws (T_Max, Name).Data then
         return Fail (Out_Of_Range, Name);
      elsif Dry < T_Min or else Dry > T_Max then
         return Fail (Out_Of_Range, "t_dry_bulb");
      end if;
      for I in 1 .. 200 loop
         Mid := 0.5 * (Lo + Hi);
         if Hi - Lo <= Coeff (1.0e-14) or else Mid <= Lo or else Mid >= Hi then
            return Good (Real'Min (Mid, Dry));
         end if;
         if Pws (Mid, Name).Data >= Pw then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return Fail (No_Convergence, Name);
   end Dew;
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value is
      C : constant Value := Check ("t_dry_bulb", Dry, "vap_pres", Pw);
   begin
      return (if C.Ok then Dew (Dry, Pw, "vap_pres") else C);
   end T_Dew_Point_From_Vap_Pres;
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value is
      C : Value := Check ("t_dry_bulb", Dry, "t_dew_point", Dew);
   begin
      if not C.Ok then
         return C;
      end if;
      if Dew > Dry then
         return Fail (Inconsistent_Inputs, "t_dew_point");
      end if;
      C := Pws (Dew, "t_dew_point");
      return (if C.Ok then Rel_Hum_From_Vap_Pres (Dry, C.Data) else C);
   end Rel_Hum_From_T_Dew_Point;
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value is
      C : constant Value := Vap_Pres_From_Rel_Hum (Dry, Rh);
   begin
      return (if C.Ok then Dew (Dry, C.Data, "rel_hum") else C);
   end T_Dew_Point_From_Rel_Hum;
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Renamed (Sat_Hum_Ratio (Dew, P), "t_dry_bulb", "t_dew_point"));
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value is
      C : Value := Check ("t_dry_bulb", Dry, "hum_ratio", Hum, "pressure", P);
   begin
      C := (if C.Ok then Vap_Pres_From_Hum_Ratio (Hum, P) else C);
      return (if C.Ok then Dew (Dry, C.Data, "hum_ratio") else C);
   end T_Dew_Point_From_Hum_Ratio;
   --  W = ((a - b wet) Ws - c (dry - wet)) / (a + d dry - e wet), lb/lb.
   function Wet_Equation (Dry, Wet, Ws : Real) return Value is
      A   : constant Real :=
        (if Wet >= 32.0 then Coeff (1093.0) else Coeff (1220.0));
      B   : constant Real :=
        (if Wet >= 32.0 then Coeff (0.556) else Coeff (0.04));
      E   : constant Real :=
        (if Wet >= 32.0 then Coeff (1.0) else Coeff (0.48));
      Den : constant Real := A + Cp_Vapour * Dry - E * Wet;
   begin
      if Den <= 0.0 then
         return Fail (Out_Of_Range, "t_dry_bulb");
      end if;
      return
        Hum_Result
          (((A - B * Wet) * Ws - Cp_Air * (Dry - Wet)) / Den, "t_dry_bulb");
   end Wet_Equation;
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value is
      C : Value := Check ("t_dry_bulb", Dry, "t_wet_bulb", Wet, "pressure", P);
   begin
      C := (if C.Ok then Pressure_Ok (P) else C);
      if not C.Ok then
         return C;
      end if;
      if Wet > Dry then
         return Fail (Inconsistent_Inputs, "t_wet_bulb");
      end if;
      C := Pws (Wet, "t_wet_bulb");
      C := (if C.Ok then Hum_Ratio_From_Pw (C.Data, P) else C);
      return (if C.Ok then Wet_Equation (Dry, Wet, C.Data) else C);
   end Hum_Ratio_From_T_Wet_Bulb;
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value is
      C           : Value := T_Dew_Point_From_Hum_Ratio (Dry, Hum, P);
      Lo, Mid, Ws : Real;
      Hi          : Real := Dry;
      Above       : Boolean;
   begin
      if not C.Ok then
         return C;
      end if;
      Lo := C.Data;
      for I in 1 .. 200 loop
         Mid := 0.5 * (Lo + Hi);
         if Hi - Lo <= Coeff (1.0e-14) or else Mid <= Lo or else Mid >= Hi then
            return Good (Mid);
         end if;
         C := Pws (Mid, "t_dry_bulb");
         if not C.Ok then
            return C;
         end if;
         Above := C.Data = P;
         if not Above then
            if C.Data > P then
               Ws := Min_Hum;
            else
               C := Hum_Ratio_From_Pw (C.Data, P);
               if not C.Ok then
                  return C;
               end if;
               Ws := C.Data;
            end if;
            C := Wet_Equation (Dry, Mid, Ws);
            if not C.Ok then
               return C;
            end if;
            Above := C.Data > Floor_Hum (Hum);
         end if;
         if Above then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return Fail (No_Convergence, "hum_ratio");
   end T_Wet_Bulb_From_Hum_Ratio;
   --  Shared input checks and humidity conversion for composites and bundles.
   function Moisture_Ratio
     (Dry, Moisture, P : Real; Name : String; Wet_First : Boolean := False)
      return Value
   is
      C : constant Value :=
        Check ("t_dry_bulb", Dry, Name, Moisture, "pressure", P);
   begin
      return
        (if not C.Ok
         then C
         elsif (Name = "t_dew_point" or else Wet_First) and then Moisture > Dry
         then Fail (Inconsistent_Inputs, Name)
         elsif Name = "t_dew_point"
         then Hum_Ratio_From_T_Dew_Point (Moisture, P)
         elsif Name = "rel_hum"
         then Hum_Ratio_From_Rel_Hum (Dry, Moisture, P)
         else Hum_Ratio_From_T_Wet_Bulb (Dry, Moisture, P));
   end Moisture_Ratio;
   function Composite (Dry, Moisture, P : Real; Mode : Positive) return Value
   is
      Name : constant String :=
        (if Mode = 1
         then "t_dew_point"
         elsif Mode = 2
         then "rel_hum"
         else "t_wet_bulb");
      C    : constant Value :=
        Moisture_Ratio (Dry, Moisture, P, Name, Mode >= 3);
   begin
      return
        Renamed
          ((if not C.Ok
            then C
            elsif Mode <= 2
            then T_Wet_Bulb_From_Hum_Ratio (Dry, C.Data, P)
            elsif Mode = 3
            then Rel_Hum_From_Hum_Ratio (Dry, C.Data, P)
            else T_Dew_Point_From_Hum_Ratio (Dry, C.Data, P)),
           "hum_ratio",
           Name);
   end Composite;
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value
   is (Composite (Dry, Dew, P, 1));
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Composite (Dry, Rh, P, 2));
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Composite (Dry, Wet, P, 3));
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Composite (Dry, Wet, P, 4));
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value
   is
      C : Value := Hum_Checks ("volume", V, Hum, P);
   begin
      C := (if C.Ok then Pressure_Ok (P) else C);
      return
        (if C.Ok
         then
           Finite_Result
             (V
              * Pressure_Fac
              * P
              / (R_Da * (1.0 + Volume_Fac * Floor_Hum (Hum)))
              - Zero_Offset,
              "volume")
         else C);
   end T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio;
   function Bundle (Dry, Moisture, P : Real; Name : String) return State_Result
   is
      Fields : array (1 .. 7) of Real;
      W      : Real;
      C      : Value := Moisture_Ratio (Dry, Moisture, P, Name);
   begin
      if not C.Ok then
         return (False, C.Failure);
      end if;
      W := C.Data;
      --  Evaluate fields in the Rust order. Stop at the first error.
      for Field in 1 .. 7 loop
         C :=
           (case Field is
              when 1      =>
                (if Name = "t_wet_bulb"
                 then Good (Moisture)
                 else T_Wet_Bulb_From_Hum_Ratio (Dry, W, P)),
              when 2      =>
                (if Name = "t_dew_point"
                 then Good (Moisture)
                 else T_Dew_Point_From_Hum_Ratio (Dry, W, P)),
              when 3      =>
                (if Name = "rel_hum"
                 then Good (Moisture)
                 else Rel_Hum_From_Hum_Ratio (Dry, W, P)),
              when 4      => Vap_Pres_From_Hum_Ratio (W, P),
              when 5      => Moist_Air_Enthalpy (Dry, W),
              when 6      => Moist_Air_Volume (Dry, W, P),
              when others => Degree_Of_Saturation (Dry, W, P));
         if not C.Ok then
            return (False, Renamed (C, "hum_ratio", Name).Failure);
         end if;
         Fields (Field) := C.Data;
      end loop;
      return
        (True,
         (W,
          Fields (1),
          Fields (2),
          Fields (3),
          Fields (4),
          Fields (5),
          Fields (6),
          Fields (7)));
   end Bundle;
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result
   is (Bundle (Dry, Rh, P, "rel_hum"));
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result
   is (Bundle (Dry, Dew, P, "t_dew_point"));
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result
   is (Bundle (Dry, Wet, P, "t_wet_bulb"));
   --  BEGIN GENERATED UNCERTAINTY
   function Calc_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_State
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_calc_from_rel_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant State_Result :=
        Calc_From_Rel_Hum (T_Dry_Bulb.Value, Rel_Hum.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 7) := [others => 0.0];
      Answer   : U.Results (1 .. 7);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Value.Hum_Ratio;
         Nominal (2) := Plain.Value.T_Wet_Bulb;
         Nominal (3) := Plain.Value.T_Dew_Point;
         Nominal (4) := Plain.Value.Vap_Pres;
         Nominal (5) := Plain.Value.Moist_Air_Enthalpy;
         Nominal (6) := Plain.Value.Moist_Air_Volume;
         Nominal (7) := Plain.Value.Degree_Of_Saturation;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "calc_from_rel_hum:" & "t_dry_bulb,rel_hum,pressure",
           [T_Dry_Bulb, Rel_Hum, Pressure],
           Nominal,
           [1, 2, 3, 5, 6, 7, 8],
           Links);
      return
        (Hum_Ratio            => Answer (1),
         T_Wet_Bulb           => Answer (2),
         T_Dew_Point          => Answer (3),
         Rel_Hum              =>
           (Available => True, Value => Plain.Value.Rel_Hum, others => <>),
         Vap_Pres             => Answer (4),
         Moist_Air_Enthalpy   => Answer (5),
         Moist_Air_Volume     => Answer (6),
         Degree_Of_Saturation => Answer (7));
   end Calc_From_Rel_Hum;
   function Calc_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Measured;
      Links                             : Correlation := U.Independent)
      return Measured_State
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_calc_from_t_dew_point_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant State_Result :=
        Calc_From_T_Dew_Point
          (T_Dry_Bulb.Value, T_Dew_Point.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 7) := [others => 0.0];
      Answer   : U.Results (1 .. 7);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Value.Hum_Ratio;
         Nominal (2) := Plain.Value.T_Wet_Bulb;
         Nominal (3) := Plain.Value.Rel_Hum;
         Nominal (4) := Plain.Value.Vap_Pres;
         Nominal (5) := Plain.Value.Moist_Air_Enthalpy;
         Nominal (6) := Plain.Value.Moist_Air_Volume;
         Nominal (7) := Plain.Value.Degree_Of_Saturation;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "calc_from_t_dew_point:" & "t_dry_bulb,t_dew_point,pressure",
           [T_Dry_Bulb, T_Dew_Point, Pressure],
           Nominal,
           [1, 2, 4, 5, 6, 7, 8],
           Links);
      return
        (Hum_Ratio            => Answer (1),
         T_Wet_Bulb           => Answer (2),
         T_Dew_Point          =>
           (Available => True, Value => Plain.Value.T_Dew_Point, others => <>),
         Rel_Hum              => Answer (3),
         Vap_Pres             => Answer (4),
         Moist_Air_Enthalpy   => Answer (5),
         Moist_Air_Volume     => Answer (6),
         Degree_Of_Saturation => Answer (7));
   end Calc_From_T_Dew_Point;
   function Calc_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_State
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_calc_from_t_wet_bulb_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant State_Result :=
        Calc_From_T_Wet_Bulb
          (T_Dry_Bulb.Value, T_Wet_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 7) := [others => 0.0];
      Answer   : U.Results (1 .. 7);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Value.Hum_Ratio;
         Nominal (2) := Plain.Value.T_Dew_Point;
         Nominal (3) := Plain.Value.Rel_Hum;
         Nominal (4) := Plain.Value.Vap_Pres;
         Nominal (5) := Plain.Value.Moist_Air_Enthalpy;
         Nominal (6) := Plain.Value.Moist_Air_Volume;
         Nominal (7) := Plain.Value.Degree_Of_Saturation;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "calc_from_t_wet_bulb:" & "t_dry_bulb,t_wet_bulb,pressure",
           [T_Dry_Bulb, T_Wet_Bulb, Pressure],
           Nominal,
           [1, 3, 4, 5, 6, 7, 8],
           Links);
      return
        (Hum_Ratio            => Answer (1),
         T_Wet_Bulb           =>
           (Available => True, Value => Plain.Value.T_Wet_Bulb, others => <>),
         T_Dew_Point          => Answer (2),
         Rel_Hum              => Answer (3),
         Vap_Pres             => Answer (4),
         Moist_Air_Enthalpy   => Answer (5),
         Moist_Air_Volume     => Answer (6),
         Degree_Of_Saturation => Answer (7));
   end Calc_From_T_Wet_Bulb;
   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_degree_of_saturation_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Degree_Of_Saturation
          (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "degree_of_saturation:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Degree_Of_Saturation;
   function Dry_Air_Density
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_dry_air_density_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Dry_Air_Density (T_Dry_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "dry_air_density:" & "t_dry_bulb,pressure",
           [T_Dry_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Dry_Air_Density;
   function Dry_Air_Enthalpy
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_dry_air_enthalpy_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value := Dry_Air_Enthalpy (T_Dry_Bulb.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "dry_air_enthalpy:" & "t_dry_bulb",
           [T_Dry_Bulb],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Dry_Air_Enthalpy;
   function Dry_Air_Volume
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_dry_air_volume_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Dry_Air_Volume (T_Dry_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "dry_air_volume:" & "t_dry_bulb,pressure",
           [T_Dry_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Dry_Air_Volume;
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name =>
          "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
          (Enthalpy.Value, T_Dry_Bulb.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_enthalpy_and_t_dry_bulb:" & "enthalpy,t_dry_bulb",
           [Enthalpy, T_Dry_Bulb],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb;
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_rel_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_Rel_Hum
          (T_Dry_Bulb.Value, Rel_Hum.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_rel_hum:" & "t_dry_bulb,rel_hum,pressure",
           [T_Dry_Bulb, Rel_Hum, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_Rel_Hum;
   function Hum_Ratio_From_Specific_Hum
     (Specific_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_specific_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_Specific_Hum (Specific_Hum.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_specific_hum:" & "specific_hum",
           [Specific_Hum],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_Specific_Hum;
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_t_dew_point_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_T_Dew_Point (T_Dew_Point.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_t_dew_point:" & "t_dew_point,pressure",
           [T_Dew_Point, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_T_Dew_Point;
   function Hum_Ratio_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_t_wet_bulb_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_T_Wet_Bulb
          (T_Dry_Bulb.Value, T_Wet_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_t_wet_bulb:" & "t_dry_bulb,t_wet_bulb,pressure",
           [T_Dry_Bulb, T_Wet_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_T_Wet_Bulb;
   function Hum_Ratio_From_Vap_Pres
     (Vap_Pres, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_vap_pres_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Hum_Ratio_From_Vap_Pres (Vap_Pres.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "hum_ratio_from_vap_pres:" & "vap_pres,pressure",
           [Vap_Pres, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Hum_Ratio_From_Vap_Pres;
   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_moist_air_density_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Moist_Air_Density (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "moist_air_density:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Moist_Air_Density;
   function Moist_Air_Enthalpy
     (T_Dry_Bulb, Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_moist_air_enthalpy_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Moist_Air_Enthalpy (T_Dry_Bulb.Value, Hum_Ratio.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "moist_air_enthalpy:" & "t_dry_bulb,hum_ratio",
           [T_Dry_Bulb, Hum_Ratio],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Moist_Air_Enthalpy;
   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_moist_air_volume_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Moist_Air_Volume (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "moist_air_volume:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Moist_Air_Volume;
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_rel_hum_from_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Rel_Hum_From_Hum_Ratio
          (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "rel_hum_from_hum_ratio:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Rel_Hum_From_Hum_Ratio;
   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_rel_hum_from_t_dew_point_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Rel_Hum_From_T_Dew_Point (T_Dry_Bulb.Value, T_Dew_Point.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "rel_hum_from_t_dew_point:" & "t_dry_bulb,t_dew_point",
           [T_Dry_Bulb, T_Dew_Point],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Rel_Hum_From_T_Dew_Point;
   function Rel_Hum_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_rel_hum_from_t_wet_bulb_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Rel_Hum_From_T_Wet_Bulb
          (T_Dry_Bulb.Value, T_Wet_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "rel_hum_from_t_wet_bulb:" & "t_dry_bulb,t_wet_bulb,pressure",
           [T_Dry_Bulb, T_Wet_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Rel_Hum_From_T_Wet_Bulb;
   function Rel_Hum_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_rel_hum_from_vap_pres_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Rel_Hum_From_Vap_Pres (T_Dry_Bulb.Value, Vap_Pres.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "rel_hum_from_vap_pres:" & "t_dry_bulb,vap_pres",
           [T_Dry_Bulb, Vap_Pres],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Rel_Hum_From_Vap_Pres;
   function Sat_Air_Enthalpy
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_sat_air_enthalpy_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Sat_Air_Enthalpy (T_Dry_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "sat_air_enthalpy:" & "t_dry_bulb,pressure",
           [T_Dry_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Sat_Air_Enthalpy;
   function Sat_Hum_Ratio
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_sat_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Sat_Hum_Ratio (T_Dry_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "sat_hum_ratio:" & "t_dry_bulb,pressure",
           [T_Dry_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Sat_Hum_Ratio;
   function Sat_Vap_Pres
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_sat_vap_pres_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value := Sat_Vap_Pres (T_Dry_Bulb.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "sat_vap_pres:" & "t_dry_bulb",
           [T_Dry_Bulb],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Sat_Vap_Pres;
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Measured;
      Links                                  : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_sea_level_pressure_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Sea_Level_Pressure
          (Station_Pressure.Value, Altitude.Value, T_Dry_Bulb.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "sea_level_pressure:" & "station_pressure,altitude,t_dry_bulb",
           [Station_Pressure, Altitude, T_Dry_Bulb],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Sea_Level_Pressure;
   function Specific_Hum_From_Hum_Ratio
     (Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_specific_hum_from_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Specific_Hum_From_Hum_Ratio (Hum_Ratio.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "specific_hum_from_hum_ratio:" & "hum_ratio",
           [Hum_Ratio],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Specific_Hum_From_Hum_Ratio;
   function Standard_Atm_Pressure
     (Altitude : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_standard_atm_pressure_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value := Standard_Atm_Pressure (Altitude.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "standard_atm_pressure:" & "altitude",
           [Altitude],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Standard_Atm_Pressure;
   function Standard_Atm_Temperature
     (Altitude : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_standard_atm_temperature_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value := Standard_Atm_Temperature (Altitude.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "standard_atm_temperature:" & "altitude",
           [Altitude],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Standard_Atm_Temperature;
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Measured;
      Links                                    : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_station_pressure_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Station_Pressure
          (Sea_Level_Pressure.Value, Altitude.Value, T_Dry_Bulb.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "station_pressure:" & "sea_level_pressure,altitude,t_dry_bulb",
           [Sea_Level_Pressure, Altitude, T_Dry_Bulb],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Station_Pressure;
   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_dew_point_from_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dew_Point_From_Hum_Ratio
          (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dew_point_from_hum_ratio:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dew_Point_From_Hum_Ratio;
   function T_Dew_Point_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_dew_point_from_rel_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dew_Point_From_Rel_Hum (T_Dry_Bulb.Value, Rel_Hum.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dew_point_from_rel_hum:" & "t_dry_bulb,rel_hum",
           [T_Dry_Bulb, Rel_Hum],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dew_Point_From_Rel_Hum;
   function T_Dew_Point_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_dew_point_from_t_wet_bulb_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dew_Point_From_T_Wet_Bulb
          (T_Dry_Bulb.Value, T_Wet_Bulb.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dew_point_from_t_wet_bulb:" & "t_dry_bulb,t_wet_bulb,pressure",
           [T_Dry_Bulb, T_Wet_Bulb, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dew_Point_From_T_Wet_Bulb;
   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_dew_point_from_vap_pres_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dew_Point_From_Vap_Pres (T_Dry_Bulb.Value, Vap_Pres.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dew_point_from_vap_pres:" & "t_dry_bulb,vap_pres",
           [T_Dry_Bulb, Vap_Pres],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dew_Point_From_Vap_Pres;
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name =>
          "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
          (Enthalpy.Value, Hum_Ratio.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dry_bulb_from_enthalpy_and_hum_ratio:" & "enthalpy,hum_ratio",
           [Enthalpy, Hum_Ratio],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio;
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (Volume, Hum_Ratio, Pressure : Measured;
      Links                       : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name =>
          "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
          (Volume.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_dry_bulb_from_moist_air_volume_and_hum_ratio:"
           & "volume,hum_ratio,pressure",
           [Volume, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio;
   function T_Fahrenheit_From_T_Rankine
     (T_Rankine : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_fahrenheit_from_t_rankine_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Fahrenheit_From_T_Rankine (T_Rankine.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_fahrenheit_from_t_rankine:" & "t_rankine",
           [T_Rankine],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Fahrenheit_From_T_Rankine;
   function T_Rankine_From_T_Fahrenheit
     (T_Fahrenheit : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_rankine_from_t_fahrenheit_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Rankine_From_T_Fahrenheit (T_Fahrenheit.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_rankine_from_t_fahrenheit:" & "t_fahrenheit",
           [T_Fahrenheit],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Rankine_From_T_Fahrenheit;
   function T_Wet_Bulb_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_wet_bulb_from_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Wet_Bulb_From_Hum_Ratio
          (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_wet_bulb_from_hum_ratio:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Wet_Bulb_From_Hum_Ratio;
   function T_Wet_Bulb_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_wet_bulb_from_rel_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Wet_Bulb_From_Rel_Hum
          (T_Dry_Bulb.Value, Rel_Hum.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_wet_bulb_from_rel_hum:" & "t_dry_bulb,rel_hum,pressure",
           [T_Dry_Bulb, Rel_Hum, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Wet_Bulb_From_Rel_Hum;
   function T_Wet_Bulb_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Measured;
      Links                             : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_t_wet_bulb_from_t_dew_point_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        T_Wet_Bulb_From_T_Dew_Point
          (T_Dry_Bulb.Value, T_Dew_Point.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "t_wet_bulb_from_t_dew_point:" & "t_dry_bulb,t_dew_point,pressure",
           [T_Dry_Bulb, T_Dew_Point, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end T_Wet_Bulb_From_T_Dew_Point;
   function Vap_Pres_From_Hum_Ratio
     (Hum_Ratio, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_vap_pres_from_hum_ratio_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Vap_Pres_From_Hum_Ratio (Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "vap_pres_from_hum_ratio:" & "hum_ratio,pressure",
           [Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Vap_Pres_From_Hum_Ratio;
   function Vap_Pres_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_vap_pres_from_rel_hum_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Vap_Pres_From_Rel_Hum (T_Dry_Bulb.Value, Rel_Hum.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "vap_pres_from_rel_hum:" & "t_dry_bulb,rel_hum",
           [T_Dry_Bulb, Rel_Hum],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Vap_Pres_From_Rel_Hum;
   function Vap_Pres_From_T_Dew_Point
     (T_Dew_Point : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_vap_pres_from_t_dew_point_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Vap_Pres_From_T_Dew_Point (T_Dew_Point.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "vap_pres_from_t_dew_point:" & "t_dew_point",
           [T_Dew_Point],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Vap_Pres_From_T_Dew_Point;
   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_vapor_pressure_deficit_ip_propagate";
      Callback : constant U.Handler := C_Call'Unrestricted_Access;
      Plain    : constant Value :=
        Vapor_Pressure_Deficit
          (T_Dry_Bulb.Value, Hum_Ratio.Value, Pressure.Value);
      Nominal  : U.Vector (1 .. 1) := [others => 0.0];
      Answer   : U.Results (1 .. 1);
   begin
      if Plain.Ok then
         Nominal (1) := Plain.Data;
      end if;
      Answer :=
        U.Apply
          (Callback,
           "vapor_pressure_deficit:" & "t_dry_bulb,hum_ratio,pressure",
           [T_Dry_Bulb, Hum_Ratio, Pressure],
           Nominal,
           [1],
           Links);
      return Answer (1);
   end Vapor_Pressure_Deficit;
   --  END GENERATED UNCERTAINTY
end Ricemath_Psychro.Inch_Pound;
