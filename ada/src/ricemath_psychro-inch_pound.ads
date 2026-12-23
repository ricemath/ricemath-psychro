with Interfaces.C;
with Ricemath_Psychro.Uncertainty;
--  The IP functions: degF, psi, lb, ft, Btu. Port of src/ip.rs and of the part
--  of src/system.rs that it calls. Each function returns a Value: a number or
--  an Error, never an exception. Float arithmetic is outside the proofs.

generic
   type Real is digits <>;
package Ricemath_Psychro.Inch_Pound with SPARK_Mode => Off is

   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real := 0.0;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   --  Sat_Vap_Pres: saturation pressure of water vapour, psi. Input
   --  T_Dry_Bulb in degF. Errors: non_finite, out_of_range (t_dry_bulb
   --  outside -148 .. 392).
   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value;

   --  Vap_Pres_From_Rel_Hum: Rel_Hum * Pws, psi. Errors: non_finite,
   --  out_of_range (rel_hum outside 0 .. 1, t_dry_bulb).
   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value;

   --  Rel_Hum_From_Vap_Pres: Vap_Pres / Pws, fraction. Errors: non_finite,
   --  out_of_range (vap_pres below 0, t_dry_bulb, overflow).
   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value;

   --  Vap_Pres_From_T_Dew_Point: Pws at the dew point, psi. Errors:
   --  non_finite, out_of_range (t_dew_point).
   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value;

   --  Hum_Ratio_From_Vap_Pres: 0.621945 pw / (p - pw), lb/lb, at least 1e-7.
   --  Errors: non_finite, out_of_range (vap_pres, pressure),
   --  inconsistent_inputs (pressure).
   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value;

   --  Vap_Pres_From_Hum_Ratio: p w / (0.621945 + w), psi. Errors:
   --  non_finite, out_of_range (hum_ratio below 0, pressure not above 0).
   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value;

   --  Hum_Ratio_From_Rel_Hum: humidity ratio, lb/lb. Errors: non_finite,
   --  out_of_range (rel_hum, pressure, t_dry_bulb), inconsistent_inputs.
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value;

   --  Rel_Hum_From_Hum_Ratio: relative humidity, fraction. Errors:
   --  non_finite, out_of_range (hum_ratio, pressure, t_dry_bulb).
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  Specific_Hum_From_Hum_Ratio: w / (1 + w), lb/lb. Errors: non_finite,
   --  out_of_range (hum_ratio below 0).
   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value;

   --  Hum_Ratio_From_Specific_Hum: q / (1 - q), lb/lb. Errors: non_finite,
   --  out_of_range (specific_hum outside 0 .. 1, 1 excluded).
   function Hum_Ratio_From_Specific_Hum (Specific_Hum : Real) return Value;

   --  Sat_Hum_Ratio: humidity ratio of saturated air, lb/lb. Errors:
   --  non_finite, out_of_range (pressure, t_dry_bulb), inconsistent_inputs.
   function Sat_Hum_Ratio (T_Dry_Bulb, Pressure : Real) return Value;

   --  Moist_Air_Enthalpy: 0.240 t + w (1061 + 0.444 t), Btu/lb. Errors:
   --  non_finite, out_of_range (hum_ratio below 0, overflow of t_dry_bulb).
   function Moist_Air_Enthalpy (T_Dry_Bulb, Hum_Ratio : Real) return Value;

   --  Sat_Air_Enthalpy: enthalpy of saturated air, Btu/lb. Errors as
   --  Sat_Hum_Ratio.
   function Sat_Air_Enthalpy (T_Dry_Bulb, Pressure : Real) return Value;

   --  Degree_Of_Saturation: w / w_sat, fraction. Errors: non_finite,
   --  out_of_range (hum_ratio, pressure, t_dry_bulb), inconsistent_inputs.
   function Degree_Of_Saturation
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  Vapor_Pressure_Deficit: Pws (1 - rel_hum), psi. Errors: as
   --  Rel_Hum_From_Hum_Ratio, and out_of_range (pressure) on overflow.
   function Vapor_Pressure_Deficit
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  Dry_Air_Enthalpy: 0.240 t, Btu/lb. Errors: non_finite, out_of_range.
   function Dry_Air_Enthalpy (T_Dry_Bulb : Real) return Value;

   --  Dry_Air_Volume: 53.350 T / (144 p), ft3/lb, T in degR. Errors:
   --  non_finite, out_of_range (pressure, t_dry_bulb at or below 0 degR).
   function Dry_Air_Volume (T_Dry_Bulb, Pressure : Real) return Value;

   --  Dry_Air_Density: 144 p / (53.350 T), lb/ft3. Errors as Dry_Air_Volume.
   function Dry_Air_Density (T_Dry_Bulb, Pressure : Real) return Value;

   --  Moist_Air_Volume: 53.350 T (1 + 1.607858 w) / (144 p), ft3/lb.
   --  Errors: non_finite, out_of_range (hum_ratio, pressure, t_dry_bulb).
   function Moist_Air_Volume
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  Moist_Air_Density: (1 + w) / volume, lb/ft3. Errors as Moist_Air_Volume.
   function Moist_Air_Density
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio: degF. Errors: non_finite,
   --  out_of_range (hum_ratio below 0, enthalpy on overflow).
   function T_Dry_Bulb_From_Enthalpy_And_Hum_Ratio
     (Enthalpy, Hum_Ratio : Real) return Value;

   --  Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb: lb/lb. Errors: non_finite,
   --  out_of_range (t_dry_bulb, enthalpy on overflow).
   function Hum_Ratio_From_Enthalpy_And_T_Dry_Bulb
     (Enthalpy, T_Dry_Bulb : Real) return Value;

   --  Standard_Atm_Pressure: 14.696 (1 - 6.8754e-6 z) ** 5.2559, psi, z in
   --  ft. Errors: non_finite, out_of_range (altitude).
   function Standard_Atm_Pressure (Altitude : Real) return Value;

   --  Standard_Atm_Temperature: 59 - 0.00356620 z, degF. Errors:
   --  non_finite, out_of_range (altitude).
   function Standard_Atm_Temperature (Altitude : Real) return Value;

   --  Sea_Level_Pressure: p exp (z / H), psi. Errors: non_finite,
   --  out_of_range (altitude, t_dry_bulb).
   function Sea_Level_Pressure
     (Station_Pressure, Altitude, T_Dry_Bulb : Real) return Value;

   --  Station_Pressure: p0 / exp (z / H), psi. Errors as Sea_Level_Pressure.
   function Station_Pressure
     (Sea_Level_Pressure, Altitude, T_Dry_Bulb : Real) return Value;

   --  T_Fahrenheit_From_T_Rankine: t - 459.67, degF. Errors: non_finite,
   --  out_of_range.
   function T_Fahrenheit_From_T_Rankine (T_Rankine : Real) return Value;

   --  T_Rankine_From_T_Fahrenheit: t + 459.67, degR. Errors: non_finite,
   --  out_of_range.
   function T_Rankine_From_T_Fahrenheit (T_Fahrenheit : Real) return Value;

   package Types is new Generic_Types (Real);
   subtype State_Result is Types.Result;
   --  IP state = W and dew/wet solvers; errors F,R,I,C.
   function Calc_From_Rel_Hum (Dry, Rh, P : Real) return State_Result;
   --  IP state = W and dew/wet solvers; errors F,R,I,C.
   function Calc_From_T_Dew_Point (Dry, Dew, P : Real) return State_Result;
   --  IP state = W and dew/wet solvers; errors F,R,I,C.
   function Calc_From_T_Wet_Bulb (Dry, Wet, P : Real) return State_Result;
   --  lb/lb = 0.621945 Pws(dew)/(P-Pws(dew)); errors F,R,I.
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value;
   --  lb/lb = wet equation; errors F,R,I.
   function Hum_Ratio_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value;
   --  fraction = Pws(dew)/Pws(dry); errors F,R,I.
   function Rel_Hum_From_T_Dew_Point (Dry, Dew : Real) return Value;
   --  fraction = Pw/Pws(dry); errors F,R,I.
   function Rel_Hum_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value;
   --  degF = min(dry, inverse Pws); errors F,R,C.
   function T_Dew_Point_From_Hum_Ratio (Dry, Hum, P : Real) return Value;
   --  degF = min(dry, inverse Pws); errors F,R,C.
   function T_Dew_Point_From_Rel_Hum (Dry, Rh : Real) return Value;
   --  degF = min(dry, inverse Pws); errors F,R,I,C.
   function T_Dew_Point_From_T_Wet_Bulb (Dry, Wet, P : Real) return Value;
   --  degF = min(dry, inverse Pws); errors F,R,C.
   function T_Dew_Point_From_Vap_Pres (Dry, Pw : Real) return Value;
   --  degF = V 144 P/(53.350(1+1.607858W))-459.67; errors F,R.
   function T_Dry_Bulb_From_Moist_Air_Volume_And_Hum_Ratio
     (V, Hum, P : Real) return Value;
   --  degF = inverse W(wet); errors F,R,C.
   function T_Wet_Bulb_From_Hum_Ratio (Dry, Hum, P : Real) return Value;
   --  degF = inverse W(wet); errors F,R,I,C.
   function T_Wet_Bulb_From_Rel_Hum (Dry, Rh, P : Real) return Value;
   --  degF = inverse W(wet); errors F,R,I,C.
   function T_Wet_Bulb_From_T_Dew_Point (Dry, Dew, P : Real) return Value;
   --  BEGIN GENERATED UNCERTAINTY
   package U is new Uncertainty (Real, Interfaces.C.double, Ip);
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
end Ricemath_Psychro.Inch_Pound;
