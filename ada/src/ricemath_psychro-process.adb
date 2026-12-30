--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Process
  with SPARK_Mode => Off
is
   --  Liquid water: 1 Btu/(lb degF), enthalpy 0 at 32 degF.
   C_Water       : constant Real := 1.0;
   T_Liquid_Zero : constant Real := 32.0;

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

   function Of_Ip (V : Ip.Value) return Value
   is (if V.Ok then Good (V.Data) else (Ok => False, Failure => V.Failure));

   --  Argument checks. Each gives a failure or Good (0.0).
   function Check_Finite (X : Real; Name : String) return Value
   is (if Finite (X) then Good (0.0) else Fail (Non_Finite, Name));

   function Check_Flow (X : Real; Name : String) return Value
   is (if not Finite (X)
       then Fail (Non_Finite, Name)
       elsif X > 0.0
       then Good (0.0)
       else Fail (Out_Of_Range, Name));

   function Check_Ratio (X : Real; Name : String) return Value
   is (if not Finite (X)
       then Fail (Non_Finite, Name)
       elsif X >= 0.0
       then Good (0.0)
       else Fail (Out_Of_Range, Name));

   function Check_Unit (X : Real; Name : String) return Value
   is (if not Finite (X)
       then Fail (Non_Finite, Name)
       elsif X >= 0.0 and then X <= 1.0
       then Good (0.0)
       else Fail (Out_Of_Range, Name));

   function Check_Pressure (X : Real) return Value
   is (Check_Flow (X, "pressure"));

   --  The first failure of a list of checks, or Good (0.0).
   type Checks is array (Positive range <>) of Value;

   function First (C : Checks) return Value is
   begin
      for V of C loop
         if not V.Ok then
            return V;
         end if;
      end loop;
      return Good (0.0);
   end First;

   function To_Mix (V : Value) return Mix_Result
   is (Ok => False, Failure => V.Failure);

   function To_State (V : Value) return State_Result
   is (Ok => False, Failure => V.Failure);

   function To_Coil (V : Value) return Coil_Result
   is (Ok => False, Failure => V.Failure);

   function Mix_Core
     (M1, T1, W1, M2, T2, W2, Pressure : Real) return Mix_Result
   is
      H1 : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T1, W1));
      H2 : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T2, W2));
   begin
      if not H1.Ok then
         return To_Mix (H1);
      elsif not H2.Ok then
         return To_Mix (H2);
      end if;
      declare
         M3 : constant Real := M1 + M2;
         W3 : constant Real := (M1 * W1 + M2 * W2) / M3;
         H3 : constant Real := (M1 * H1.Data + M2 * H2.Data) / M3;
         T3 : constant Value :=
           Of_Ip (Ip.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H3, W3));
      begin
         if not T3.Ok then
            return To_Mix (T3);
         end if;
         declare
            Ws : constant Value :=
              Of_Ip (Ip.Sat_Hum_Ratio (T3.Data, Pressure));
            Rh : constant Value :=
              Of_Ip (Ip.Rel_Hum_From_Hum_Ratio (T3.Data, W3, Pressure));
         begin
            if not Ws.Ok then
               return To_Mix (Ws);
            elsif not Rh.Ok then
               return To_Mix (Rh);
            end if;
            return
              (Ok   => True,
               Data =>
                 (Dry_Air_Flow => M3,
                  T_Dry_Bulb   => T3.Data,
                  Hum_Ratio    => W3,
                  Enthalpy     => H3,
                  Rel_Hum      => Rh.Data,
                  Fog          => W3 > Ws.Data));
         end;
      end;
   end Mix_Core;

   function Mix_Streams
     (M1, T1, W1, M2, T2, W2, Pressure : Real) return Mix_Result
   is
      C : constant Value :=
        First
          ([Check_Flow (M1, "m1"),
            Check_Finite (T1, "t1"),
            Check_Ratio (W1, "w1"),
            Check_Flow (M2, "m2"),
            Check_Finite (T2, "t2"),
            Check_Ratio (W2, "w2"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return To_Mix (C);
      end if;
      return Mix_Core (M1, T1, W1, M2, T2, W2, Pressure);
   end Mix_Streams;

   function Mix_Fraction_For_Humidity (W1, W2, W_Target : Real) return Value is
      C : constant Value :=
        First
          ([Check_Ratio (W1, "w1"),
            Check_Ratio (W2, "w2"),
            Check_Ratio (W_Target, "w_target")]);
   begin
      if not C.Ok then
         return C;
      elsif W1 = W2 then
         return Fail (Inconsistent_Inputs, "w2");
      end if;
      declare
         F : constant Real := (W_Target - W2) / (W1 - W2);
      begin
         return
           (if F >= 0.0 and then F <= 1.0
            then Good (F)
            else Fail (Out_Of_Range, "w_target"));
      end;
   end Mix_Fraction_For_Humidity;

   function Mix_Fraction_For_Temperature
     (T1, W1, T2, W2, T_Target, Pressure : Real) return Value
   is
      C : constant Value :=
        First
          ([Check_Finite (T1, "t1"),
            Check_Finite (T2, "t2"),
            Check_Finite (T_Target, "t_target"),
            Check_Ratio (W1, "w1"),
            Check_Ratio (W2, "w2"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return C;
      elsif T_Target < Real'Min (T1, T2) or else T_Target > Real'Max (T1, T2)
      then
         return Fail (Out_Of_Range, "t_target");
      elsif T1 = T2 then
         return Fail (Inconsistent_Inputs, "t2");
      elsif T_Target = T1 then
         return Good (1.0);
      elsif T_Target = T2 then
         return Good (0.0);
      end if;
      declare
         H1 : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T1, W1));
         H2 : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T2, W2));
      begin
         if not H1.Ok then
            return H1;
         elsif not H2.Ok then
            return H2;
         end if;
         declare
            Lo      : Real := 0.0;
            Hi      : Real := 1.0;
            Sign_Lo : constant Boolean := T2 - T_Target >= 0.0;
            F       : Real := (T_Target - T2) / (T1 - T2);
         begin
            for Step in 1 .. 200 loop
               declare
                  W : constant Real := F * W1 + (1.0 - F) * W2;
                  H : constant Real := F * H1.Data + (1.0 - F) * H2.Data;
                  T : constant Value :=
                    Of_Ip (Ip.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H, W));
               begin
                  if not T.Ok then
                     return T;
                  end if;
                  declare
                     G : constant Real := T.Data - T_Target;
                  begin
                     if G = 0.0 or else Hi - Lo < 1.0e-15 then
                        return Good (F);
                     elsif (G >= 0.0) = Sign_Lo then
                        Lo := F;
                     else
                        Hi := F;
                     end if;
                     F := 0.5 * (Lo + Hi);
                  end;
               end;
            end loop;
            return Fail (No_Convergence, "t_target");
         end;
      end;
   end Mix_Fraction_For_Temperature;

   function State_Of (T, W, Pressure : Real) return State_Result is
      H  : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T, W));
      Rh : constant Value :=
        Of_Ip (Ip.Rel_Hum_From_Hum_Ratio (T, W, Pressure));
   begin
      if not H.Ok then
         return To_State (H);
      elsif not Rh.Ok then
         return To_State (Rh);
      end if;
      return
        (Ok   => True,
         Data =>
           (T_Dry_Bulb => T,
            Hum_Ratio  => W,
            Enthalpy   => H.Data,
            Rel_Hum    => Rh.Data));
   end State_Of;

   function Sensible_Heat (M, T_In, T_Out, W, Pressure : Real) return Value is
      C : constant Value :=
        First
          ([Check_Finite (M, "m"),
            Check_Ratio (W, "w"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         H_Out : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T_Out, W));
         H_In  : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T_In, W));
      begin
         if not H_Out.Ok then
            return H_Out;
         elsif not H_In.Ok then
            return H_In;
         end if;
         return Good (M * (H_Out.Data - H_In.Data));
      end;
   end Sensible_Heat;

   function Coil_Loads
     (M, T_In, W_In, T_Out, W_Out, T_Condensate : Real) return Coil_Result
   is
      C : constant Value :=
        First
          ([Check_Flow (M, "m"),
            Check_Finite (T_In, "t_in"),
            Check_Finite (T_Out, "t_out"),
            Check_Finite (T_Condensate, "t_condensate"),
            Check_Ratio (W_In, "w_in"),
            Check_Ratio (W_Out, "w_out")]);
   begin
      if not C.Ok then
         return To_Coil (C);
      elsif W_Out > W_In then
         return To_Coil (Fail (Inconsistent_Inputs, "w_out"));
      end if;
      declare
         H_In  : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T_In, W_In));
         H_Out : constant Value :=
           Of_Ip (Ip.Moist_Air_Enthalpy (T_Out, W_Out));
         H_Mid : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T_In, W_Out));
      begin
         if not H_In.Ok then
            return To_Coil (H_In);
         elsif not H_Out.Ok then
            return To_Coil (H_Out);
         elsif not H_Mid.Ok then
            return To_Coil (H_Mid);
         end if;
         declare
            Mc       : constant Real := M * (W_In - W_Out);
            H_Liquid : constant Real :=
              C_Water * (T_Condensate - T_Liquid_Zero);
            Total    : constant Real :=
              M * (H_In.Data - H_Out.Data) - Mc * H_Liquid;
            Sens     : constant Real := M * (H_Mid.Data - H_Out.Data);
         begin
            if Total = 0.0 then
               return To_Coil (Fail (Inconsistent_Inputs, "t_out"));
            end if;
            if not Finite (Total)
              or else not Finite (Sens)
              or else not Finite (Total - Sens)
              or else not Finite (Sens / Total)
            then
               return To_Coil (Fail (Non_Finite, "total"));
            end if;
            return
              (Ok   => True,
               Data =>
                 (Condensate_Flow     => Mc,
                  Total               => Total,
                  Sensible            => Sens,
                  Latent              => Total - Sens,
                  Sensible_Heat_Ratio => Sens / Total));
         end;
      end;
   end Coil_Loads;

   function Humidify_Steam
     (M, T_In, W_In, Steam_Flow, Steam_Enthalpy, Pressure : Real)
      return State_Result
   is
      C : constant Value :=
        First
          ([Check_Flow (M, "m"),
            Check_Finite (T_In, "t_in"),
            Check_Ratio (W_In, "w_in"),
            Check_Ratio (Steam_Flow, "steam_flow"),
            Check_Finite (Steam_Enthalpy, "steam_enthalpy"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return To_State (C);
      end if;
      declare
         H_In : constant Value := Of_Ip (Ip.Moist_Air_Enthalpy (T_In, W_In));
      begin
         if not H_In.Ok then
            return To_State (H_In);
         end if;
         declare
            W_Out : constant Real := W_In + Steam_Flow / M;
            H_Out : constant Real :=
              H_In.Data + (Steam_Flow / M) * Steam_Enthalpy;
            T_Out : constant Value :=
              Of_Ip (Ip.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H_Out, W_Out));
         begin
            if not T_Out.Ok then
               return To_State (T_Out);
            end if;
            return State_Of (T_Out.Data, W_Out, Pressure);
         end;
      end;
   end Humidify_Steam;

   function Humidify_Adiabatic
     (T_In, W_In, Effectiveness, Pressure : Real) return State_Result
   is
      C : constant Value :=
        First
          ([Check_Finite (T_In, "t_in"),
            Check_Ratio (W_In, "w_in"),
            Check_Unit (Effectiveness, "effectiveness"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return To_State (C);
      end if;
      declare
         Wb : constant Value :=
           Of_Ip (Ip.T_Wet_Bulb_From_Hum_Ratio (T_In, W_In, Pressure));
      begin
         if not Wb.Ok then
            return To_State (Wb);
         end if;
         declare
            T_Wb  : constant Real := Real'Min (Wb.Data, T_In);
            T_Out : constant Real :=
              Real'Max (T_In - Effectiveness * (T_In - T_Wb), T_Wb);
            W_Out : constant Value :=
              Of_Ip (Ip.Hum_Ratio_From_T_Wet_Bulb (T_Out, T_Wb, Pressure));
         begin
            if not W_Out.Ok then
               return To_State (W_Out);
            end if;
            return State_Of (T_Out, W_Out.Data, Pressure);
         end;
      end;
   end Humidify_Adiabatic;

   function Coil_Bypass
     (T_In, W_In, T_Apparatus_Dew_Point, Bypass_Factor, Pressure : Real)
      return State_Result
   is
      C : constant Value :=
        First
          ([Check_Finite (T_In, "t_in"),
            Check_Ratio (W_In, "w_in"),
            Check_Finite (T_Apparatus_Dew_Point, "t_apparatus_dew_point"),
            Check_Unit (Bypass_Factor, "bypass_factor"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return To_State (C);
      end if;
      declare
         W_Adp : constant Value :=
           Of_Ip (Ip.Sat_Hum_Ratio (T_Apparatus_Dew_Point, Pressure));
      begin
         if not W_Adp.Ok then
            return To_State (W_Adp);
         end if;
         declare
            M : constant Mix_Result :=
              Mix_Core
                (Bypass_Factor,
                 T_In,
                 W_In,
                 1.0 - Bypass_Factor,
                 T_Apparatus_Dew_Point,
                 W_Adp.Data,
                 Pressure);
         begin
            if not M.Ok then
               return (Ok => False, Failure => M.Failure);
            end if;
            return
              (Ok   => True,
               Data =>
                 (T_Dry_Bulb => M.Data.T_Dry_Bulb,
                  Hum_Ratio  => M.Data.Hum_Ratio,
                  Enthalpy   => M.Data.Enthalpy,
                  Rel_Hum    => M.Data.Rel_Hum));
         end;
      end;
   end Coil_Bypass;

   function Bypass_Factor_Of (H_In, H_Out, H_Adp : Real) return Value is
      C : constant Value :=
        First
          ([Check_Finite (H_In, "h_in"),
            Check_Finite (H_Out, "h_out"),
            Check_Finite (H_Adp, "h_adp")]);
   begin
      if not C.Ok then
         return C;
      elsif H_In = H_Adp then
         return Fail (Inconsistent_Inputs, "h_adp");
      end if;
      return Good ((H_Out - H_Adp) / (H_In - H_Adp));
   end Bypass_Factor_Of;

   function Dry_Air_Mass_Flow (Volume_Flow, T, W, Pressure : Real) return Value
   is
      C : constant Value :=
        First
          ([Check_Flow (Volume_Flow, "volume_flow"),
            Check_Finite (T, "t"),
            Check_Ratio (W, "w"),
            Check_Pressure (Pressure)]);
   begin
      if not C.Ok then
         return C;
      end if;
      declare
         V : constant Value := Of_Ip (Ip.Moist_Air_Volume (T, W, Pressure));
      begin
         return (if V.Ok then Good (Volume_Flow / V.Data) else V);
      end;
   end Dry_Air_Mass_Flow;

end Ricemath_Psychro.Process;
