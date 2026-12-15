with Ricemath_Psychro.Math;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Si_Units with SPARK_Mode => Off is

   package M is new Ricemath_Psychro.Math (Real);

   --  Constants that Rust builds from an f64 are built from a Long_Float.
   Zero_Offset : constant Real := Real (273.15);
   T_Min       : constant Real := Real (-100.0);
   T_Max       : constant Real := Real (200.0);
   T_Triple    : constant Real := Real (0.01);
   Molar_Ratio : constant Real := Real (0.621_945);
   Min_Hum     : constant Real := Real (1.0e-7);
   Bracket     : constant Real := Real (1.0e-14);
   Max_Iter    : constant := 200;

   Ice_Inv   : constant Real := Real (-5.674_535_9E+03);
   Ice_Const : constant Real := Real (6.392_524_7);
   Ice_Lin   : constant Real := Real (-9.677_843E-03);
   Ice_Sq    : constant Real := Real (6.221_570_1E-07);
   Ice_Cube  : constant Real := Real (2.074_782_5E-09);
   Ice_Four  : constant Real := Real (-9.484_024E-13);
   Ice_Log   : constant Real := Real (4.163_501_9);
   Wat_Inv   : constant Real := Real (-5.800_220_6E+03);
   Wat_Const : constant Real := Real (1.391_499_3);
   Wat_Lin   : constant Real := Real (-4.864_023_9E-02);
   Wat_Sq    : constant Real := Real (4.176_476_8E-05);
   Wat_Cube  : constant Real := Real (-1.445_209_3E-08);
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

   function Rel_Hum_Ok (Rel_Hum : Real) return Value
   is (if Rel_Hum < 0.0 or else Rel_Hum > 1.0
       then Fail (Out_Of_Range, "rel_hum")
       else Good (0.0));

   function Finite_Result (X : Real; Name : String) return Value
   is (if Finite (X) then Good (X) else Fail (Out_Of_Range, Name));

   function Floor_Hum (W : Real) return Real
   is (if W > Min_Hum then W else Min_Hum);

   function Pws_Unchecked (T : Real) return Real is
      K : constant Real := T + Zero_Offset;
   begin
      if T < T_Triple then
         return
           M.Exp
             (Ice_Inv / K
              + Ice_Const
              + K * (Ice_Lin + K * (Ice_Sq + K * (Ice_Cube + K * Ice_Four)))
              + Ice_Log * M.Ln (K));
      end if;
      return
        M.Exp
          (Wat_Inv / K
           + Wat_Const
           + K * (Wat_Lin + K * (Wat_Sq + K * (Wat_Cube + K * 0.0)))
           + Wat_Log * M.Ln (K));
   end Pws_Unchecked;

   function Pws (T : Real; Name : String) return Value
   is (if T < T_Min or else T > T_Max
       then Fail (Out_Of_Range, Name)
       else Good (Pws_Unchecked (T)));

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

   --  Bisection on Pws, as in the Rust bisect.
   function Dew_Point_From_Pw
     (T_Dry_Bulb, Vap_Pres : Real; Name : String) return Value
   is
      Lo : Real := T_Min;
      Hi : Real := T_Max;
   begin
      if Vap_Pres < Pws_Unchecked (T_Min)
        or else Vap_Pres > Pws_Unchecked (T_Max)
      then
         return Fail (Out_Of_Range, Name);
      elsif T_Dry_Bulb < T_Min or else T_Dry_Bulb > T_Max then
         return Fail (Out_Of_Range, "t_dry_bulb");
      end if;
      for Step in 1 .. Max_Iter loop
         declare
            Sum : constant Real := Lo + Hi;
            Mid : constant Real :=
              (if Finite (Sum) then 0.5 * Sum else 0.5 * Lo + 0.5 * Hi);
         begin
            if Hi - Lo <= Bracket or else Mid <= Lo or else Mid >= Hi then
               return Good (Real'Min (Mid, T_Dry_Bulb));
            end if;
            if Pws_Unchecked (Mid) >= Vap_Pres then
               Hi := Mid;
            else
               Lo := Mid;
            end if;
         end;
      end loop;
      return Fail (No_Convergence, Name);
   end Dew_Point_From_Pw;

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
      C : Value := Check ("vap_pres", Vap_Pres, "pressure", Pressure);
   begin
      C := (if C.Ok then Not_Negative ("vap_pres", Vap_Pres) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      return (if C.Ok then Hum_Ratio_From_Pw (Vap_Pres, Pressure) else C);
   end Hum_Ratio_From_Vap_Pres;

   function Vap_Pres_From_Hum_Ratio
     (Hum_Ratio, Pressure : Real) return Value
   is
      C : Value := Check ("hum_ratio", Hum_Ratio, "pressure", Pressure);
   begin
      C := (if C.Ok then Not_Negative ("hum_ratio", Hum_Ratio) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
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
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return
        (if C.Ok then Hum_Ratio_From_Pw (Rel_Hum * C.Data, Pressure) else C);
   end Hum_Ratio_From_Rel_Hum;

   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb", T_Dry_Bulb, "hum_ratio", Hum_Ratio, "pressure",
           Pressure);
   begin
      C := (if C.Ok then Not_Negative ("hum_ratio", Hum_Ratio) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      if not C.Ok then
         return C;
      end if;
      declare
         Pw : constant Real := Pw_From_Hum_Ratio (Hum_Ratio, Pressure);
      begin
         C := Pws (T_Dry_Bulb, "t_dry_bulb");
         return (if C.Ok then Finite_Result (Pw / C.Data, "pressure") else C);
      end;
   end Rel_Hum_From_Hum_Ratio;

   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Real) return Value
   is
      C : Value := Check ("t_dew_point", T_Dew_Point, "pressure", Pressure);
   begin
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dew_Point, "t_dew_point");
      return (if C.Ok then Hum_Ratio_From_Pw (C.Data, Pressure) else C);
   end Hum_Ratio_From_T_Dew_Point;

   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Real) return Value
   is
      C  : constant Value :=
        Check ("t_dry_bulb", T_Dry_Bulb, "t_dew_point", T_Dew_Point);
      Pw : Value;
      Ps : Value;
   begin
      if not C.Ok then
         return C;
      elsif T_Dew_Point > T_Dry_Bulb then
         return Fail (Inconsistent_Inputs, "t_dew_point");
      end if;
      Pw := Pws (T_Dew_Point, "t_dew_point");
      if not Pw.Ok then
         return Pw;
      end if;
      Ps := Pws (T_Dry_Bulb, "t_dry_bulb");
      return (if Ps.Ok then Good (Pw.Data / Ps.Data) else Ps);
   end Rel_Hum_From_T_Dew_Point;

   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value is
      C : Value := Check ("hum_ratio", Hum_Ratio);
   begin
      C := (if C.Ok then Not_Negative ("hum_ratio", Hum_Ratio) else C);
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

   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Real) return Value
   is
      C : constant Value :=
        Check ("t_dry_bulb", T_Dry_Bulb, "vap_pres", Vap_Pres);
   begin
      return
        (if C.Ok
         then Dew_Point_From_Pw (T_Dry_Bulb, Vap_Pres, "vap_pres")
         else C);
   end T_Dew_Point_From_Vap_Pres;

   function T_Dew_Point_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value
   is
      C : Value := Check ("t_dry_bulb", T_Dry_Bulb, "rel_hum", Rel_Hum);
   begin
      C := (if C.Ok then Rel_Hum_Ok (Rel_Hum) else C);
      if not C.Ok then
         return C;
      end if;
      C := Pws (T_Dry_Bulb, "t_dry_bulb");
      return
        (if C.Ok
         then Dew_Point_From_Pw (T_Dry_Bulb, Rel_Hum * C.Data, "rel_hum")
         else C);
   end T_Dew_Point_From_Rel_Hum;

   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is
      C : Value :=
        Check
          ("t_dry_bulb", T_Dry_Bulb, "hum_ratio", Hum_Ratio, "pressure",
           Pressure);
   begin
      C := (if C.Ok then Not_Negative ("hum_ratio", Hum_Ratio) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      return
        (if C.Ok
         then
           Dew_Point_From_Pw
             (T_Dry_Bulb, Pw_From_Hum_Ratio (Hum_Ratio, Pressure), "hum_ratio")
         else C);
   end T_Dew_Point_From_Hum_Ratio;

   function Shift (Name : String; X, Delta_T : Real) return Value is
      C : constant Value := Check (Name, X);
   begin
      return (if C.Ok then Finite_Result (X + Delta_T, Name) else C);
   end Shift;

   function T_Celsius_From_T_Kelvin (T_Kelvin : Real) return Value
   is (Shift ("t_kelvin", T_Kelvin, -Zero_Offset));

   function T_Kelvin_From_T_Celsius (T_Celsius : Real) return Value
   is (Shift ("t_celsius", T_Celsius, Zero_Offset));
end Ricemath_Psychro.Si_Units;
