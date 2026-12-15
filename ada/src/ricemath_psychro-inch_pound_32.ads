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
   function Calc_From_Rel_Hum
     (Dry, Rh, P : Real)
      return State_Result; -- IP state; round(IP); IP errors.
   function Calc_From_T_Dew_Point
     (Dry, Dew, P : Real)
      return State_Result; -- IP state; round(IP); IP errors.
   function Calc_From_T_Wet_Bulb
     (Dry, Wet, P : Real)
      return State_Result; -- IP state; round(IP); IP errors.
   function Degree_Of_Saturation
     (Dry, Hum, P : Real) return Value; -- fraction; round(IP); IP errors.
   function Dry_Air_Density
     (Dry, P : Real) return Value; -- lb/ft3; round(IP); IP errors.
   function Dry_Air_Enthalpy
     (Dry : Real) return Value; -- Btu/lb; round(IP); IP errors.
   function Dry_Air_Volume
     (Dry, P : Real) return Value; -- ft3/lb; round(IP); IP errors.
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (H, Dry : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Hum_Ratio_From_Rel_Hum
     (Dry, Rh, P : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Hum_Ratio_From_Specific_Hum
     (Q : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Hum_Ratio_From_T_Dew_Point
     (Dew, P : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Hum_Ratio_From_T_Wet_Bulb
     (Dry, Wet, P : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Hum_Ratio_From_Vap_Pres
     (Pw, P : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Moist_Air_Density
     (Dry, Hum, P : Real) return Value; -- lb/ft3; round(IP); IP errors.
   function Moist_Air_Enthalpy
     (Dry, Hum : Real) return Value; -- Btu/lb; round(IP); IP errors.
   function Moist_Air_Volume
     (Dry, Hum, P : Real) return Value; -- ft3/lb; round(IP); IP errors.
   function Rel_Hum_From_Hum_Ratio
     (Dry, Hum, P : Real) return Value; -- fraction; round(IP); IP errors.
   function Rel_Hum_From_T_Dew_Point
     (Dry, Dew : Real) return Value; -- fraction; round(IP); IP errors.
   function Rel_Hum_From_T_Wet_Bulb
     (Dry, Wet, P : Real) return Value; -- fraction; round(IP); IP errors.
   function Rel_Hum_From_Vap_Pres
     (Dry, Pw : Real) return Value; -- fraction; round(IP); IP errors.
   function Sat_Air_Enthalpy
     (Dry, P : Real) return Value; -- Btu/lb; round(IP); IP errors.
   function Sat_Hum_Ratio
     (Dry, P : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Sat_Vap_Pres
     (Dry : Real) return Value; -- psi; round(IP); IP errors.
   function Sea_Level_Pressure
     (Station, Z, Dry : Real) return Value; -- psi; round(IP); IP errors.
   function Specific_Hum_From_Hum_Ratio
     (Hum : Real) return Value; -- lb/lb; round(IP); IP errors.
   function Standard_Atm_Pressure
     (Z : Real) return Value; -- psi; round(IP); IP errors.
   function Standard_Atm_Temperature
     (Z : Real) return Value; -- degF; round(IP); IP errors.
   function Station_Pressure
     (Sea, Z, Dry : Real) return Value; -- psi; round(IP); IP errors.
   function T_Dew_Point_From_Hum_Ratio
     (Dry, Hum, P : Real) return Value; -- degF; round(IP); IP errors.
   function T_Dew_Point_From_Rel_Hum
     (Dry, Rh : Real) return Value; -- degF; round(IP); IP errors.
   function T_Dew_Point_From_T_Wet_Bulb
     (Dry, Wet, P : Real) return Value; -- degF; round(IP); IP errors.
   function T_Dew_Point_From_Vap_Pres
     (Dry, Pw : Real) return Value; -- degF; round(IP); IP errors.
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (H, Hum : Real) return Value; -- degF; round(IP); IP errors.
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value; -- degF; round(IP); IP errors.
   function T_Fahrenheit_From_T_Rankine
     (Rankine : Real) return Value; -- degF; round(IP); IP errors.
   function T_Rankine_From_T_Fahrenheit
     (Fahrenheit : Real) return Value; -- degR; round(IP); IP errors.
   function T_Wet_Bulb_From_Hum_Ratio
     (Dry, Hum, P : Real) return Value; -- degF; round(IP); IP errors.
   function T_Wet_Bulb_From_Rel_Hum
     (Dry, Rh, P : Real) return Value; -- degF; round(IP); IP errors.
   function T_Wet_Bulb_From_T_Dew_Point
     (Dry, Dew, P : Real) return Value; -- degF; round(IP); IP errors.
   function Vap_Pres_From_Hum_Ratio
     (Hum, P : Real) return Value; -- psi; round(IP); IP errors.
   function Vap_Pres_From_Rel_Hum
     (Dry, Rh : Real) return Value; -- psi; round(IP); IP errors.
   function Vap_Pres_From_T_Dew_Point
     (Dew : Real) return Value; -- psi; round(IP); IP errors.
   function Vapor_Pressure_Deficit
     (Dry, Hum, P : Real) return Value; -- psi; round(IP); IP errors.
end Ricemath_Psychro.Inch_Pound_32;
