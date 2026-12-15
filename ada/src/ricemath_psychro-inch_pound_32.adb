with Ricemath_Psychro.Inch_Pound;

package body Ricemath_Psychro.Inch_Pound_32 is
   package Wide is new Inch_Pound (Long_Float);
   function Widen (X : Real) return Long_Float
   is (Long_Float (X));
   function Round (X : Long_Float) return Real
   is (Real (X));
   function Narrow (V : Wide.Value) return Value
   is (if V.Ok then (True, Round (V.Data)) else (False, V.Failure));
   function Narrow (V : Wide.State_Result) return State_Result
   is (if V.Ok
       then
         (True,
          (Hum_Ratio            => Round (V.Value.Hum_Ratio),
           T_Wet_Bulb           => Round (V.Value.T_Wet_Bulb),
           T_Dew_Point          => Round (V.Value.T_Dew_Point),
           Rel_Hum              => Round (V.Value.Rel_Hum),
           Vap_Pres             => Round (V.Value.Vap_Pres),
           Moist_Air_Enthalpy   => Round (V.Value.Moist_Air_Enthalpy),
           Moist_Air_Volume     => Round (V.Value.Moist_Air_Volume),
           Degree_Of_Saturation => Round (V.Value.Degree_Of_Saturation)))
       else (False, V.Failure));
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result
   is (Narrow (Wide.Calc_From_Rel_Hum (Widen (Dry), Widen (Rh), Widen (P))));
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Dew_Point (Widen (Dry), Widen (Dew), Widen (P))));
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Wet_Bulb (Widen (Dry), Widen (Wet), Widen (P))));
   function Degree_Of_Saturation (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.Degree_Of_Saturation (Widen (Dry), Widen (Hum), Widen (P))));
   function Dry_Air_Density (Dry, P : Real) return Value
   is (Narrow (Wide.Dry_Air_Density (Widen (Dry), Widen (P))));
   function Dry_Air_Enthalpy (Dry : Real) return Value
   is (Narrow (Wide.Dry_Air_Enthalpy (Widen (Dry))));
   function Dry_Air_Volume (Dry, P : Real) return Value
   is (Narrow (Wide.Dry_Air_Volume (Widen (Dry), Widen (P))));
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb (H, Dry : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
            (Widen (H), Widen (Dry))));
   function Hum_Ratio_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Rel_Hum (Widen (Dry), Widen (Rh), Widen (P))));
   function Hum_Ratio_From_Specific_Hum (Q : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Specific_Hum (Widen (Q))));
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_T_Dew_Point (Widen (Dew), Widen (P))));
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_T_Wet_Bulb
            (Widen (Dry), Widen (Wet), Widen (P))));
   function Hum_Ratio_From_Vap_Pres (Pw, P : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Vap_Pres (Widen (Pw), Widen (P))));
   function Moist_Air_Density (Dry, Hum, P : Real) return Value
   is (Narrow (Wide.Moist_Air_Density (Widen (Dry), Widen (Hum), Widen (P))));
   function Moist_Air_Enthalpy (Dry, Hum : Real) return Value
   is (Narrow (Wide.Moist_Air_Enthalpy (Widen (Dry), Widen (Hum))));
   function Moist_Air_Volume (Dry, Hum, P : Real) return Value
   is (Narrow (Wide.Moist_Air_Volume (Widen (Dry), Widen (Hum), Widen (P))));
   function Rel_Hum_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_Hum_Ratio (Widen (Dry), Widen (Hum), Widen (P))));
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value
   is (Narrow (Wide.Rel_Hum_From_T_Dew_Point (Widen (Dry), Widen (Dew))));
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_T_Wet_Bulb (Widen (Dry), Widen (Wet), Widen (P))));
   function Rel_Hum_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Narrow (Wide.Rel_Hum_From_Vap_Pres (Widen (Dry), Widen (Pw))));
   function Sat_Air_Enthalpy (Dry, P : Real) return Value
   is (Narrow (Wide.Sat_Air_Enthalpy (Widen (Dry), Widen (P))));
   function Sat_Hum_Ratio (Dry, P : Real) return Value
   is (Narrow (Wide.Sat_Hum_Ratio (Widen (Dry), Widen (P))));
   function Sat_Vap_Pres (Dry : Real) return Value
   is (Narrow (Wide.Sat_Vap_Pres (Widen (Dry))));
   function Sea_Level_Pressure (Station, Z, Dry : Real) return Value
   is (Narrow
         (Wide.Sea_Level_Pressure (Widen (Station), Widen (Z), Widen (Dry))));
   function Specific_Hum_From_Hum_Ratio (Hum : Real) return Value
   is (Narrow (Wide.Specific_Hum_From_Hum_Ratio (Widen (Hum))));
   function Standard_Atm_Pressure (Z : Real) return Value
   is (Narrow (Wide.Standard_Atm_Pressure (Widen (Z))));
   function Standard_Atm_Temperature (Z : Real) return Value
   is (Narrow (Wide.Standard_Atm_Temperature (Widen (Z))));
   function Station_Pressure (Sea, Z, Dry : Real) return Value
   is (Narrow (Wide.Station_Pressure (Widen (Sea), Widen (Z), Widen (Dry))));
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_Hum_Ratio
            (Widen (Dry), Widen (Hum), Widen (P))));
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Narrow (Wide.T_Dew_Point_From_Rel_Hum (Widen (Dry), Widen (Rh))));
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_T_Wet_Bulb
            (Widen (Dry), Widen (Wet), Widen (P))));
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Narrow (Wide.T_Dew_Point_From_Vap_Pres (Widen (Dry), Widen (Pw))));
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio (H, Hum : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
            (Widen (H), Widen (Hum))));
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
            (Widen (V), Widen (Hum), Widen (P))));
   function T_Fahrenheit_From_T_Rankine (Rankine : Real) return Value
   is (Narrow (Wide.T_Fahrenheit_From_T_Rankine (Widen (Rankine))));
   function T_Rankine_From_T_Fahrenheit (Fahrenheit : Real) return Value
   is (Narrow (Wide.T_Rankine_From_T_Fahrenheit (Widen (Fahrenheit))));
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_Hum_Ratio
            (Widen (Dry), Widen (Hum), Widen (P))));
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_Rel_Hum (Widen (Dry), Widen (Rh), Widen (P))));
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_T_Dew_Point
            (Widen (Dry), Widen (Dew), Widen (P))));
   function Vap_Pres_From_Hum_Ratio (Hum, P : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_Hum_Ratio (Widen (Hum), Widen (P))));
   function Vap_Pres_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_Rel_Hum (Widen (Dry), Widen (Rh))));
   function Vap_Pres_From_T_Dew_Point (Dew : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_T_Dew_Point (Widen (Dew))));
   function Vapor_Pressure_Deficit (Dry, Hum, P : Real) return Value
   is (Narrow
         (Wide.Vapor_Pressure_Deficit (Widen (Dry), Widen (Hum), Widen (P))));
end Ricemath_Psychro.Inch_Pound_32;
