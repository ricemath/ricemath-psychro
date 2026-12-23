with Interfaces.C;
with System;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Inch_Pound_32
  with SPARK_Mode => Off
is
   function Round (V : Wide.Value) return Value
   is (if V.Ok then (True, Real (V.Data)) else (False, V.Failure));
   function Round (V : Wide.State_Result) return State_Result
   is (if V.Ok
       then
         (True,
          (Real (V.Value.Hum_Ratio),
           Real (V.Value.T_Wet_Bulb),
           Real (V.Value.T_Dew_Point),
           Real (V.Value.Rel_Hum),
           Real (V.Value.Vap_Pres),
           Real (V.Value.Moist_Air_Enthalpy),
           Real (V.Value.Moist_Air_Volume),
           Real (V.Value.Degree_Of_Saturation)))
       else (False, V.Failure));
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
        External_Name => "rm_psychro_calc_from_rel_hum_ip_f32_propagate";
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
        External_Name => "rm_psychro_calc_from_t_dew_point_ip_f32_propagate";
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
        External_Name => "rm_psychro_calc_from_t_wet_bulb_ip_f32_propagate";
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
        External_Name => "rm_psychro_degree_of_saturation_ip_f32_propagate";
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
        External_Name => "rm_psychro_dry_air_density_ip_f32_propagate";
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
        External_Name => "rm_psychro_dry_air_enthalpy_ip_f32_propagate";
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
        External_Name => "rm_psychro_dry_air_volume_ip_f32_propagate";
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
          "rm_psychro_hum_ratio_from_enthalpy_and_t_dry_bulb_ip_f32_propagate";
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
        External_Name => "rm_psychro_hum_ratio_from_rel_hum_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_hum_ratio_from_specific_hum_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_hum_ratio_from_t_dew_point_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_hum_ratio_from_t_wet_bulb_ip_f32_propagate";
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
        External_Name => "rm_psychro_hum_ratio_from_vap_pres_ip_f32_propagate";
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
        External_Name => "rm_psychro_moist_air_density_ip_f32_propagate";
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
        External_Name => "rm_psychro_moist_air_enthalpy_ip_f32_propagate";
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
        External_Name => "rm_psychro_moist_air_volume_ip_f32_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_hum_ratio_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_rel_hum_from_t_dew_point_ip_f32_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_t_wet_bulb_ip_f32_propagate";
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
        External_Name => "rm_psychro_rel_hum_from_vap_pres_ip_f32_propagate";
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
        External_Name => "rm_psychro_sat_air_enthalpy_ip_f32_propagate";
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
        External_Name => "rm_psychro_sat_hum_ratio_ip_f32_propagate";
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
        External_Name => "rm_psychro_sat_vap_pres_ip_f32_propagate";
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
        External_Name => "rm_psychro_sea_level_pressure_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_specific_hum_from_hum_ratio_ip_f32_propagate";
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
        External_Name => "rm_psychro_standard_atm_pressure_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_standard_atm_temperature_ip_f32_propagate";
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
        External_Name => "rm_psychro_station_pressure_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_dew_point_from_hum_ratio_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_dew_point_from_rel_hum_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_dew_point_from_t_wet_bulb_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_dew_point_from_vap_pres_ip_f32_propagate";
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
          "rm_psychro_t_dry_bulb_from_enthalpy_and_hum_ratio_ip_f32_propagate";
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
          "rm_psychro_t_dry_bulb_from_moist_air_volume_and_hum_ratio_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_fahrenheit_from_t_rankine_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_rankine_from_t_fahrenheit_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_wet_bulb_from_hum_ratio_ip_f32_propagate";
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
        External_Name => "rm_psychro_t_wet_bulb_from_rel_hum_ip_f32_propagate";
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
        External_Name =>
          "rm_psychro_t_wet_bulb_from_t_dew_point_ip_f32_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_hum_ratio_ip_f32_propagate";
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
        External_Name => "rm_psychro_vap_pres_from_rel_hum_ip_f32_propagate";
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
          "rm_psychro_vap_pres_from_t_dew_point_ip_f32_propagate";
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
        External_Name => "rm_psychro_vapor_pressure_deficit_ip_f32_propagate";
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
end Ricemath_Psychro.Inch_Pound_32;
