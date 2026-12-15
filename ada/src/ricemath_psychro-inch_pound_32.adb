with Ricemath_Psychro.Inch_Pound;
package body Ricemath_Psychro.Inch_Pound_32 is
   package Wide is new Inch_Pound (Long_Float);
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
   function Calc_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_Rel_Hum
            (Long_Float (T_Dry_Bulb),
             Long_Float (Rel_Hum),
             Long_Float (Pressure))));
   function Calc_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Dew_Point
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Dew_Point),
             Long_Float (Pressure))));
   function Calc_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return State_Result
   is (Narrow
         (Wide.Calc_From_T_Wet_Bulb
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Wet_Bulb),
             Long_Float (Pressure))));
   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Degree_Of_Saturation
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function Dry_Air_Density (T_Dry_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Dry_Air_Density
            (Long_Float (T_Dry_Bulb), Long_Float (Pressure))));
   function Dry_Air_Enthalpy (T_Dry_Bulb : Real) return Value
   is (Narrow (Wide.Dry_Air_Enthalpy (Long_Float (T_Dry_Bulb))));
   function Dry_Air_Volume (T_Dry_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Dry_Air_Volume
            (Long_Float (T_Dry_Bulb), Long_Float (Pressure))));
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
            (Long_Float (Enthalpy), Long_Float (T_Dry_Bulb))));
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Rel_Hum
            (Long_Float (T_Dry_Bulb),
             Long_Float (Rel_Hum),
             Long_Float (Pressure))));
   function Hum_Ratio_From_Specific_Hum (Specific_Hum : Real) return Value
   is (Narrow (Wide.Hum_Ratio_From_Specific_Hum (Long_Float (Specific_Hum))));
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_T_Dew_Point
            (Long_Float (T_Dew_Point), Long_Float (Pressure))));
   function Hum_Ratio_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_T_Wet_Bulb
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Wet_Bulb),
             Long_Float (Pressure))));
   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value
   is (Narrow
         (Wide.Hum_Ratio_From_Vap_Pres
            (Long_Float (Vap_Pres), Long_Float (Pressure))));
   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Moist_Air_Density
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio : Real) return Value
   is (Narrow
         (Wide.Moist_Air_Enthalpy
            (Long_Float (T_Dry_Bulb), Long_Float (Hum_Ratio))));
   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Moist_Air_Volume
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_Hum_Ratio
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_T_Dew_Point
            (Long_Float (T_Dry_Bulb), Long_Float (T_Dew_Point))));
   function Rel_Hum_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_T_Wet_Bulb
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Wet_Bulb),
             Long_Float (Pressure))));
   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value
   is (Narrow
         (Wide.Rel_Hum_From_Vap_Pres
            (Long_Float (T_Dry_Bulb), Long_Float (Vap_Pres))));
   function Sat_Air_Enthalpy (T_Dry_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Sat_Air_Enthalpy
            (Long_Float (T_Dry_Bulb), Long_Float (Pressure))));
   function Sat_Hum_Ratio (T_Dry_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.Sat_Hum_Ratio
            (Long_Float (T_Dry_Bulb), Long_Float (Pressure))));
   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value
   is (Narrow (Wide.Sat_Vap_Pres (Long_Float (T_Dry_Bulb))));
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is (Narrow
         (Wide.Sea_Level_Pressure
            (Long_Float (Station_Pressure),
             Long_Float (Altitude),
             Long_Float (T_Dry_Bulb))));
   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value
   is (Narrow (Wide.Specific_Hum_From_Hum_Ratio (Long_Float (Hum_Ratio))));
   function Standard_Atm_Pressure (Altitude : Real) return Value
   is (Narrow (Wide.Standard_Atm_Pressure (Long_Float (Altitude))));
   function Standard_Atm_Temperature (Altitude : Real) return Value
   is (Narrow (Wide.Standard_Atm_Temperature (Long_Float (Altitude))));
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Real) return Value
   is (Narrow
         (Wide.Station_Pressure
            (Long_Float (Sea_Level_Pressure),
             Long_Float (Altitude),
             Long_Float (T_Dry_Bulb))));
   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_Hum_Ratio
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function T_Dew_Point_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_Rel_Hum
            (Long_Float (T_Dry_Bulb), Long_Float (Rel_Hum))));
   function T_Dew_Point_From_T_Wet_Bulb
     (T_Dry_Bulb, T_Wet_Bulb, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_T_Wet_Bulb
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Wet_Bulb),
             Long_Float (Pressure))));
   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Real) return Value
   is (Narrow
         (Wide.T_Dew_Point_From_Vap_Pres
            (Long_Float (T_Dry_Bulb), Long_Float (Vap_Pres))));
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
            (Long_Float (Enthalpy), Long_Float (Hum_Ratio))));
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (Volume, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
            (Long_Float (Volume),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function T_Fahrenheit_From_T_Rankine (T_Rankine : Real) return Value
   is (Narrow (Wide.T_Fahrenheit_From_T_Rankine (Long_Float (T_Rankine))));
   function T_Rankine_From_T_Fahrenheit (T_Fahrenheit : Real) return Value
   is (Narrow (Wide.T_Rankine_From_T_Fahrenheit (Long_Float (T_Fahrenheit))));
   function T_Wet_Bulb_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_Hum_Ratio
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
   function T_Wet_Bulb_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_Rel_Hum
            (Long_Float (T_Dry_Bulb),
             Long_Float (Rel_Hum),
             Long_Float (Pressure))));
   function T_Wet_Bulb_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point, Pressure : Real) return Value
   is (Narrow
         (Wide.T_Wet_Bulb_From_T_Dew_Point
            (Long_Float (T_Dry_Bulb),
             Long_Float (T_Dew_Point),
             Long_Float (Pressure))));
   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Vap_Pres_From_Hum_Ratio
            (Long_Float (Hum_Ratio), Long_Float (Pressure))));
   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value
   is (Narrow
         (Wide.Vap_Pres_From_Rel_Hum
            (Long_Float (T_Dry_Bulb), Long_Float (Rel_Hum))));
   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value
   is (Narrow (Wide.Vap_Pres_From_T_Dew_Point (Long_Float (T_Dew_Point))));
   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value
   is (Narrow
         (Wide.Vapor_Pressure_Deficit
            (Long_Float (T_Dry_Bulb),
             Long_Float (Hum_Ratio),
             Long_Float (Pressure))));
end Ricemath_Psychro.Inch_Pound_32;
