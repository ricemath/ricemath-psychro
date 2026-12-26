--  Comfort indices. Port of src/comfort.rs: the plain functions, the
--  _or_air forms, the fitted-range test and the humidex band. Relative
--  humidity is a fraction (0 to 1). Each function returns a Value: a number
--  or an Error, never an exception. Float arithmetic is outside the proofs.
--  The _u forms are in Ricemath_Psychro.Comfort_Uncertain. Humidex_From_Rh
--  finds the dew point by the bisection of src/system.rs over the SI
--  saturation pressure.
--  Instantiate with Float for the 32-bit forms.

generic
   type Real is digits <>;
package Ricemath_Psychro.Comfort with SPARK_Mode => Off is

   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real := 0.0;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   type Humidex_Band is
     (Under_20, From_20_To_29, From_30_To_39, From_40_To_45, Over_45);

   --  Heat_Index_F: degF, T_F at least 80 and Rel_Hum 0.4 to 1. Errors:
   --  non_finite, out_of_range (t_f or rel_hum).
   function Heat_Index_F (T_F, Rel_Hum : Real) return Value;
   --  Heat_Index_C: degC, Celsius coefficients, T_C at least 26.67.
   function Heat_Index_C (T_C, Rel_Hum : Real) return Value;
   --  The _Or_Air forms give the air temperature outside the fit. Errors:
   --  non_finite, out_of_range (rel_hum outside 0 .. 1).
   function Heat_Index_F_Or_Air (T_F, Rel_Hum : Real) return Value;
   function Heat_Index_C_Or_Air (T_C, Rel_Hum : Real) return Value;
   --  True when the degF fit holds. NaN gives False.
   function Heat_Index_In_Fitted_Range (T_F, Rel_Hum : Real) return Boolean;

   --  Wind_Chill_F: degF, V_Mph above 3 and T_F at most 50. Errors:
   --  non_finite, out_of_range (t_f or v_mph).
   function Wind_Chill_F (T_F, V_Mph : Real) return Value;
   function Wind_Chill_F_Or_Air (T_F, V_Mph : Real) return Value;
   --  Wind_Chill_C: degC and km/h, the same range after exact conversion
   --  (1 mph = 1.609344 km/h).
   function Wind_Chill_C (T_C, V_Kmh : Real) return Value;
   function Wind_Chill_C_Or_Air (T_C, V_Kmh : Real) return Value;

   --  Humidex: degC. Errors: non_finite, out_of_range (dew_point_c at or
   --  below -273.15), inconsistent_inputs (dew point above the air).
   function Humidex (T_C, Dew_Point_C : Real) return Value;
   --  Humidex_From_Rh: degC, Rel_Hum a fraction (0 to 1). Errors: non_finite,
   --  out_of_range (rel_hum, or t_dry_bulb outside -100 .. 200). The dew point
   --  is capped at T_C (it can exceed T_C by rounding at rh = 1).
   function Humidex_From_Rh (T_C, Rel_Hum : Real) return Value;
   --  Band of a humidex value. NaN gives Under_20.
   function Band (H : Real) return Humidex_Band;

end Ricemath_Psychro.Comfort;
