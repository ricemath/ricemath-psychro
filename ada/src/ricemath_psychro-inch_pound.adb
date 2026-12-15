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
   function Check (N1 : String; V1 : Real) return Value
   is (if Finite (V1) then Good (0.0) else Fail (Non_Finite, N1));

   function Check (N1 : String; V1 : Real; N2 : String; V2 : Real) return Value
   is (if not Finite (V1)
       then Fail (Non_Finite, N1)
       elsif not Finite (V2)
       then Fail (Non_Finite, N2)
       else Good (0.0));

   function Check
     (N1 : String; V1 : Real; N2 : String; V2 : Real; N3 : String; V3 : Real)
      return Value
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

   function Rel_Hum_Ok (Rel_Hum : Real) return Value
   is (if Rel_Hum < 0.0 or else Rel_Hum > 1.0
       then Fail (Out_Of_Range, "rel_hum")
       else Good (0.0));

   function Finite_Result (X : Real; Name : String) return Value
   is (if Finite (X) then Good (X) else Fail (Out_Of_Range, Name));

   function Floor_Hum (W : Real) return Real
   is (if W > Min_Hum then W else Min_Hum);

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
      declare
         W : constant Value :=
           Finite_Result (Molar_Ratio * Pw / (Pressure - Pw), "pressure");
      begin
         return (if W.Ok then Good (Floor_Hum (W.Data)) else W);
      end;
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

   --  Early return of the first failed check.
   --  Use as: C := Check (...); if not C.Ok then return C; end if;

   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value is
      C : constant Value := Check ("t_dry_bulb", T_Dry_Bulb);
   begin
      return (if C.Ok then Pws (T_Dry_Bulb, "t_dry_bulb") else C);
   end Sat_Vap_Pres;

   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "rel_hum", Rel_Hum);
   begin
      if C.Ok then
         C := Rel_Hum_Ok (Rel_Hum);
      end if;
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return (if C.Ok then Good (Rel_Hum * C.Data) else C);
   end Vap_Pres_From_Rel_Hum;

   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "vap_pres", Vap_Pres);
   begin
      if C.Ok then
         C := Not_Negative ("vap_pres", Vap_Pres);
      end if;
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
      C : Value := Check ("vap_pres", Vap_Pres, "pressure", Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("vap_pres", Vap_Pres);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      return (if C.Ok then Hum_Ratio_From_Pw (Vap_Pres, Pressure) else C);
   end Hum_Ratio_From_Vap_Pres;

   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value
   is
      C : Value := Check ("hum_ratio", Hum_Ratio, "pressure", Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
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
      if C.Ok then
         C := Rel_Hum_Ok (Rel_Hum);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Pws (T_Dry_Bulb, "t_dry_bulb");
      end if;
      return
        (if C.Ok then Hum_Ratio_From_Pw (Rel_Hum * C.Data, Pressure) else C);
   end Hum_Ratio_From_Rel_Hum;

   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Pws (T_Dry_Bulb, "t_dry_bulb");
      end if;
      return
        (if C.Ok
         then
           Finite_Result
             (Pw_From_Hum_Ratio (Hum_Ratio, Pressure) / C.Data, "pressure")
         else C);
   end Rel_Hum_From_Hum_Ratio;

   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value is
      C : Value := Check ("hum_ratio", Hum_Ratio);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if not C.Ok then
         return C;
      end if;
      declare
         W : constant Real := Floor_Hum (Hum_Ratio);
      begin
         return Good (W / (1.0 + W));
      end;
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
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Pws (T_Dry_Bulb, "t_dry_bulb");
      end if;
      return (if C.Ok then Hum_Ratio_From_Pw (C.Data, Pressure) else C);
   end Sat_Hum_Ratio;

   function Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "hum_ratio", Hum_Ratio);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if not C.Ok then
         return C;
      end if;
      declare
         W : constant Real := Floor_Hum (Hum_Ratio);
      begin
         return
           Finite_Result
             (1.0
              * (Cp_Air
                 * T_Dry_Bulb
                 + W * (Latent_Heat + Cp_Vapour * T_Dry_Bulb)),
              "t_dry_bulb");
      end;
   end Moist_Air_Enthalpy;

   function Sat_Air_Enthalpy (T_Dry_Bulb, Pressure : Real) return Value is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "pressure", Pressure);
   begin
      if C.Ok then
         C := Sat_Hum_Ratio (T_Dry_Bulb, Pressure);
      end if;
      return (if C.Ok then Moist_Air_Enthalpy (T_Dry_Bulb, C.Data) else C);
   end Sat_Air_Enthalpy;

   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Sat_Hum_Ratio (T_Dry_Bulb, Pressure);
      end if;
      return
        (if C.Ok
         then Finite_Result (Floor_Hum (Hum_Ratio) / C.Data, "hum_ratio")
         else C);
   end Degree_Of_Saturation;

   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C                               : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
      Pws_Wide, Pw, Relative_Humidity : Long_Float;
      W                               : constant Long_Float :=
        Long_Float'Max (Long_Float (Hum_Ratio), 1.0E-7);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Rel_Hum_From_Hum_Ratio (T_Dry_Bulb, Hum_Ratio, Pressure);
      end if;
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
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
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
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Absolute (T_Dry_Bulb);
      end if;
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
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
      W : constant Real := Floor_Hum (Hum_Ratio);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Moist_Air_Volume (T_Dry_Bulb, W, Pressure);
      end if;
      return
        (if C.Ok then Finite_Result ((1.0 + W) / C.Data, "pressure") else C);
   end Moist_Air_Density;

   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Real) return Value
   is
      C : Value := Check ("enthalpy", Enthalpy, "hum_ratio", Hum_Ratio);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if not C.Ok then
         return C;
      end if;
      declare
         W : constant Real := Floor_Hum (Hum_Ratio);
      begin
         return
           Finite_Result
             ((Enthalpy / 1.0 - Latent_Heat * W) / (Cp_Air + Cp_Vapour * W),
              "enthalpy");
      end;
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
      declare
         W : constant Value :=
           Finite_Result
             ((Enthalpy / 1.0 - Cp_Air * T_Dry_Bulb) / Denominator,
              "enthalpy");
      begin
         return (if W.Ok then Good (Floor_Hum (W.Data)) else W);
      end;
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

   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is
      C : Value :=
        Check
          ("station_pressure",
           Station_Pressure,
           "altitude",
           Altitude,
           "t_dry_bulb",
           T_Dry_Bulb);
   begin
      if C.Ok then
         C := Scale_Height (Altitude, T_Dry_Bulb);
      end if;
      return
        (if C.Ok
         then
           Finite_Result
             (Station_Pressure * M.Exp (Altitude / C.Data), "altitude")
         else C);
   end Sea_Level_Pressure;

   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is
      C : Value :=
        Check
          ("sea_level_pressure",
           Sea_Level_Pressure,
           "altitude",
           Altitude,
           "t_dry_bulb",
           T_Dry_Bulb);
   begin
      if C.Ok then
         C := Scale_Height (Altitude, T_Dry_Bulb);
      end if;
      return
        (if C.Ok
         then
           Finite_Result
             (Sea_Level_Pressure / M.Exp (Altitude / C.Data), "altitude")
         else C);
   end Station_Pressure;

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
         if Hi - Lo <= Real (1.0e-14) or else Mid <= Lo or else Mid >= Hi then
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

   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Real) return Value
   is
      C : constant Value :=
        Check ("t_dry_bulb", T_Dry_Bulb, "vap_pres", Vap_Pres);
   begin
      return (if C.Ok then Dew (T_Dry_Bulb, Vap_Pres, "vap_pres") else C);
   end T_Dew_Point_From_Vap_Pres;

   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Real) return Value
   is
      C  : Value :=
        Check ("t_dry_bulb", T_Dry_Bulb, "t_dew_point", T_Dew_Point);
      Pw : Real;
   begin
      if not C.Ok then
         return C;
      end if;
      if T_Dew_Point > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_dew_point");
      end if;
      C := Pws (T_Dew_Point, "t_dew_point");
      if not C.Ok then
         return C;
      end if;
      Pw := C.Data;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return (if C.Ok then Good (Pw / C.Data) else C);
   end Rel_Hum_From_T_Dew_Point;

   function T_Dew_Point_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value
   is
      C : constant Value := Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum);
   begin
      return (if C.Ok then Dew (T_Dry_Bulb, C.Data, "rel_hum") else C);
   end T_Dew_Point_From_Rel_Hum;

   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Real) return Value
   is
      C : Value := Check ("t_dew_point", T_Dew_Point, "pressure", Pressure);
   begin
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if C.Ok then
         C := Pws (T_Dew_Point, "t_dew_point");
      end if;
      return (if C.Ok then Hum_Ratio_From_Pw (C.Data, Pressure) else C);
   end Hum_Ratio_From_T_Dew_Point;

   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
           Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      return
        (if C.Ok
         then
           Dew
             (T_Dry_Bulb, Pw_From_Hum_Ratio (Hum_Ratio, Pressure), "hum_ratio")
         else C);
   end T_Dew_Point_From_Hum_Ratio;

   --  W = ((a - b wet) Ws - c (dry - wet)) / (a + d dry - e wet), lb/lb.
   function Wet_Equation (Dry, Wet, Ws : Real) return Value is
      A   : constant Real :=
        (if Wet >= 32.0 then Real (1093.0) else Real (1220.0));
      B   : constant Real :=
        (if Wet >= 32.0 then Real (0.556) else Real (0.04));
      E   : constant Real := (if Wet >= 32.0 then Real (1.0) else Real (0.48));
      Den : constant Real := A + Cp_Vapour * Dry - E * Wet;
      V   : Value;
   begin
      if Den <= 0.0 then
         return Fail (Out_Of_Range, "t_dry_bulb");
      end if;
      V :=
        Finite_Result
          (((A - B * Wet) * Ws - Cp_Air * (Dry - Wet)) / Den, "t_dry_bulb");
      return (if V.Ok then Good (Floor_Hum (V.Data)) else V);
   end Wet_Equation;

   function Hum_Ratio_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "t_wet_bulb",
           T_Wet_Bulb,
           "pressure",
           Pressure);
   begin
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      if not C.Ok then
         return C;
      end if;
      if T_Wet_Bulb > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_wet_bulb");
      end if;
      C := Pws (T_Wet_Bulb, "t_wet_bulb");
      if C.Ok then
         C := Hum_Ratio_From_Pw (C.Data, Pressure);
      end if;
      return
        (if C.Ok then Wet_Equation (T_Dry_Bulb, T_Wet_Bulb, C.Data) else C);
   end Hum_Ratio_From_T_Wet_Bulb;

   function T_Wet_Bulb_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C           : Value :=
        T_Dew_Point_From_Hum_Ratio (T_Dry_Bulb, Hum_Ratio, Pressure);
      Lo, Mid, Ws : Real;
      Hi          : Real := T_Dry_Bulb;
      Above       : Boolean;
   begin
      if not C.Ok then
         return C;
      end if;
      Lo := C.Data;
      for I in 1 .. 200 loop
         Mid := 0.5 * (Lo + Hi);
         if Hi - Lo <= Real (1.0e-14) or else Mid <= Lo or else Mid >= Hi then
            return Good (Mid);
         end if;
         C := Pws (Mid, "t_dry_bulb");
         if not C.Ok then
            return C;
         end if;
         Above := C.Data = Pressure;
         if not Above then
            if C.Data > Pressure then
               Ws := Min_Hum;
            else
               C := Hum_Ratio_From_Pw (C.Data, Pressure);
               if not C.Ok then
                  return C;
               end if;
               Ws := C.Data;
            end if;
            C := Wet_Equation (T_Dry_Bulb, Mid, Ws);
            if not C.Ok then
               return C;
            end if;
            Above := C.Data > Floor_Hum (Hum_Ratio);
         end if;
         if Above then
            Hi := Mid;
         else
            Lo := Mid;
         end if;
      end loop;
      return Fail (No_Convergence, "hum_ratio");
   end T_Wet_Bulb_From_Hum_Ratio;
   function T_Wet_Bulb_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "t_dew_point",
           T_Dew_Point,
           "pressure",
           Pressure);
   begin
      if not C.Ok then
         return C;
      end if;
      if T_Dew_Point > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_dew_point");
      end if;
      C := Hum_Ratio_From_T_Dew_Point (T_Dew_Point, Pressure);
      return
        (if C.Ok
         then
           Renamed
             (T_Wet_Bulb_From_Hum_Ratio (T_Dry_Bulb, C.Data, Pressure),
              "hum_ratio",
              "t_dew_point")
         else C);
   end T_Wet_Bulb_From_T_Dew_Point;
   function T_Wet_Bulb_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb", T_Dry_Bulb, "rel_hum", Rel_Hum, "pressure", Pressure);
   begin
      if not C.Ok then
         return C;
      end if;
      C := Hum_Ratio_From_Rel_Hum (T_Dry_Bulb, Rel_Hum, Pressure);
      return
        (if C.Ok
         then
           Renamed
             (T_Wet_Bulb_From_Hum_Ratio (T_Dry_Bulb, C.Data, Pressure),
              "hum_ratio",
              "rel_hum")
         else C);
   end T_Wet_Bulb_From_Rel_Hum;
   function Rel_Hum_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "t_wet_bulb",
           T_Wet_Bulb,
           "pressure",
           Pressure);
   begin
      if not C.Ok then
         return C;
      end if;
      if T_Wet_Bulb > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_wet_bulb");
      end if;
      C := Hum_Ratio_From_T_Wet_Bulb (T_Dry_Bulb, T_Wet_Bulb, Pressure);
      return
        (if C.Ok
         then
           Renamed
             (Rel_Hum_From_Hum_Ratio (T_Dry_Bulb, C.Data, Pressure),
              "hum_ratio",
              "t_wet_bulb")
         else C);
   end Rel_Hum_From_T_Wet_Bulb;
   function T_Dew_Point_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb",
           T_Dry_Bulb,
           "t_wet_bulb",
           T_Wet_Bulb,
           "pressure",
           Pressure);
   begin
      if not C.Ok then
         return C;
      end if;
      if T_Wet_Bulb > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_wet_bulb");
      end if;
      C := Hum_Ratio_From_T_Wet_Bulb (T_Dry_Bulb, T_Wet_Bulb, Pressure);
      return
        (if C.Ok
         then
           Renamed
             (T_Dew_Point_From_Hum_Ratio (T_Dry_Bulb, C.Data, Pressure),
              "hum_ratio",
              "t_wet_bulb")
         else C);
   end T_Dew_Point_From_T_Wet_Bulb;
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (Volume, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check ("volume", Volume, "hum_ratio", Hum_Ratio, "pressure", Pressure);
   begin
      if C.Ok then
         C := Not_Negative ("hum_ratio", Hum_Ratio);
      end if;
      if C.Ok then
         C := Pressure_Ok (Pressure);
      end if;
      return
        (if C.Ok
         then
           Finite_Result
             (Volume
              * Pressure_Fac
              * Pressure
              / (R_Da * (1.0 + Volume_Fac * Floor_Hum (Hum_Ratio)))
              - Zero_Offset,
              "volume")
         else C);
   end T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio;
   function Bundle
     (Dry, Moisture, Pressure : Real; Name : String) return State_Result
   is
      V : Types.Moist_Air;
      C : Value :=
        Check ("t_dry_bulb", Dry, Name, Moisture, "pressure", Pressure);
   begin
      if C.Ok and then Name = "t_dew_point" and then Moisture > Dry then
         C := Fail (Inconsistent_Inputs, Name);
      end if;
      if C.Ok then
         if Name = "t_wet_bulb" then
            C := Hum_Ratio_From_T_Wet_Bulb (Dry, Moisture, Pressure);
         elsif Name = "t_dew_point" then
            C := Hum_Ratio_From_T_Dew_Point (Moisture, Pressure);
         else
            C := Hum_Ratio_From_Rel_Hum (Dry, Moisture, Pressure);
         end if;
      end if;
      if not C.Ok then
         return (False, C.Failure);
      end if;
      V.Hum_Ratio := C.Data;
      if Name = "t_wet_bulb" then
         V.T_Wet_Bulb := Moisture;
      else
         C := T_Wet_Bulb_From_Hum_Ratio (Dry, V.Hum_Ratio, Pressure);
         if C.Ok then
            V.T_Wet_Bulb := C.Data;
         end if;
      end if;
      if C.Ok then
         if Name = "t_dew_point" then
            V.T_Dew_Point := Moisture;
         else
            C := T_Dew_Point_From_Hum_Ratio (Dry, V.Hum_Ratio, Pressure);
            if C.Ok then
               V.T_Dew_Point := C.Data;
            end if;
         end if;
      end if;
      if C.Ok then
         if Name = "rel_hum" then
            V.Rel_Hum := Moisture;
         else
            C := Rel_Hum_From_Hum_Ratio (Dry, V.Hum_Ratio, Pressure);
            if C.Ok then
               V.Rel_Hum := C.Data;
            end if;
         end if;
      end if;
      if C.Ok then
         C := Vap_Pres_From_Hum_Ratio (V.Hum_Ratio, Pressure);
         if C.Ok then
            V.Vap_Pres := C.Data;
         end if;
      end if;
      if C.Ok then
         C := Moist_Air_Enthalpy (Dry, V.Hum_Ratio);
         if C.Ok then
            V.Moist_Air_Enthalpy := C.Data;
         end if;
      end if;
      if C.Ok then
         C := Moist_Air_Volume (Dry, V.Hum_Ratio, Pressure);
         if C.Ok then
            V.Moist_Air_Volume := C.Data;
         end if;
      end if;
      if C.Ok then
         C := Degree_Of_Saturation (Dry, V.Hum_Ratio, Pressure);
         if C.Ok then
            V.Degree_Of_Saturation := C.Data;
         end if;
      end if;
      C := Renamed (C, "hum_ratio", Name);
      return (if C.Ok then (True, V) else (False, C.Failure));
   end Bundle;
   function Calc_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return State_Result
   is (Bundle (T_Dry_Bulb, Rel_Hum, Pressure, "rel_hum"));
   function Calc_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return State_Result
   is (Bundle (T_Dry_Bulb, T_Dew_Point, Pressure, "t_dew_point"));
   function Calc_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return State_Result
   is (Bundle (T_Dry_Bulb, T_Wet_Bulb, Pressure, "t_wet_bulb"));
end Ricemath_Psychro.Inch_Pound;
