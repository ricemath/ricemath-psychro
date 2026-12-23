with Interfaces.C;
with Ricemath_Psychro.Uncertainty;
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
   function Round (V : Wide.Value) return Value;
   function Round (V : Wide.State_Result) return State_Result;
   --  Formula: round(IP(widen(inputs))); units follow each expression.
   --  IP is the same named Inch_Pound function, with unchanged checks and errors.
   --  States use Generic_Types.Moist_Air fields in degF, psi, lb, ft and Btu.
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result
   is (Round (Wide.Calc_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- IP state
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result
   is (Round
         (Wide.Calc_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- IP state
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result
   is (Round
         (Wide.Calc_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- IP state
   function Degree_Of_Saturation (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.Degree_Of_Saturation (W (Dry), W (Hum), W (P)))); -- fraction
   function Dry_Air_Density (Dry, P : Real) return Value
   is (Round (Wide.Dry_Air_Density (W (Dry), W (P)))); -- lb/ft3
   function Dry_Air_Enthalpy (Dry : Real) return Value
   is (Round (Wide.Dry_Air_Enthalpy (W (Dry)))); -- Btu/lb
   function Dry_Air_Volume (Dry, P : Real) return Value
   is (Round (Wide.Dry_Air_Volume (W (Dry), W (P)))); -- ft3/lb
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (H, Dry : Real) return Value
   is (Round
         (Wide.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
            (W (H), W (Dry)))); -- lb/lb
   function Hum_Ratio_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- lb/lb
   function Hum_Ratio_From_Specific_Hum (Q : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Specific_Hum (W (Q)))); -- lb/lb
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_T_Dew_Point (W (Dew), W (P)))); -- lb/lb
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.Hum_Ratio_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- lb/lb
   function Hum_Ratio_From_Vap_Pres (Pw, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Vap_Pres (W (Pw), W (P)))); -- lb/lb
   function Moist_Air_Density (Dry, Hum, P : Real) return Value
   is (Round (Wide.Moist_Air_Density (W (Dry), W (Hum), W (P)))); -- lb/ft3
   function Moist_Air_Enthalpy (Dry, Hum : Real) return Value
   is (Round (Wide.Moist_Air_Enthalpy (W (Dry), W (Hum)))); -- Btu/lb
   function Moist_Air_Volume (Dry, Hum, P : Real) return Value
   is (Round (Wide.Moist_Air_Volume (W (Dry), W (Hum), W (P)))); -- ft3/lb
   function Rel_Hum_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.Rel_Hum_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- fraction
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value
   is (Round (Wide.Rel_Hum_From_T_Dew_Point (W (Dry), W (Dew)))); -- fraction
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.Rel_Hum_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- fraction
   function Rel_Hum_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Round (Wide.Rel_Hum_From_Vap_Pres (W (Dry), W (Pw)))); -- fraction
   function Sat_Air_Enthalpy (Dry, P : Real) return Value
   is (Round (Wide.Sat_Air_Enthalpy (W (Dry), W (P)))); -- Btu/lb
   function Sat_Hum_Ratio (Dry, P : Real) return Value
   is (Round (Wide.Sat_Hum_Ratio (W (Dry), W (P)))); -- lb/lb
   function Sat_Vap_Pres (Dry : Real) return Value
   is (Round (Wide.Sat_Vap_Pres (W (Dry)))); -- psi
   function Sea_Level_Pressure (Station, Z, Dry : Real) return Value
   is (Round (Wide.Sea_Level_Pressure (W (Station), W (Z), W (Dry)))); -- psi
   function Specific_Hum_From_Hum_Ratio (Hum : Real) return Value
   is (Round (Wide.Specific_Hum_From_Hum_Ratio (W (Hum)))); -- lb/lb
   function Standard_Atm_Pressure (Z : Real) return Value
   is (Round (Wide.Standard_Atm_Pressure (W (Z)))); -- psi
   function Standard_Atm_Temperature (Z : Real) return Value
   is (Round (Wide.Standard_Atm_Temperature (W (Z)))); -- degF
   function Station_Pressure (Sea, Z, Dry : Real) return Value
   is (Round (Wide.Station_Pressure (W (Sea), W (Z), W (Dry)))); -- psi
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.T_Dew_Point_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Round (Wide.T_Dew_Point_From_Rel_Hum (W (Dry), W (Rh)))); -- degF
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Round
         (Wide.T_Dew_Point_From_T_Wet_Bulb (W (Dry), W (Wet), W (P)))); -- degF
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Round (Wide.T_Dew_Point_From_Vap_Pres (W (Dry), W (Pw)))); -- degF
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H, Hum : Real) return Value
   is (Round
         (Wide.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
            (W (H), W (Hum)))); -- degF
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value
   is (Round
         (Wide.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
            (W (V), W (Hum), W (P)))); -- degF
   function T_Fahrenheit_From_T_Rankine (Rankine : Real) return Value
   is (Round (Wide.T_Fahrenheit_From_T_Rankine (W (Rankine)))); -- degF
   function T_Rankine_From_T_Fahrenheit (Fahrenheit : Real) return Value
   is (Round (Wide.T_Rankine_From_T_Fahrenheit (W (Fahrenheit)))); -- degR
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.T_Wet_Bulb_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- degF
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Round (Wide.T_Wet_Bulb_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- degF
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value
   is (Round
         (Wide.T_Wet_Bulb_From_T_Dew_Point (W (Dry), W (Dew), W (P)))); -- degF
   function Vap_Pres_From_Hum_Ratio (Hum, P : Real) return Value
   is (Round (Wide.Vap_Pres_From_Hum_Ratio (W (Hum), W (P)))); -- psi
   function Vap_Pres_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Round (Wide.Vap_Pres_From_Rel_Hum (W (Dry), W (Rh)))); -- psi
   function Vap_Pres_From_T_Dew_Point (Dew : Real) return Value
   is (Round (Wide.Vap_Pres_From_T_Dew_Point (W (Dew)))); -- psi
   function Vapor_Pressure_Deficit (Dry, Hum, P : Real) return Value
   is (Round (Wide.Vapor_Pressure_Deficit (W (Dry), W (Hum), W (P)))); -- psi
   --  BEGIN GENERATED UNCERTAINTY
   package U is new Uncertainty (Real, Interfaces.C.C_float, Ip);
   subtype Measured is U.Measured;
   subtype Measured_Result is U.Result;
   subtype Correlation is U.Correlation;
   function Image (Output : Measured_Result) return String renames U.Image;
   type Measured_State is record
      Hum_Ratio            : Measured_Result;
      T_Wet_Bulb           : Measured_Result;
      T_Dew_Point          : Measured_Result;
      Rel_Hum              : Measured_Result;
      Vap_Pres             : Measured_Result;
      Moist_Air_Enthalpy   : Measured_Result;
      Moist_Air_Volume     : Measured_Result;
      Degree_Of_Saturation : Measured_Result;
   end record;
   function Calc_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_State;
   function Calc_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Measured;
      Links                             : Correlation := U.Independent)
      return Measured_State;
   function Calc_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_State;
   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function Dry_Air_Density
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Dry_Air_Enthalpy
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Dry_Air_Volume
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_Specific_Hum
     (Specific_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_Vap_Pres
     (Vap_Pres, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function Moist_Air_Enthalpy
     (T_Dry_Bulb, Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Sat_Air_Enthalpy
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Sat_Hum_Ratio
     (T_Dry_Bulb, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Sat_Vap_Pres
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Measured;
      Links                                  : Correlation := U.Independent)
      return Measured_Result;
   function Specific_Hum_From_Hum_Ratio
     (Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Standard_Atm_Pressure
     (Altitude : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Standard_Atm_Temperature
     (Altitude : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Measured;
      Links                                    : Correlation := U.Independent)
      return Measured_Result;
   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function T_Dew_Point_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function T_Dew_Point_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Measured;
      Links                            : Correlation := U.Independent)
      return Measured_Result;
   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (Volume, Hum_Ratio, Pressure : Measured;
      Links                       : Correlation := U.Independent)
      return Measured_Result;
   function T_Fahrenheit_From_T_Rankine
     (T_Rankine : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function T_Rankine_From_T_Fahrenheit
     (T_Fahrenheit : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function T_Wet_Bulb_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function T_Wet_Bulb_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_Result;
   function T_Wet_Bulb_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Measured;
      Links                             : Correlation := U.Independent)
      return Measured_Result;
   function Vap_Pres_From_Hum_Ratio
     (Hum_Ratio, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Vap_Pres_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Vap_Pres_From_T_Dew_Point
     (T_Dew_Point : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   --  END GENERATED UNCERTAINTY
end Ricemath_Psychro.Inch_Pound_32;
