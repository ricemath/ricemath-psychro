with Interfaces.C;
with System;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Si_Units_32
  with SPARK_Mode => Off
is
   function Round (V : Wide.Value) return Value
   is (if V.Ok then (True, Real (V.Data)) else (False, V.Failure));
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
        External_Name => "rm_psychro_hum_ratio_from_rel_hum_si_f32_propagate";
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
        External_Name =>
          "rm_psychro_hum_ratio_from_t_dew_point_si_f32_propagate";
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
        External_Name => "rm_psychro_hum_ratio_from_vap_pres_si_f32_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_hum_ratio_si_f32_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_vap_pres_si_f32_propagate";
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
        External_Name => "rm_psychro_sat_vap_pres_si_f32_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_hum_ratio_si_f32_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_rel_hum_si_f32_propagate";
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
        External_Name =>
          "rm_psychro_vap_pres_from_t_dew_point_si_f32_propagate";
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
end Ricemath_Psychro.Si_Units_32;
