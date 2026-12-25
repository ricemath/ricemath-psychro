with Ricemath_Psychro.Inch_Pound;
--  Air-conditioning processes in IP units (degF, psi, lb/s, Btu/lb). Port of
--  process::ip in src/process.rs. Every balance is per mass flow of dry air.
--  Each function returns a result record that holds a value or an Error,
--  never an exception. Float arithmetic is outside the proofs.
--  Not offered: the SI forms (the Ada SI package has no enthalpy, wet-bulb
--  or volume functions). The _u forms are in Ricemath_Psychro.Comfort_Uncertain.

generic
   type Real is digits <>;
package Ricemath_Psychro.Process with SPARK_Mode => Off is

   package Ip is new Ricemath_Psychro.Inch_Pound (Real);

   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real := 0.0;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   type Mix is record
      Dry_Air_Flow : Real := 0.0;
      T_Dry_Bulb   : Real := 0.0;
      Hum_Ratio    : Real := 0.0;
      Enthalpy     : Real := 0.0;
      Rel_Hum      : Real := 0.0;
      Fog          : Boolean := False;
   end record;

   type Mix_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Mix;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   type State is record
      T_Dry_Bulb : Real := 0.0;
      Hum_Ratio  : Real := 0.0;
      Enthalpy   : Real := 0.0;
      Rel_Hum    : Real := 0.0;
   end record;

   type State_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : State;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   type Coil is record
      Condensate_Flow     : Real := 0.0;
      Total               : Real := 0.0;
      Sensible            : Real := 0.0;
      Latent              : Real := 0.0;
      Sensible_Heat_Ratio : Real := 0.0;
   end record;

   type Coil_Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Coil;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   --  Mix_Streams: two streams (flow of dry air lb/s, degF, humidity ratio)
   --  at one pressure in psi. Fog is True when the mixture is over
   --  saturation. Errors: non_finite, out_of_range (flow of 0 or below,
   --  humidity ratio below 0, pressure of 0 or below).
   function Mix_Streams
     (M1, T1, W1, M2, T2, W2, Pressure : Real) return Mix_Result;
   --  Share of stream 1 that mixes to a target temperature. Errors:
   --  non_finite, out_of_range (t_target outside the streams),
   --  inconsistent_inputs (t2 equal to t1), no_convergence.
   function Mix_Fraction_For_Temperature
     (T1, W1, T2, W2, T_Target, Pressure : Real) return Value;
   --  Share of stream 1 that mixes to a target humidity ratio. Errors:
   --  non_finite, out_of_range (w_target outside), inconsistent_inputs.
   function Mix_Fraction_For_Humidity (W1, W2, W_Target : Real) return Value;
   --  M (h(t_out, w) - h(t_in, w)), Btu/s. Errors: non_finite, out_of_range.
   function Sensible_Heat (M, T_In, T_Out, W, Pressure : Real) return Value;
   --  Loads of a cooling coil. Errors: non_finite, out_of_range,
   --  inconsistent_inputs (w_out above w_in, or a total load of 0).
   function Coil_Loads
     (M, T_In, W_In, T_Out, W_Out, T_Condensate : Real) return Coil_Result;
   function Humidify_Steam
     (M, T_In, W_In, Steam_Flow, Steam_Enthalpy, Pressure : Real)
      return State_Result;
   --  Effectiveness is a fraction (0 to 1).
   function Humidify_Adiabatic
     (T_In, W_In, Effectiveness, Pressure : Real) return State_Result;
   --  Bypass_Factor is a fraction (0 to 1).
   function Coil_Bypass
     (T_In, W_In, T_Apparatus_Dew_Point, Bypass_Factor, Pressure : Real)
      return State_Result;
   --  (h_out - h_adp) / (h_in - h_adp). Errors: non_finite,
   --  inconsistent_inputs (h_in equals h_adp).
   function Bypass_Factor_Of (H_In, H_Out, H_Adp : Real) return Value;
   --  Volume flow of moist air to mass flow of dry air.
   function Dry_Air_Mass_Flow
     (Volume_Flow, T, W, Pressure : Real) return Value;

end Ricemath_Psychro.Process;
