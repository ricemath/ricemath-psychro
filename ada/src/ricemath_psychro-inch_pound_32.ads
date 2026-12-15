with Ricemath_Psychro.Inch_Pound;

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
   --  Narrow each successful result once. Preserve each error unchanged.
   function Round (V : Wide.Value) return Value;
   function Round (V : Wide.State_Result) return State_Result;
   --  Each function below uses round(IP(widen(inputs))). Units follow each
   --  expression. IP uses degF, psi, lb, ft and Btu. Each state has the eight
   --  fields of Generic_Types.Moist_Air in these units.
   --  IP is the same named Inch_Pound function, whose documented
   --  formula, checks, error kinds, input names and texts apply unchanged.
   --  Formula and errors: Inch_Pound.Calc_From_Rel_Hum.
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result
   is (Round (Wide.Calc_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- IP state
   --  Formula and errors: Inch_Pound.Calc_From_T_Dew_Point.
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result
   is (Round
         (Wide.Calc_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- IP state
   --  Formula and errors: Inch_Pound.Calc_From_T_Wet_Bulb.
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result
   is (Round
         (Wide.Calc_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- IP state
   --  Formula and errors: Inch_Pound.Degree_Of_Saturation.
   function Degree_Of_Saturation (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.Degree_Of_Saturation (W (Dry), W (Hum), W (P)))); -- fraction
   --  Formula and errors: Inch_Pound.Dry_Air_Density.
   function Dry_Air_Density (Dry, P : Real) return Value
   is (Round (Wide.Dry_Air_Density (W (Dry), W (P)))); -- lb/ft3
   --  Formula and errors: Inch_Pound.Dry_Air_Enthalpy.
   function Dry_Air_Enthalpy (Dry : Real) return Value
   is (Round (Wide.Dry_Air_Enthalpy (W (Dry)))); -- Btu/lb
   --  Formula and errors: Inch_Pound.Dry_Air_Volume.
   function Dry_Air_Volume (Dry, P : Real) return Value
   is (Round (Wide.Dry_Air_Volume (W (Dry), W (P)))); -- ft3/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb.
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (H, Dry : Real) return Value
   is (Round
         (Wide.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
            (W (H), W (Dry)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_Rel_Hum.
   function Hum_Ratio_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_Specific_Hum.
   function Hum_Ratio_From_Specific_Hum (Q : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Specific_Hum (W (Q)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_T_Dew_Point.
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_T_Dew_Point (W (Dew), W (P)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_T_Wet_Bulb.
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.Hum_Ratio_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Hum_Ratio_From_Vap_Pres.
   function Hum_Ratio_From_Vap_Pres (Pw, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Vap_Pres (W (Pw), W (P)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Moist_Air_Density.
   function Moist_Air_Density (Dry, Hum, P : Real) return Value
   is (Round (Wide.Moist_Air_Density (W (Dry), W (Hum), W (P)))); -- lb/ft3
   --  Formula and errors: Inch_Pound.Moist_Air_Enthalpy.
   function Moist_Air_Enthalpy (Dry, Hum : Real) return Value
   is (Round (Wide.Moist_Air_Enthalpy (W (Dry), W (Hum)))); -- Btu/lb
   --  Formula and errors: Inch_Pound.Moist_Air_Volume.
   function Moist_Air_Volume (Dry, Hum, P : Real) return Value
   is (Round (Wide.Moist_Air_Volume (W (Dry), W (Hum), W (P)))); -- ft3/lb
   --  Formula and errors: Inch_Pound.Rel_Hum_From_Hum_Ratio.
   function Rel_Hum_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.Rel_Hum_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- fraction
   --  Formula and errors: Inch_Pound.Rel_Hum_From_T_Dew_Point.
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value
   is (Round (Wide.Rel_Hum_From_T_Dew_Point (W (Dry), W (Dew)))); -- fraction
   --  Formula and errors: Inch_Pound.Rel_Hum_From_T_Wet_Bulb.
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.Rel_Hum_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- fraction
   --  Formula and errors: Inch_Pound.Rel_Hum_From_Vap_Pres.
   function Rel_Hum_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Round (Wide.Rel_Hum_From_Vap_Pres (W (Dry), W (Pw)))); -- fraction
   --  Formula and errors: Inch_Pound.Sat_Air_Enthalpy.
   function Sat_Air_Enthalpy (Dry, P : Real) return Value
   is (Round (Wide.Sat_Air_Enthalpy (W (Dry), W (P)))); -- Btu/lb
   --  Formula and errors: Inch_Pound.Sat_Hum_Ratio.
   function Sat_Hum_Ratio (Dry, P : Real) return Value
   is (Round (Wide.Sat_Hum_Ratio (W (Dry), W (P)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Sat_Vap_Pres.
   function Sat_Vap_Pres (Dry : Real) return Value
   is (Round (Wide.Sat_Vap_Pres (W (Dry)))); -- psi
   --  Formula and errors: Inch_Pound.Sea_Level_Pressure.
   function Sea_Level_Pressure (Station, Z, Dry : Real) return Value
   is (Round (Wide.Sea_Level_Pressure (W (Station), W (Z), W (Dry)))); -- psi
   --  Formula and errors: Inch_Pound.Specific_Hum_From_Hum_Ratio.
   function Specific_Hum_From_Hum_Ratio (Hum : Real) return Value
   is (Round (Wide.Specific_Hum_From_Hum_Ratio (W (Hum)))); -- lb/lb
   --  Formula and errors: Inch_Pound.Standard_Atm_Pressure.
   function Standard_Atm_Pressure (Z : Real) return Value
   is (Round (Wide.Standard_Atm_Pressure (W (Z)))); -- psi
   --  Formula and errors: Inch_Pound.Standard_Atm_Temperature.
   function Standard_Atm_Temperature (Z : Real) return Value
   is (Round (Wide.Standard_Atm_Temperature (W (Z)))); -- degF
   --  Formula and errors: Inch_Pound.Station_Pressure.
   function Station_Pressure (Sea, Z, Dry : Real) return Value
   is (Round (Wide.Station_Pressure (W (Sea), W (Z), W (Dry)))); -- psi
   --  Formula and errors: Inch_Pound.T_Dew_Point_From_Hum_Ratio.
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.T_Dew_Point_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.T_Dew_Point_From_Rel_Hum.
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Round (Wide.T_Dew_Point_From_Rel_Hum (W (Dry), W (Rh)))); -- degF
   --  Formula and errors: Inch_Pound.T_Dew_Point_From_T_Wet_Bulb.
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.T_Dew_Point_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.T_Dew_Point_From_Vap_Pres.
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Round (Wide.T_Dew_Point_From_Vap_Pres (W (Dry), W (Pw)))); -- degF
   --  Formula and errors: Inch_Pound.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio.
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H, Hum : Real) return Value
   is (Round
         (Wide.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
            (W (H), W (Hum)))); -- degF
   --  Formula and errors: Inch_Pound.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio.
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value
   is (Round
         (Wide.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
            (W (V), W (Hum), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.T_Fahrenheit_From_T_Rankine.
   function T_Fahrenheit_From_T_Rankine (Rankine : Real) return Value
   is (Round (Wide.T_Fahrenheit_From_T_Rankine (W (Rankine)))); -- degF
   --  Formula and errors: Inch_Pound.T_Rankine_From_T_Fahrenheit.
   function T_Rankine_From_T_Fahrenheit (Fahrenheit : Real) return Value
   is (Round (Wide.T_Rankine_From_T_Fahrenheit (W (Fahrenheit)))); -- degR
   --  Formula and errors: Inch_Pound.T_Wet_Bulb_From_Hum_Ratio.
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.T_Wet_Bulb_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.T_Wet_Bulb_From_Rel_Hum.
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Round (Wide.T_Wet_Bulb_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.T_Wet_Bulb_From_T_Dew_Point.
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value
   is (Round
         (Wide.T_Wet_Bulb_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- degF
   --  Formula and errors: Inch_Pound.Vap_Pres_From_Hum_Ratio.
   function Vap_Pres_From_Hum_Ratio (Hum, P : Real) return Value
   is (Round (Wide.Vap_Pres_From_Hum_Ratio (W (Hum), W (P)))); -- psi
   --  Formula and errors: Inch_Pound.Vap_Pres_From_Rel_Hum.
   function Vap_Pres_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Round (Wide.Vap_Pres_From_Rel_Hum (W (Dry), W (Rh)))); -- psi
   --  Formula and errors: Inch_Pound.Vap_Pres_From_T_Dew_Point.
   function Vap_Pres_From_T_Dew_Point (Dew : Real) return Value
   is (Round (Wide.Vap_Pres_From_T_Dew_Point (W (Dew)))); -- psi
   --  Formula and errors: Inch_Pound.Vapor_Pressure_Deficit.
   function Vapor_Pressure_Deficit (Dry, Hum, P : Real) return Value
   is (Round (Wide.Vapor_Pressure_Deficit (W (Dry), W (Hum), W (P)))); -- psi
end Ricemath_Psychro.Inch_Pound_32;
