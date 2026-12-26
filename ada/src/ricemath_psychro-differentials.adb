with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Psychro.Differentials is
   package Math is new Ada.Numerics.Generic_Elementary_Functions (Real);
   type Dual is record
      V : Real;
      G : Vector := [others => 0.0];
   end record;
   function C (V : Real) return Dual
   is ((V, [others => 0.0]));
   function Variable (V : Real; I : Positive) return Dual is
      R : Dual := C (V);
   begin
      R.G (I) := 1.0;
      return R;
   end Variable;
   function "+" (A, B : Dual) return Dual is
      R : Dual := C (A.V + B.V);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) + B.G (I);
      end loop;
      return R;
   end "+";
   function "-" (A, B : Dual) return Dual is
      R : Dual := C (A.V - B.V);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) - B.G (I);
      end loop;
      return R;
   end "-";
   function "*" (A, B : Dual) return Dual is
      R : Dual := C (A.V * B.V);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) * B.V + A.V * B.G (I);
      end loop;
      return R;
   end "*";
   function "/" (A, B : Dual) return Dual is
      R : Dual := C (A.V / B.V);
   begin
      for I in R.G'Range loop
         R.G (I) := (A.G (I) * B.V - A.V * B.G (I)) / (B.V * B.V);
      end loop;
      return R;
   end "/";
   function Power (A : Dual; P : Real) return Dual is
      R : Dual := C (Math."**" (A.V, P));
      S : constant Real := P * Math."**" (A.V, P - 1.0);
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) * S;
      end loop;
      return R;
   end Power;
   function Exp (A : Dual) return Dual is
      R : Dual := C (Math.Exp (A.V));
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) * R.V;
      end loop;
      return R;
   end Exp;
   function Log (A : Dual) return Dual is
      R : Dual := C (Math.Log (A.V));
   begin
      for I in R.G'Range loop
         R.G (I) := A.G (I) / A.V;
      end loop;
      return R;
   end Log;
   Offset : constant Real := (if System = Si then 273.15 else 459.67);
   Triple : constant Real := (if System = Si then 0.01 else 32.018);
   Freeze : constant Real := (if System = Si then 0.0 else 32.0);
   Low_T  : constant Real := (if System = Si then -100.0 else -148.0);
   High_T : constant Real := (if System = Si then 200.0 else 392.0);
   Gas    : constant Real := (if System = Si then 287.042 else 53.350);
   Pf     : constant Real := (if System = Si then 1.0 else 144.0);
   Cp     : constant Real := (if System = Si then 1.006 else 0.240);
   Latent : constant Real := (if System = Si then 2501.0 else 1061.0);
   Cv     : constant Real := (if System = Si then 1.86 else 0.444);
   Hf     : constant Real := (if System = Si then 1000.0 else 1.0);
   function Pws (Temperature : Dual) return Dual is
      T        : constant Dual := Temperature + C (Offset);
      type Coefficients is array (Positive range 1 .. 7) of Real;
      Ice_Si   : constant Coefficients :=
        [-5674.5359,
         6.3925247,
         -0.009677843,
         6.2215701e-7,
         2.0747825e-9,
         -9.484024e-13,
         4.1635019];
      Water_Si : constant Coefficients :=
        [-5800.2206,
         1.3914993,
         -0.048640239,
         4.1764768e-5,
         -1.4452093e-8,
         0.0,
         6.5459673];
      Ice_Ip   : constant Coefficients :=
        [-10214.165,
         -4.8932428,
         -0.0053765794,
         1.9202377e-7,
         3.5575832e-10,
         -9.0344688e-14,
         4.1635019];
      Water_Ip : constant Coefficients :=
        [-10440.397,
         -11.29465,
         -0.027022355,
         1.289036e-5,
         -2.4780681e-9,
         0.0,
         6.5459673];
      K        : constant Coefficients :=
        (if System = Si
         then (if Temperature.V >= Triple then Water_Si else Ice_Si)
         else (if Temperature.V >= Triple then Water_Ip else Ice_Ip));
   begin
      return
        Exp
          (C (K (1))
           / T
           + C (K (2))
           + T
             * (C (K (3)) + T * (C (K (4)) + T * (C (K (5)) + T * C (K (6)))))
           + C (K (7)) * Log (T));
   end Pws;
   function Floor_Hum (W : Dual) return Dual is
      R : Dual := W;
   begin
      R.V := Real'Max (W.V, 1.0e-7);
      return R;
   end Floor_Hum;
   function Hum (Pw, P : Dual) return Dual
   is (Floor_Hum (C (0.621945) * Pw / (P - Pw)));
   function Vap (W, P : Dual) return Dual
   is (P * Floor_Hum (W) / (C (0.621945) + Floor_Hum (W)));
   function Dew (Dry, Pw : Dual) return Dual is
      Lo : Real := Low_T;
      Hi : Real := High_T;
      T  : Real;
      F  : Dual;
      R  : Dual;
   begin
      for I in 1 .. 80 loop
         T := (Lo + Hi) / 2.0;
         if Pws (C (T)).V < Pw.V then
            Lo := T;
         else
            Hi := T;
         end if;
      end loop;
      T := (Lo + Hi) / 2.0;
      if T >= Dry.V then
         return Dry;
      end if;
      F := Pws (Variable (T, 1));
      R := C (T);
      for I in R.G'Range loop
         R.G (I) := Pw.G (I) / F.G (1);
      end loop;
      return R;
   end Dew;
   function Wet_Hum (Dry, Wet, P : Dual) return Dual is
      Ws            : constant Dual := Hum (Pws (Wet), P);
      A, B, K, D, E : Real;
   begin
      if System = Si then
         if Wet.V >= Freeze then
            A := 2501.0;
            B := 2.326;
            K := 1.006;
            D := 1.86;
            E := 4.186;
         else
            A := 2830.0;
            B := 0.24;
            K := 1.006;
            D := 1.86;
            E := 2.1;
         end if;
      elsif Wet.V >= Freeze then
         A := 1093.0;
         B := 0.556;
         K := 0.240;
         D := 0.444;
         E := 1.0;
      else
         A := 1220.0;
         B := 0.04;
         K := 0.240;
         D := 0.444;
         E := 0.48;
      end if;
      return
        Floor_Hum
          (((C (A) - C (B) * Wet) * Ws - C (K) * (Dry - Wet))
           / (C (A) + C (D) * Dry - C (E) * Wet));
   end Wet_Hum;
   function Wet (Dry, W, P : Dual) return Dual is
      Lo : Real := Dew (Dry, Vap (W, P)).V;
      Hi : Real := Dry.V;
      T  : Real;
      F  : Dual;
      R  : Dual;
   begin
      for I in 1 .. 80 loop
         T := (Lo + Hi) / 2.0;
         if Wet_Hum (C (Dry.V), C (T), C (P.V)).V < W.V then
            Lo := T;
         else
            Hi := T;
         end if;
      end loop;
      T := (Lo + Hi) / 2.0;
      F := Wet_Hum (Variable (Dry.V, 1), Variable (T, 2), Variable (P.V, 3));
      R := C (T);
      for I in R.G'Range loop
         R.G (I) :=
           (W.G (I) - F.G (1) * Dry.G (I) - F.G (3) * P.G (I)) / F.G (2);
      end loop;
      return R;
   end Wet;
   function Enthalpy (T, W : Dual) return Dual
   is (C (Hf) * (C (Cp) * T + W * (C (Latent) + C (Cv) * T)));
   function Volume (T, W, P : Dual) return Dual
   is (C (Gas)
       * (T + C (Offset))
       * (C (1.0) + C (1.607858) * W)
       / (C (Pf) * P));
   type Output_Array is array (Positive range 1 .. 8) of Dual;
   procedure Group_1
     (Name     : String;
      A, B, P  : Dual;
      R, W, Sh : in out Dual;
      Found    : out Boolean)
   is
   begin
      Found := True;
      if Name = "sat_vap_pres" or else Name = "vap_pres_from_t_dew_point" then
         R := Pws (A);
      elsif Name = "vap_pres_from_rel_hum" then
         R := B * Pws (A);
      elsif Name = "rel_hum_from_vap_pres" then
         R := B / Pws (A);
      elsif Name = "rel_hum_from_t_dew_point" then
         R := Pws (B) / Pws (A);
      elsif Name = "hum_ratio_from_vap_pres" then
         R := Hum (A, B);
      elsif Name = "vap_pres_from_hum_ratio" then
         R := Vap (A, B);
      elsif Name = "hum_ratio_from_rel_hum" then
         R := Hum (B * Pws (A), P);
      elsif Name = "rel_hum_from_hum_ratio" then
         R := Vap (B, P) / Pws (A);
      elsif Name = "hum_ratio_from_t_dew_point" or else Name = "sat_hum_ratio"
      then
         R := Hum (Pws (A), B);
      elsif Name = "specific_hum_from_hum_ratio" then
         W := Floor_Hum (A);
         R := W / (C (1.0) + W);
      else
         Found := False;
      end if;
   end Group_1;
   procedure Group_2
     (Name     : String;
      A, B, P  : Dual;
      R, W, Sh : in out Dual;
      Found    : out Boolean)
   is
   begin
      Found := True;
      if Name = "hum_ratio_from_specific_hum" then
         R := Floor_Hum (A / (C (1.0) - A));
      elsif Name = "t_dew_point_from_vap_pres" then
         R := Dew (A, B);
      elsif Name = "t_dew_point_from_rel_hum" then
         R := Dew (A, B * Pws (A));
      elsif Name = "t_dew_point_from_hum_ratio" then
         R := Dew (A, Vap (B, P));
      elsif Name = "hum_ratio_from_t_wet_bulb" then
         R := Wet_Hum (A, B, P);
      elsif Name = "t_wet_bulb_from_hum_ratio" then
         R := Wet (A, B, P);
      elsif Name = "t_wet_bulb_from_rel_hum" then
         R := Wet (A, Hum (B * Pws (A), P), P);
      elsif Name = "t_wet_bulb_from_t_dew_point" then
         R := Wet (A, Hum (Pws (B), P), P);
      elsif Name = "rel_hum_from_t_wet_bulb" then
         R := Vap (Wet_Hum (A, B, P), P) / Pws (A);
      elsif Name = "t_dew_point_from_t_wet_bulb" then
         R := Dew (A, Vap (Wet_Hum (A, B, P), P));
      else
         Found := False;
      end if;
   end Group_2;
   procedure Group_3
     (Name     : String;
      A, B, P  : Dual;
      R, W, Sh : in out Dual;
      Found    : out Boolean)
   is
   begin
      Found := True;
      if Name = "sat_air_enthalpy" then
         R := Enthalpy (A, Hum (Pws (A), B));
      elsif Name = "degree_of_saturation" then
         R := Floor_Hum (B) / Hum (Pws (A), P);
      elsif Name = "vapor_pressure_deficit" then
         R := Pws (A) - Vap (B, P);
      elsif Name = "dry_air_enthalpy" then
         R := C (Hf * Cp) * A;
      elsif Name = "dry_air_volume" then
         R := C (Gas) * (A + C (Offset)) / (C (Pf) * B);
      elsif Name = "dry_air_density" then
         R := C (Pf) * B / (C (Gas) * (A + C (Offset)));
      elsif Name = "moist_air_enthalpy" then
         R := Enthalpy (A, Floor_Hum (B));
      elsif Name = "t_dry_bulb_from_enthalpy_and_hum_ratio" then
         W := Floor_Hum (B);
         R := (A / C (Hf) - C (Latent) * W) / (C (Cp) + C (Cv) * W);
      elsif Name = "hum_ratio_from_enthalpy_and_t_dry_bulb" then
         R :=
           Floor_Hum ((A / C (Hf) - C (Cp) * B) / (C (Latent) + C (Cv) * B));
      elsif Name = "moist_air_volume" then
         R := Volume (A, Floor_Hum (B), P);
      else
         Found := False;
      end if;
   end Group_3;
   procedure Group_4
     (Name     : String;
      A, B, P  : Dual;
      R, W, Sh : in out Dual;
      Found    : out Boolean)
   is
   begin
      Found := True;
      if Name = "moist_air_density" then
         W := Floor_Hum (B);
         R := (C (1.0) + W) / Volume (A, W, P);
      elsif Name = "t_dry_bulb_from_moist_air_volume_and_hum_ratio" then
         R :=
           A
           * C (Pf)
           * P
           / (C (Gas) * (C (1.0) + C (1.607858) * Floor_Hum (B)))
           - C (Offset);
      elsif Name = "standard_atm_pressure" then
         R :=
           C ((if System = Si then 101325.0 else 14.696))
           * Power
               (C (1.0)
                - C ((if System = Si then 2.25577e-5 else 6.8754e-6)) * A,
                5.2559);
      elsif Name = "standard_atm_temperature" then
         R :=
           C ((if System = Si then 15.0 else 59.0))
           - C ((if System = Si then 0.0065 else 0.00356620)) * A;
      elsif Name = "sea_level_pressure" or else Name = "station_pressure" then
         Sh :=
           C ((if System = Si then 287.055 / 9.807 else 53.351))
           * (P
              + C ((if System = Si then 0.0065 else 0.0036)) * B / C (2.0)
              + C (Offset));
         R :=
           (if Name = "sea_level_pressure"
            then A * Exp (B / Sh)
            else A / Exp (B / Sh));
      elsif Name = "t_rankine_from_t_fahrenheit"
        or else Name = "t_kelvin_from_t_celsius"
      then
         R := A + C (Offset);
      elsif Name = "t_fahrenheit_from_t_rankine"
        or else Name = "t_celsius_from_t_kelvin"
      then
         R := A - C (Offset);
      else
         Found := False;
      end if;
   end Group_4;
   procedure Calc
     (Name    : String;
      A, B, P : Dual;
      W       : in out Dual;
      Outputs : in out Output_Array)
   is
      Pw, Ws : Dual;
   begin
      if Name = "calc_from_rel_hum" then
         W := Hum (B * Pws (A), P);
         Outputs (2) := Wet (A, W, P);
         Outputs (3) := Dew (A, Vap (W, P));
         Outputs (4) := B;
      elsif Name = "calc_from_t_dew_point" then
         W := Hum (Pws (B), P);
         Outputs (2) := Wet (A, W, P);
         Outputs (3) := B;
         Outputs (4) := Vap (W, P) / Pws (A);
      else
         W := Wet_Hum (A, B, P);
         Outputs (2) := B;
         Outputs (3) := Dew (A, Vap (W, P));
         Outputs (4) := Vap (W, P) / Pws (A);
      end if;
      Pw := Vap (W, P);
      Ws := Hum (Pws (A), P);
      Outputs (1) := W;
      Outputs (5) := Pw;
      Outputs (6) := Enthalpy (A, Floor_Hum (W));
      Outputs (7) := Volume (A, Floor_Hum (W), P);
      Outputs (8) := Floor_Hum (W) / Ws;
   end Calc;
   function Evaluate (Name : String; X : Vector) return Matrix is
      A                : constant Dual := Variable (X (1), 1);
      B                : constant Dual := Variable (X (2), 2);
      P                : constant Dual := Variable (X (3), 3);
      W, Pw, Ws, R, Sh : Dual := C (0.0);
      Outputs          : Output_Array := [others => C (0.0)];
      Found            : Boolean;
      Gradients        : Matrix;
   begin
      Group_1 (Name, A, B, P, R, W, Sh, Found);
      if not Found then
         Group_2 (Name, A, B, P, R, W, Sh, Found);
      end if;
      if not Found then
         Group_3 (Name, A, B, P, R, W, Sh, Found);
      end if;
      if not Found then
         Group_4 (Name, A, B, P, R, W, Sh, Found);
      end if;
      if not Found then
         Calc (Name, A, B, P, W, Outputs);
      end if;
      if Name'Length < 10
        or else Name (Name'First .. Name'First + 9) /= "calc_from_"
      then
         Outputs (1) := R;
      end if;
      for I in Gradients'Range loop
         Gradients (I) := Outputs (I).G;
      end loop;
      return Gradients;
   end Evaluate;
end Ricemath_Psychro.Differentials;
