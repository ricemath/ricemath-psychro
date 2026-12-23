with Interfaces.C;
with System;
with Ricemath_Psychro.Math;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Si_Units
  with SPARK_Mode => Off
is
   package M is new Ricemath_Psychro.Math (Real);
   --  Constants that Rust builds from an f64 are built from a Long_Float.
   Zero_Offset : constant Real := Real (Long_Float'(273.15));
   T_Min       : constant Real := Real (Long_Float'(-100.0));
   T_Max       : constant Real := Real (Long_Float'(200.0));
   T_Triple    : constant Real := Real (Long_Float'(0.01));
   Molar_Ratio : constant Real := Real (Long_Float'(0.621_945));
   Min_Hum     : constant Real := Real (Long_Float'(1.0e-7));
   type Coefficients is array (Positive range 1 .. 7) of Long_Float;
   Ice         : constant Coefficients :=
     [-5.674_535_9E+03,
      6.392_524_7,
      -9.677_843E-03,
      6.221_570_1E-07,
      2.074_782_5E-09,
      -9.484_024E-13,
      4.163_501_9];
   Water       : constant Coefficients :=
     [-5.800_220_6E+03,
      1.391_499_3,
      -4.864_023_9E-02,
      4.176_476_8E-05,
      -1.445_209_3E-08,
      0.0,
      6.545_967_3];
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
      K    : constant Real := T + Zero_Offset;
      C    : constant Coefficients := (if T < T_Triple then Ice else Water);
      Poly : constant Real :=
        K
        * (Real (C (3))
           + K * (Real (C (4)) + K * (Real (C (5)) + K * Real (C (6)))));
   begin
      return
        M.Exp
          (Real (C (1)) / K + Real (C (2)) + Poly + Real (C (7)) * M.Ln (K));
   end Pws_Unchecked;
   function Pws (T : Real; Name : String) return Value
   is (if not Finite (T)
       then Fail (Non_Finite, Name)
       elsif T < T_Min or else T > T_Max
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
   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value
   is (Pws (T_Dry_Bulb, "t_dry_bulb"));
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
   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value
   is (Pws (T_Dew_Point, "t_dew_point"));
   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value is
      C : Value := Check ("vap_pres", Vap_Pres, "pressure", Pressure);
   begin
      C := (if C.Ok then Not_Negative ("vap_pres", Vap_Pres) else C);
      C := (if C.Ok then Pressure_Ok (Pressure) else C);
      return (if C.Ok then Hum_Ratio_From_Pw (Vap_Pres, Pressure) else C);
   end Hum_Ratio_From_Vap_Pres;
   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value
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
          ("t_dry_bulb",
           T_Dry_Bulb,
           "hum_ratio",
           Hum_Ratio,
           "pressure",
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
   --  BEGIN GENERATED UNCERTAINTY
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
        External_Name => "rm_psychro_hum_ratio_from_rel_hum_si_propagate";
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
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_t_dew_point_si_propagate";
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
   function Hum_Ratio_From_Vap_Pres
     (Vap_Pres, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_hum_ratio_from_vap_pres_si_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_hum_ratio_si_propagate";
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
   function Rel_Hum_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_rel_hum_from_vap_pres_si_propagate";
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
   function Sat_Vap_Pres
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_sat_vap_pres_si_propagate";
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
   function Vap_Pres_From_Hum_Ratio
     (Hum_Ratio, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result
   is
      function C_Call
        (V, S, R, Ov, Os, Notes, G : System.Address) return Interfaces.C.int
      with
        Import,
        Convention    => C,
        External_Name => "rm_psychro_vap_pres_from_hum_ratio_si_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_rel_hum_si_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_t_dew_point_si_propagate";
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
   --  END GENERATED UNCERTAINTY
end Ricemath_Psychro.Si_Units;
