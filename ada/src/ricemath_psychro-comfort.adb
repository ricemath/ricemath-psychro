with Ricemath_Psychro.Si_Units;
with Ricemath_Psychro.Math;
--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Comfort
  with SPARK_Mode => Off
is
   package M is new Ricemath_Psychro.Math (Real);
   package S is new Ricemath_Psychro.Si_Units (Real);
   --  Constants that Rust builds from an f64 are built from a Long_Float.
   function K (X : Long_Float) return Real
   is (Real (X));

   Mph_In_Kmh : constant Real := K (1.609_344);
   Min_T_F    : constant Real := K (80.0);
   Min_Rh     : constant Real := K (0.4);
   Max_T_F    : constant Real := K (50.0);
   Min_V_Mph  : constant Real := K (3.0);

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

   --  A result that overflowed to infinity or NaN is an error, never a value.
   function Checked (Name : String; X : Real) return Value
   is (if Finite (X) then Good (X) else Fail (Non_Finite, Name));

   --  Both inputs must be finite. Returns the failure, or Good (0.0).
   function Both_Finite
     (N1 : String; V1 : Real; N2 : String; V2 : Real) return Value
   is (if not Finite (V1)
       then Fail (Non_Finite, N1)
       elsif not Finite (V2)
       then Fail (Non_Finite, N2)
       else Good (0.0));

   function Hi_Args (N1 : String; T, Rh : Real) return Value is
      R : constant Value := Both_Finite (N1, T, "rel_hum", Rh);
   begin
      if not R.Ok then
         return R;
      elsif Rh < 0.0 or else Rh > 1.0 then
         return Fail (Out_Of_Range, "rel_hum");
      else
         return Good (0.0);
      end if;
   end Hi_Args;

   function C_To_F (T_C : Real) return Real
   is (T_C * K (1.8) + K (32.0));

   function In_Range (T_F, Rh : Real) return Boolean
   is (T_F >= Min_T_F and then Rh >= Min_Rh);

   --  The range error: rel_hum when the temperature is fine, else t.
   function Range_Error (N1 : String; T_F, Rh : Real) return Value
   is (if In_Range (T_F, Rh)
       then Good (0.0)
       elsif T_F >= Min_T_F
       then Fail (Out_Of_Range, "rel_hum")
       else Fail (Out_Of_Range, N1));

   function Hi_F_Raw (T, Rh : Real) return Real is
      R : constant Real := Rh * K (100.0);
      V : Real := K (-42.379);
   begin
      V := V + K (2.049_015_23) * T;
      V := V + K (10.143_331_27) * R;
      V := V - K (0.224_755_41) * T * R;
      V := V - K (0.006_837_83) * T * T;
      V := V - K (0.054_817_17) * R * R;
      V := V + K (0.001_228_74) * T * T * R;
      V := V + K (0.000_852_82) * T * R * R;
      V := V - K (0.000_001_99) * T * T * R * R;
      return V;
   end Hi_F_Raw;

   function Hi_C_Raw (T, Rh : Real) return Real is
      R : constant Real := Rh * K (100.0);
      V : Real := K (-8.784_694_755_56);
   begin
      V := V + K (1.611_394_11) * T;
      V := V + K (2.338_548_838_89) * R;
      V := V + K (-0.146_116_05) * T * R;
      V := V + K (-0.012_308_094) * T * T;
      V := V + K (-0.016_424_827_777_8) * R * R;
      V := V + K (2.211_732e-3) * T * T * R;
      V := V + K (7.2546e-4) * T * R * R;
      V := V + K (-3.582e-6) * T * T * R * R;
      return V;
   end Hi_C_Raw;

   function Heat_Index_F (T_F, Rel_Hum : Real) return Value is
      A : constant Value := Hi_Args ("t_f", T_F, Rel_Hum);
      B : constant Value := Range_Error ("t_f", T_F, Rel_Hum);
   begin
      return
        (if not A.Ok
         then A
         elsif not B.Ok
         then B
         else Checked ("t_f", Hi_F_Raw (T_F, Rel_Hum)));
   end Heat_Index_F;

   function Heat_Index_C (T_C, Rel_Hum : Real) return Value is
      A : constant Value := Hi_Args ("t_c", T_C, Rel_Hum);
   begin
      if not A.Ok then
         return A;
      end if;
      declare
         B : constant Value := Range_Error ("t_c", C_To_F (T_C), Rel_Hum);
      begin
         return
           (if not B.Ok then B else Checked ("t_c", Hi_C_Raw (T_C, Rel_Hum)));
      end;
   end Heat_Index_C;

   function Heat_Index_F_Or_Air (T_F, Rel_Hum : Real) return Value is
      A : constant Value := Hi_Args ("t_f", T_F, Rel_Hum);
   begin
      return
        (if not A.Ok
         then A
         elsif In_Range (T_F, Rel_Hum)
         then Checked ("t_f", Hi_F_Raw (T_F, Rel_Hum))
         else Good (T_F));
   end Heat_Index_F_Or_Air;

   function Heat_Index_C_Or_Air (T_C, Rel_Hum : Real) return Value is
      A : constant Value := Hi_Args ("t_c", T_C, Rel_Hum);
   begin
      if not A.Ok then
         return A;
      end if;
      return
        (if In_Range (C_To_F (T_C), Rel_Hum)
         then Checked ("t_c", Hi_C_Raw (T_C, Rel_Hum))
         else Good (T_C));
   end Heat_Index_C_Or_Air;

   function Heat_Index_In_Fitted_Range (T_F, Rel_Hum : Real) return Boolean
   is (In_Range (T_F, Rel_Hum));

   function Wc_Raw (T, V : Real) return Real is
      P : constant Real := M.Pow (V, K (0.16));
   begin
      return K (35.74) + K (0.6215) * T - K (35.75) * P + K (0.4275) * T * P;
   end Wc_Raw;

   function Wc_In_Range (T_F, V_Mph : Real) return Boolean
   is (T_F <= Max_T_F and then V_Mph > Min_V_Mph);

   function Wc_Error (T_F, V_Mph : Real; Tn, Vn : String) return Value
   is (if T_F > Max_T_F
       then Fail (Out_Of_Range, Tn)
       elsif V_Mph <= Min_V_Mph
       then Fail (Out_Of_Range, Vn)
       else Good (0.0));

   function Wind_Chill_F (T_F, V_Mph : Real) return Value is
      A : constant Value := Both_Finite ("t_f", T_F, "v_mph", V_Mph);
      B : constant Value :=
        (if A.Ok then Wc_Error (T_F, V_Mph, "t_f", "v_mph") else A);
   begin
      return (if B.Ok then Good (Wc_Raw (T_F, V_Mph)) else B);
   end Wind_Chill_F;

   function Wind_Chill_F_Or_Air (T_F, V_Mph : Real) return Value is
      A : constant Value := Both_Finite ("t_f", T_F, "v_mph", V_Mph);
   begin
      return
        (if not A.Ok
         then A
         elsif Wc_In_Range (T_F, V_Mph)
         then Good (Wc_Raw (T_F, V_Mph))
         else Good (T_F));
   end Wind_Chill_F_Or_Air;

   function Wind_Chill_C (T_C, V_Kmh : Real) return Value is
      A : constant Value := Both_Finite ("t_c", T_C, "v_kmh", V_Kmh);
   begin
      if not A.Ok then
         return A;
      end if;
      declare
         T_F : constant Real := C_To_F (T_C);
         V   : constant Real := V_Kmh / Mph_In_Kmh;
         B   : constant Value := Wc_Error (T_F, V, "t_c", "v_kmh");
      begin
         return
           (if B.Ok then Good ((Wc_Raw (T_F, V) - K (32.0)) / K (1.8)) else B);
      end;
   end Wind_Chill_C;

   function Wind_Chill_C_Or_Air (T_C, V_Kmh : Real) return Value is
      A : constant Value := Both_Finite ("t_c", T_C, "v_kmh", V_Kmh);
   begin
      if not A.Ok then
         return A;
      end if;
      declare
         T_F : constant Real := C_To_F (T_C);
         V   : constant Real := V_Kmh / Mph_In_Kmh;
      begin
         return
           (if Wc_In_Range (T_F, V)
            then Good ((Wc_Raw (T_F, V) - K (32.0)) / K (1.8))
            else Good (T_C));
      end;
   end Wind_Chill_C_Or_Air;

   function Humidex (T_C, Dew_Point_C : Real) return Value is
      A : constant Value :=
        Both_Finite ("t_c", T_C, "dew_point_c", Dew_Point_C);
   begin
      if not A.Ok then
         return A;
      elsif Dew_Point_C <= K (-273.15) then
         return Fail (Out_Of_Range, "dew_point_c");
      elsif Dew_Point_C > T_C then
         return Fail (Inconsistent_Inputs, "dew_point_c");
      end if;
      declare
         Td : constant Real := Dew_Point_C + K (273.15);
         E  : constant Real :=
           K (6.11) * M.Exp (K (5417.7530) * (1.0 / K (273.16) - 1.0 / Td));
      begin
         return Good (T_C + K (0.5555) * (E - 10.0));
      end;
   end Humidex;

   function Humidex_From_Rh (T_C, Rel_Hum : Real) return Value is
      A : constant Value := Both_Finite ("t_c", T_C, "rel_hum", Rel_Hum);
   begin
      if not A.Ok then
         return A;
      elsif Rel_Hum < 0.0 or else Rel_Hum > 1.0 then
         return Fail (Out_Of_Range, "rel_hum");
      end if;
      declare
         Pws_T : constant S.Value := S.Sat_Vap_Pres (T_C);
      begin
         if not Pws_T.Ok then
            return Fail (Pws_T.Failure.Kind, "t_dry_bulb");
         end if;
         declare
            Pw      : constant Real := Rel_Hum * Pws_T.Data;
            Lo      : Real := K (-100.0);
            Hi      : Real := K (200.0);
            Mid     : Real;
            Dew     : Real := T_C;
            Done    : Boolean := False;
            Lowest  : constant Real := S.Sat_Vap_Pres (K (-100.0)).Data;
            Highest : constant Real := S.Sat_Vap_Pres (K (200.0)).Data;
         begin
            if Pw < Lowest or else Pw > Highest then
               return Fail (Out_Of_Range, "rel_hum");
            end if;
            --  The same bisection as the Rust crate: the smallest
            --  temperature whose saturation pressure is at least Pw.
            for I in 1 .. 200 loop
               Mid := 0.5 * (Lo + Hi);
               if Hi - Lo <= K (1.0e-14) or else Mid <= Lo or else Mid >= Hi
               then
                  Dew := Real'Min (Mid, T_C);
                  Done := True;
                  exit;
               end if;
               if S.Sat_Vap_Pres (Mid).Data >= Pw then
                  Hi := Mid;
               else
                  Lo := Mid;
               end if;
            end loop;
            if not Done then
               return Fail (No_Convergence, "rel_hum");
            end if;
            return Humidex (T_C, Dew);
         end;
      end;
   end Humidex_From_Rh;

   function Band (H : Real) return Humidex_Band
   is (if not (H >= 20.0)
       then Under_20
       elsif H < 30.0
       then From_20_To_29
       elsif H < 40.0
       then From_30_To_39
       elsif H <= 45.0
       then From_40_To_45
       else Over_45);

end Ricemath_Psychro.Comfort;
