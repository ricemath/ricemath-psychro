with Ricemath_Psychro.Inch_Pound;
--  IP32 widens inputs to binary64 and rounds completed outputs once.
--  Units: degF, psi, lb/lb, Btu/lb and ft3/lb. Errors match Inch_Pound.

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
   --  IP state: round (Inch_Pound.Calc_From_Rel_Hum); same input errors.
   function Calc_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return State_Result;
   --  IP state: round (Inch_Pound.Calc_From_T_Dew_Point); same input errors.
   function Calc_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return State_Result;
   --  IP state: round (Inch_Pound.Calc_From_T_Wet_Bulb); same input errors.
   function Calc_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return State_Result;
   --  fraction: round (Inch_Pound.Degree_Of_Saturation); same input errors.
   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  lb/ft3: round (Inch_Pound.Dry_Air_Density); same input errors.
   function Dry_Air_Density (T_Dry_Bulb, Pressure : Real) return Value;
   --  Btu/lb: round (Inch_Pound.Dry_Air_Enthalpy); same input errors.
   function Dry_Air_Enthalpy (T_Dry_Bulb : Real) return Value;
   --  ft3/lb: round (Inch_Pound.Dry_Air_Volume); same input errors.
   function Dry_Air_Volume (T_Dry_Bulb, Pressure : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb); same input errors.
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_Rel_Hum); same input errors.
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_Specific_Hum); same input errors.
   function Hum_Ratio_From_Specific_Hum (Specific_Hum : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_T_Dew_Point); same input errors.
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_T_Wet_Bulb); same input errors.
   function Hum_Ratio_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value;
   --  lb/lb: round (Inch_Pound.Hum_Ratio_From_Vap_Pres); same input errors.
   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value;
   --  lb/ft3: round (Inch_Pound.Moist_Air_Density); same input errors.
   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  Btu/lb: round (Inch_Pound.Moist_Air_Enthalpy); same input errors.
   function Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio : Real) return Value;
   --  ft3/lb: round (Inch_Pound.Moist_Air_Volume); same input errors.
   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  fraction: round (Inch_Pound.Rel_Hum_From_Hum_Ratio); same input errors.
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  fraction: round (Inch_Pound.Rel_Hum_From_T_Dew_Point); same input errors.
   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Real) return Value;
   --  fraction: round (Inch_Pound.Rel_Hum_From_T_Wet_Bulb); same input errors.
   function Rel_Hum_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value;
   --  fraction: round (Inch_Pound.Rel_Hum_From_Vap_Pres); same input errors.
   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value;
   --  Btu/lb: round (Inch_Pound.Sat_Air_Enthalpy); same input errors.
   function Sat_Air_Enthalpy (T_Dry_Bulb, Pressure : Real) return Value;
   --  lb/lb: round (Inch_Pound.Sat_Hum_Ratio); same input errors.
   function Sat_Hum_Ratio (T_Dry_Bulb, Pressure : Real) return Value;
   --  psi: round (Inch_Pound.Sat_Vap_Pres); same input errors.
   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value;
   --  psi: round (Inch_Pound.Sea_Level_Pressure); same input errors.
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Real) return Value;
   --  lb/lb: round (Inch_Pound.Specific_Hum_From_Hum_Ratio); same input errors.
   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value;
   --  psi: round (Inch_Pound.Standard_Atm_Pressure); same input errors.
   function Standard_Atm_Pressure (Altitude : Real) return Value;
   --  fraction: round (Inch_Pound.Standard_Atm_Temperature); same input errors.
   function Standard_Atm_Temperature (Altitude : Real) return Value;
   --  psi: round (Inch_Pound.Station_Pressure); same input errors.
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Real) return Value;
   --  degF: round (Inch_Pound.T_Dew_Point_From_Hum_Ratio); same input errors.
   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  degF: round (Inch_Pound.T_Dew_Point_From_Rel_Hum); same input errors.
   function T_Dew_Point_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value;
   --  degF: round (Inch_Pound.T_Dew_Point_From_T_Wet_Bulb); same input errors.
   function T_Dew_Point_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value;
   --  degF: round (Inch_Pound.T_Dew_Point_From_Vap_Pres); same input errors.
   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Real) return Value;
   --  degF: round (Inch_Pound.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio); same input errors.
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Real) return Value;
   --  degF: round (Inch_Pound.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio); same input errors.
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (Volume, Hum_Ratio, Pressure : Real) return Value;
   --  degF: round (Inch_Pound.T_Fahrenheit_From_T_Rankine); same input errors.
   function T_Fahrenheit_From_T_Rankine (T_Rankine : Real) return Value;
   --  degF: round (Inch_Pound.T_Rankine_From_T_Fahrenheit); same input errors.
   function T_Rankine_From_T_Fahrenheit (T_Fahrenheit : Real) return Value;
   --  degF: round (Inch_Pound.T_Wet_Bulb_From_Hum_Ratio); same input errors.
   function T_Wet_Bulb_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
   --  degF: round (Inch_Pound.T_Wet_Bulb_From_Rel_Hum); same input errors.
   function T_Wet_Bulb_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value;
   --  degF: round (Inch_Pound.T_Wet_Bulb_From_T_Dew_Point); same input errors.
   function T_Wet_Bulb_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return Value;
   --  psi: round (Inch_Pound.Vap_Pres_From_Hum_Ratio); same input errors.
   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value;
   --  psi: round (Inch_Pound.Vap_Pres_From_Rel_Hum); same input errors.
   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value;
   --  psi: round (Inch_Pound.Vap_Pres_From_T_Dew_Point); same input errors.
   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value;
   --  psi: round (Inch_Pound.Vapor_Pressure_Deficit); same input errors.
   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;
end Ricemath_Psychro.Inch_Pound_32;
