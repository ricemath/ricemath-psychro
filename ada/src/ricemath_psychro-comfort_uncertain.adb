with Ricemath_Psychro.Comfort;
with Ricemath_Psychro.Math;
with Ricemath_Psychro.Process;
with Ricemath_Psychro.Si_Units;

package body Ricemath_Psychro.Comfort_Uncertain
  with SPARK_Mode => Off
is
   package C is new Ricemath_Psychro.Comfort (Real);
   package P is new Ricemath_Psychro.Process (Real);
   package S is new Ricemath_Psychro.Si_Units (Real);
   package M is new Ricemath_Psychro.Math (Real);

   function K (X : Long_Float) return Real
   is (Real (X));

   Mph_In_Kmh : constant Real := K (1.609_344);

   function Fail (Kind : Error_Kind; Name : String) return Result is
      Text : String (1 .. Max_Name) := [others => ' '];
   begin
      Text (1 .. Name'Length) := Name;
      return
        (Ok      => False,
         Failure => (Length => Max_Name, Kind => Kind, Input => Text));
   end Fail;

   function Finite (X : Real) return Boolean
   is (X = X and then abs X <= Real'Last);

   function Bad_Sd (X : Real) return Boolean
   is (not Finite (X) or else X < 0.0);

   function Pack
     (Plain : C.Value; D1, D2 : Real; A, B : Measured; Fit : Real)
      return Result
   is
      Var : constant Real :=
        Fit
        * Fit
        + D1 * D1 * A.Std_Dev * A.Std_Dev
        + D2 * D2 * B.Std_Dev * B.Std_Dev;
   begin
      if not Plain.Ok then
         return (Ok => False, Failure => Plain.Failure);
      end if;
      return
        (Ok   => True,
         Data => (Value => Plain.Data, Std_Dev => M.Pow (Var, K (0.5))));
   end Pack;

   --  The standard deviation checks of a function with two measured inputs.
   function Checked
     (N1 : String; A : Measured; N2 : String; B : Measured; Fit : Real)
      return Result
   is (if Bad_Sd (Fit)
       then Fail (Out_Of_Range, "fit_uncertainty")
       elsif Bad_Sd (A.Std_Dev)
       then Fail (Out_Of_Range, N1)
       elsif Bad_Sd (B.Std_Dev)
       then Fail (Out_Of_Range, N2)
       else (Ok => True, Data => (Value => 0.0, Std_Dev => 0.0)));

   procedure Hi_F_Grad (T, Rh : Real; Dt, Dh : out Real) is
      R  : constant Real := Rh * K (100.0);
      Dr : Real;
   begin
      Dt :=
        K (2.049_015_23)
        - K (0.224_755_41) * R
        - K (2.0) * K (0.006_837_83) * T;
      Dt := Dt + K (2.0) * K (0.001_228_74) * T * R;
      Dt := Dt + K (0.000_852_82) * R * R;
      Dt := Dt - K (2.0) * K (0.000_001_99) * T * R * R;
      Dr :=
        K (10.143_331_27)
        - K (0.224_755_41) * T
        - K (2.0) * K (0.054_817_17) * R;
      Dr := Dr + K (0.001_228_74) * T * T;
      Dr := Dr + K (2.0) * K (0.000_852_82) * T * R;
      Dr := Dr - K (2.0) * K (0.000_001_99) * T * T * R;
      Dh := Dr * K (100.0);
   end Hi_F_Grad;

   function Heat_Index_F_U
     (T_F, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk    : constant Result :=
        Checked ("t_f", T_F, "rel_hum", Rel_Hum, Fit_Uncertainty);
      Dt, Dh : Real;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      Hi_F_Grad (T_F.Value, Rel_Hum.Value, Dt, Dh);
      return
        Pack
          (C.Heat_Index_F (T_F.Value, Rel_Hum.Value),
           Dt,
           Dh,
           T_F,
           Rel_Hum,
           Fit_Uncertainty);
   end Heat_Index_F_U;

   function Heat_Index_C_U
     (T_C, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk : constant Result :=
        Checked ("t_c", T_C, "rel_hum", Rel_Hum, Fit_Uncertainty);
      T   : constant Real := T_C.Value;
      R   : constant Real := Rel_Hum.Value * K (100.0);
      C4  : constant Real := K (-0.146_116_05);
      C5  : constant Real := K (-0.012_308_094);
      C6  : constant Real := K (-0.016_424_827_777_8);
      C7  : constant Real := K (2.211_732e-3);
      C8  : constant Real := K (7.2546e-4);
      C9  : constant Real := K (-3.582e-6);
      Dt  : Real;
      Dr  : Real;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      Dt := K (1.611_394_11) + C4 * R + K (2.0) * C5 * T;
      Dt := Dt + K (2.0) * C7 * T * R + C8 * R * R;
      Dt := Dt + K (2.0) * C9 * T * R * R;
      Dr := K (2.338_548_838_89) + C4 * T + K (2.0) * C6 * R;
      Dr := Dr + C7 * T * T + K (2.0) * C8 * T * R;
      Dr := Dr + K (2.0) * C9 * T * T * R;
      return
        Pack
          (C.Heat_Index_C (T, Rel_Hum.Value),
           Dt,
           Dr * K (100.0),
           T_C,
           Rel_Hum,
           Fit_Uncertainty);
   end Heat_Index_C_U;

   --  Partial derivatives of the degF wind chill formula.
   procedure Wc_Grad (T, V : Real; Dt, Dv : out Real) is
      Pw : constant Real := M.Pow (V, K (0.16));
   begin
      Dt := K (0.6215) + K (0.4275) * Pw;
      Dv := K (0.16) * Pw / V * (K (0.4275) * T - K (35.75));
   end Wc_Grad;

   function Wind_Chill_F_U
     (T_F, V_Mph : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk    : constant Result :=
        Checked ("t_f", T_F, "v_mph", V_Mph, Fit_Uncertainty);
      Dt, Dv : Real := 0.0;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      if C.Wind_Chill_F (T_F.Value, V_Mph.Value).Ok then
         Wc_Grad (T_F.Value, V_Mph.Value, Dt, Dv);
      end if;
      return
        Pack
          (C.Wind_Chill_F (T_F.Value, V_Mph.Value),
           Dt,
           Dv,
           T_F,
           V_Mph,
           Fit_Uncertainty);
   end Wind_Chill_F_U;

   function Wind_Chill_C_U
     (T_C, V_Kmh : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk    : constant Result :=
        Checked ("t_c", T_C, "v_kmh", V_Kmh, Fit_Uncertainty);
      Dt, Dv : Real := 0.0;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      if C.Wind_Chill_C (T_C.Value, V_Kmh.Value).Ok then
         Wc_Grad
           (T_C.Value * K (1.8) + K (32.0), V_Kmh.Value / Mph_In_Kmh, Dt, Dv);
         Dv := Dv / Mph_In_Kmh / K (1.8);
      end if;
      return
        Pack
          (C.Wind_Chill_C (T_C.Value, V_Kmh.Value),
           Dt,
           Dv,
           T_C,
           V_Kmh,
           Fit_Uncertainty);
   end Wind_Chill_C_U;

   --  Derivative of the humidex vapour pressure by the dew point.
   function Vapour_Slope (Dew : Real) return Real is
      Td : constant Real := Dew + K (273.15);
      E  : constant Real :=
        K (6.11) * M.Exp (K (5417.7530) * (1.0 / K (273.16) - 1.0 / Td));
   begin
      return E * K (5417.7530) / (Td * Td);
   end Vapour_Slope;

   function Humidex_U
     (T_C, Dew_Point_C : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk   : constant Result :=
        Checked ("t_c", T_C, "dew_point_c", Dew_Point_C, Fit_Uncertainty);
      Plain : constant C.Value := C.Humidex (T_C.Value, Dew_Point_C.Value);
      Dd    : Real := 0.0;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      if Plain.Ok then
         Dd := K (0.5555) * Vapour_Slope (Dew_Point_C.Value);
      end if;
      return Pack (Plain, 1.0, Dd, T_C, Dew_Point_C, Fit_Uncertainty);
   end Humidex_U;

   --  Dew point in degC by bisection of the SI saturation pressure.
   function Dew_Of (T, Rh : Real) return Real is
      Pw  : constant Real := Rh * S.Sat_Vap_Pres (T).Data;
      Lo  : Real := K (-100.0);
      Hi  : Real := K (200.0);
      Mid : Real;
   begin
      for Count in 1 .. 200 loop
         Mid := (Lo + Hi) / K (2.0);
         if S.Sat_Vap_Pres (Mid).Data < Pw then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Real'Min ((Lo + Hi) / K (2.0), T);
   end Dew_Of;

   --  Slope of the SI saturation pressure by central difference.
   function Pws_Slope (T : Real) return Real is
      H : constant Real := K (1.0e-3);
   begin
      return
        (S.Sat_Vap_Pres (T + H).Data - S.Sat_Vap_Pres (T - H).Data)
        / (K (2.0) * H);
   end Pws_Slope;

   function Humidex_From_Rh_U
     (T_C, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result
   is
      Chk   : constant Result :=
        Checked ("t_c", T_C, "rel_hum", Rel_Hum, Fit_Uncertainty);
      Plain : constant C.Value := C.Humidex_From_Rh (T_C.Value, Rel_Hum.Value);
      D1    : Real := 1.0;
      D2    : Real := 0.0;
   begin
      if not Chk.Ok then
         return Chk;
      end if;
      if Plain.Ok then
         declare
            Dew   : constant Real := Dew_Of (T_C.Value, Rel_Hum.Value);
            P_T   : constant Real := Pws_Slope (T_C.Value);
            P_Dew : constant Real := Pws_Slope (Dew);
            Pws_T : constant Real := S.Sat_Vap_Pres (T_C.Value).Data;
            De    : constant Real := K (0.5555) * Vapour_Slope (Dew);
         begin
            D1 := 1.0 + De * Rel_Hum.Value * P_T / P_Dew;
            D2 := De * Pws_T / P_Dew;
         end;
      end if;
      return Pack (Plain, D1, D2, T_C, Rel_Hum, Fit_Uncertainty);
   end Humidex_From_Rh_U;

   --  Processes by central differences.
   type Vec6 is array (1 .. 6) of Real;
   type Vec5 is array (1 .. 5) of Real;
   type Kind_Of is (Mixing, Coiling);

   function Eval
     (Kind     : Kind_Of;
      V        : Vec6;
      Pressure : Real;
      Out_V    : out Vec5;
      Fog      : out Boolean) return Result is
   begin
      Out_V := [others => 0.0];
      Fog := False;
      case Kind is
         when Mixing  =>
            declare
               R : constant P.Mix_Result :=
                 P.Mix_Streams
                   (V (1), V (2), V (3), V (4), V (5), V (6), Pressure);
            begin
               if not R.Ok then
                  return (Ok => False, Failure => R.Failure);
               end if;
               Out_V :=
                 [R.Data.Dry_Air_Flow,
                  R.Data.T_Dry_Bulb,
                  R.Data.Hum_Ratio,
                  R.Data.Enthalpy,
                  R.Data.Rel_Hum];
               Fog := R.Data.Fog;
            end;

         when Coiling =>
            declare
               R : constant P.Coil_Result :=
                 P.Coil_Loads (V (1), V (2), V (3), V (4), V (5), V (6));
            begin
               if not R.Ok then
                  return (Ok => False, Failure => R.Failure);
               end if;
               Out_V :=
                 [R.Data.Condensate_Flow,
                  R.Data.Total,
                  R.Data.Sensible,
                  R.Data.Latent,
                  R.Data.Sensible_Heat_Ratio];
            end;
      end case;
      return (Ok => True, Data => (Value => 0.0, Std_Dev => 0.0));
   end Eval;

   type Estimates is array (1 .. 5) of Estimate;
   type Inputs is array (1 .. 6) of Measured;
   type Names is array (1 .. 6) of String (1 .. 12);

   function Propagate
     (Kind     : Kind_Of;
      X        : Inputs;
      Pressure : Real;
      Out_E    : out Estimates;
      Fog      : out Boolean) return Result
   is
      Mix_Names  : constant Names :=
        ["m1          ",
         "t1          ",
         "w1          ",
         "m2          ",
         "t2          ",
         "w2          "];
      Coil_Names : constant Names :=
        ["m           ",
         "t_in        ",
         "w_in        ",
         "t_out       ",
         "w_out       ",
         "t_condensate"];
      Names_Of   : constant Names :=
        (if Kind = Mixing then Mix_Names else Coil_Names);
      Floor      : constant Real :=
        Real'Max (K (1.0e-8), Real'Model_Epsilon * 100.0);
      V          : Vec6;
      Centre     : Vec5;
      Var        : Vec5 := [others => 0.0];
      Status     : Result;
      Ignore     : Boolean;
   begin
      Out_E := [others => (Value => 0.0, Std_Dev => 0.0)];
      Fog := False;
      for I in X'Range loop
         if Bad_Sd (X (I).Std_Dev) then
            return
              Fail
                (Out_Of_Range, Names_Of (I) (1 .. Natural'Min (12, Max_Name)));
         end if;
         V (I) := X (I).Value;
      end loop;
      Status := Eval (Kind, V, Pressure, Centre, Fog);
      if not Status.Ok then
         return Status;
      end if;
      for I in X'Range loop
         if X (I).Std_Dev > 0.0 then
            declare
               Step     : constant Real :=
                 Real'Max (abs X (I).Value * K (1.0e-6), Floor);
               Up, Down : Vec6 := V;
               A, B     : Vec5;
            begin
               Up (I) := Up (I) + Step;
               Down (I) := Down (I) - Step;
               Status := Eval (Kind, Up, Pressure, A, Ignore);
               if not Status.Ok then
                  return Status;
               end if;
               Status := Eval (Kind, Down, Pressure, B, Ignore);
               if not Status.Ok then
                  return Status;
               end if;
               for J in Var'Range loop
                  declare
                     D : constant Real :=
                       (A (J) - B (J)) / (K (2.0) * Step) * X (I).Std_Dev;
                  begin
                     Var (J) := Var (J) + D * D;
                  end;
               end loop;
            end;
         end if;
      end loop;
      for J in Var'Range loop
         Out_E (J) :=
           (Value => Centre (J), Std_Dev => M.Pow (Var (J), K (0.5)));
      end loop;
      return (Ok => True, Data => (Value => 0.0, Std_Dev => 0.0));
   end Propagate;

   function Mix_Streams_U
     (M1, T1, W1, M2, T2, W2 : Measured; Pressure : Real) return Mix_Result_U
   is
      E   : Estimates;
      Fog : Boolean;
      R   : constant Result :=
        Propagate (Mixing, [M1, T1, W1, M2, T2, W2], Pressure, E, Fog);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      return
        (Ok   => True,
         Data =>
           (Dry_Air_Flow => E (1),
            T_Dry_Bulb   => E (2),
            Hum_Ratio    => E (3),
            Enthalpy     => E (4),
            Rel_Hum      => E (5),
            Fog          => Fog));
   end Mix_Streams_U;

   function Coil_Loads_U
     (M, T_In, W_In, T_Out, W_Out, T_Condensate : Measured)
      return Coil_Result_U
   is
      E   : Estimates;
      Fog : Boolean;
      R   : constant Result :=
        Propagate
          (Coiling, [M, T_In, W_In, T_Out, W_Out, T_Condensate], 0.0, E, Fog);
   begin
      if not R.Ok then
         return (Ok => False, Failure => R.Failure);
      end if;
      return
        (Ok   => True,
         Data =>
           (Condensate_Flow     => E (1),
            Total               => E (2),
            Sensible            => E (3),
            Latent              => E (4),
            Sensible_Heat_Ratio => E (5)));
   end Coil_Loads_U;

end Ricemath_Psychro.Comfort_Uncertain;
