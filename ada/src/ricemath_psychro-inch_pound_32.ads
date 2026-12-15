with Ricemath_Psychro.Inch_Pound;
--  IP32 widens inputs to binary64 and rounds completed outputs once.
--  IP below means the same named Inch_Pound function. Inputs widen to f64.
--  IP errors keep their kind, input name and text. State fields use IP units.

generic
   type Real is digits <>;
package Ricemath_Psychro.Inch_Pound_32 with SPARK_Mode => Off is
   --  Float arithmetic is outside the proofs.
   package Types is new Generic_Types (Real);
   subtype State_Result is Types.Result;
   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real;

         when False =>
            Failure : Error (Max_Name);
      end case;
   end record;
   package Wide is new Inch_Pound (Long_Float);
   subtype W is Long_Float; -- Widen inputs to binary64.
   subtype R is Real; -- Round completed outputs to the result type.
   function Narrow (V : Wide.Value) return Value
   is (if V.Ok then (True, R (V.Data)) else (False, V.Failure));
   function Narrow (V : Wide.State_Result) return State_Result
   is (if V.Ok
       then
         (True,
          (Hum_Ratio            => R (V.Value.Hum_Ratio),
           T_Wet_Bulb           => R (V.Value.T_Wet_Bulb),
           T_Dew_Point          => R (V.Value.T_Dew_Point),
           Rel_Hum              => R (V.Value.Rel_Hum),
           Vap_Pres             => R (V.Value.Vap_Pres),
           Moist_Air_Enthalpy   => R (V.Value.Moist_Air_Enthalpy),
           Moist_Air_Volume     => R (V.Value.Moist_Air_Volume),
           Degree_Of_Saturation => R (V.Value.Degree_Of_Saturation)))
       else (False, V.Failure));
   --  Each function below uses round(IP(widen(inputs))). Units follow each
   --  expression. IP is the same named Inch_Pound function, whose documented
   --  formula, checks, error kinds, input names and texts apply unchanged.
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result
   is (Narrow (Wide.Calc_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- IP state
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- IP state
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- IP state
   function Degree_Of_Saturation (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.Degree_Of_Saturation (W (Dry), W (Hum), W (P)))); -- fraction
   function Dry_Air_Density (Dry, P : Real) return Value
   is (Narrow (Wide.Dry_Air_Density (W (Dry), W (P)))); -- lb/ft3
   function Dry_Air_Enthalpy (Dry : Real) return Value
   is (Narrow (Wide.Dry_Air_Enthalpy (W (Dry)))); -- Btu/lb
   function Dry_Air_Volume (Dry, P : Real) return Value
   is (Narrow (Wide.Dry_Air_Volume (W (Dry), W (P)))); -- ft3/lb
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (H, Dry : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
            (W (H), W (Dry)))); -- lb/lb
   function Hum_Ratio_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- lb/lb
   function Hum_Ratio_From_Specific_Hum (Q : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Specific_Hum (W (Q)))); -- lb/lb
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_T_Dew_Point (W (Dew), W (P)))); -- lb/lb
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- lb/lb
   function Hum_Ratio_From_Vap_Pres (Pw, P : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Vap_Pres (W (Pw), W (P)))); -- lb/lb
   function Moist_Air_Density (Dry, Hum, P : Real) return Value
   is (Narrow (Wide.Moist_Air_Density (W (Dry), W (Hum), W (P)))); -- lb/ft3
   function Moist_Air_Enthalpy (Dry, Hum : Real) return Value
   is (Narrow (Wide.Moist_Air_Enthalpy (W (Dry), W (Hum)))); -- Btu/lb
   function Moist_Air_Volume (Dry, Hum, P : Real) return Value
   is (Narrow (Wide.Moist_Air_Volume (W (Dry), W (Hum), W (P)))); -- ft3/lb
   function Rel_Hum_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- fraction
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value
   is (Narrow (Wide.Rel_Hum_From_T_Dew_Point (W (Dry), W (Dew)))); -- fraction
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- fraction
   function Rel_Hum_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Narrow (Wide.Rel_Hum_From_Vap_Pres (W (Dry), W (Pw)))); -- fraction
   function Sat_Air_Enthalpy (Dry, P : Real) return Value
   is (Narrow (Wide.Sat_Air_Enthalpy (W (Dry), W (P)))); -- Btu/lb
   function Sat_Hum_Ratio (Dry, P : Real) return Value
   is (Narrow (Wide.Sat_Hum_Ratio (W (Dry), W (P)))); -- lb/lb
   function Sat_Vap_Pres (Dry : Real) return Value
   is (Narrow (Wide.Sat_Vap_Pres (W (Dry)))); -- psi
   function Sea_Level_Pressure (Station, Z, Dry : Real) return Value
   is (Narrow (Wide.Sea_Level_Pressure (W (Station), W (Z), W (Dry)))); -- psi
   function Specific_Hum_From_Hum_Ratio (Hum : Real) return Value
   is (Narrow (Wide.Specific_Hum_From_Hum_Ratio (W (Hum)))); -- lb/lb
   function Standard_Atm_Pressure (Z : Real) return Value
   is (Narrow (Wide.Standard_Atm_Pressure (W (Z)))); -- psi
   function Standard_Atm_Temperature (Z : Real) return Value
   is (Narrow (Wide.Standard_Atm_Temperature (W (Z)))); -- degF
   function Station_Pressure (Sea, Z, Dry : Real) return Value
   is (Narrow (Wide.Station_Pressure (W (Sea), W (Z), W (Dry)))); -- psi
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Narrow (Wide.T_Dew_Point_From_Rel_Hum (W (Dry), W (Rh)))); -- degF
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- degF
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Narrow (Wide.T_Dew_Point_From_Vap_Pres (W (Dry), W (Pw)))); -- degF
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H, Hum : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
            (W (H), W (Hum)))); -- degF
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
            (W (V), W (Hum), W (P)))); -- degF
   function T_Fahrenheit_From_T_Rankine (Rankine : Real) return Value
   is (Narrow (Wide.T_Fahrenheit_From_T_Rankine (W (Rankine)))); -- degF
   function T_Rankine_From_T_Fahrenheit (Fahrenheit : Real) return Value
   is (Narrow (Wide.T_Rankine_From_T_Fahrenheit (W (Fahrenheit)))); -- degR
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Narrow (Wide.T_Wet_Bulb_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- degF
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- degF
   function Vap_Pres_From_Hum_Ratio (Hum, P : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_Hum_Ratio (W (Hum), W (P)))); -- psi
   function Vap_Pres_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_Rel_Hum (W (Dry), W (Rh)))); -- psi
   function Vap_Pres_From_T_Dew_Point (Dew : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_T_Dew_Point (W (Dew)))); -- psi
   function Vapor_Pressure_Deficit (Dry, Hum, P : Real) return Value
   is (Narrow (Wide.Vapor_Pressure_Deficit (W (Dry), W (Hum), W (P)))); -- psi
end Ricemath_Psychro.Inch_Pound_32;
