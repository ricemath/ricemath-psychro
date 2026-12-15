--  The SI functions: degC, Pa, kg, m, J. Port of src/si.rs and of the part of
--  src/system.rs that it calls. Each function returns a Value: a number or an
--  Error, never an exception. This row ports the scalar vapour, humidity
--  ratio, dew point and temperature shift functions; the rest is left to the
--  next row. Float arithmetic is outside the proofs.

generic
   type Real is digits <>;
package Ricemath_Psychro.Si_Units with SPARK_Mode => Off is

   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real := 0.0;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   --  Sat_Vap_Pres: saturation pressure of water vapour, Pa. Input T_Dry_Bulb
   --  in degC. Errors: non_finite, out_of_range (t_dry_bulb outside -100 .. 200).
   function Sat_Vap_Pres (T_Dry_Bulb : Real) return Value;

   --  Vap_Pres_From_Rel_Hum: Rel_Hum * Pws, Pa. Errors: non_finite,
   --  out_of_range (rel_hum outside 0 .. 1, t_dry_bulb).
   function Vap_Pres_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value;

   --  Rel_Hum_From_Vap_Pres: Vap_Pres / Pws, fraction. Errors: non_finite,
   --  out_of_range (vap_pres below 0, t_dry_bulb, overflow).
   function Rel_Hum_From_Vap_Pres (T_Dry_Bulb, Vap_Pres : Real) return Value;

   --  Vap_Pres_From_T_Dew_Point: Pws at the dew point, Pa. Errors:
   --  non_finite, out_of_range (t_dew_point).
   function Vap_Pres_From_T_Dew_Point (T_Dew_Point : Real) return Value;

   --  Hum_Ratio_From_Vap_Pres: 0.621945 pw / (p - pw), kg/kg, at least 1e-7.
   --  Errors: non_finite, out_of_range (vap_pres, pressure),
   --  inconsistent_inputs (pressure).
   function Hum_Ratio_From_Vap_Pres (Vap_Pres, Pressure : Real) return Value;

   --  Vap_Pres_From_Hum_Ratio: p w / (0.621945 + w), Pa. Errors: non_finite,
   --  out_of_range (hum_ratio below 0, pressure not above 0).
   function Vap_Pres_From_Hum_Ratio (Hum_Ratio, Pressure : Real) return Value;

   --  Hum_Ratio_From_Rel_Hum: humidity ratio, kg/kg. Errors: non_finite,
   --  out_of_range (rel_hum, pressure, t_dry_bulb), inconsistent_inputs.
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Real) return Value;

   --  Rel_Hum_From_Hum_Ratio: relative humidity, fraction. Errors:
   --  non_finite, out_of_range (hum_ratio, pressure, t_dry_bulb).
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  Hum_Ratio_From_T_Dew_Point: humidity ratio at the dew point, kg/kg.
   --  Errors: non_finite, out_of_range (pressure, t_dew_point),
   --  inconsistent_inputs (pressure).
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Real) return Value;

   --  Rel_Hum_From_T_Dew_Point: Pws(dew) / Pws(dry), fraction. Errors:
   --  non_finite, inconsistent_inputs (t_dew_point above t_dry_bulb),
   --  out_of_range (t_dew_point, t_dry_bulb).
   function Rel_Hum_From_T_Dew_Point
     (T_Dry_Bulb, T_Dew_Point : Real) return Value;

   --  Specific_Hum_From_Hum_Ratio: w / (1 + w), kg/kg. Errors: non_finite,
   --  out_of_range (hum_ratio below 0).
   function Specific_Hum_From_Hum_Ratio (Hum_Ratio : Real) return Value;

   --  Hum_Ratio_From_Specific_Hum: q / (1 - q), kg/kg. Errors: non_finite,
   --  out_of_range (specific_hum outside 0 .. 1, 1 excluded).
   function Hum_Ratio_From_Specific_Hum (Specific_Hum : Real) return Value;

   --  T_Dew_Point_From_Vap_Pres: dew point by bisection, degC, never above
   --  t_dry_bulb. Errors: non_finite, out_of_range (vap_pres, t_dry_bulb),
   --  no_convergence (vap_pres).
   function T_Dew_Point_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Real) return Value;

   --  T_Dew_Point_From_Rel_Hum: dew point, degC. Errors: non_finite,
   --  out_of_range (rel_hum, t_dry_bulb), no_convergence (rel_hum).
   function T_Dew_Point_From_Rel_Hum (T_Dry_Bulb, Rel_Hum : Real) return Value;

   --  T_Dew_Point_From_Hum_Ratio: dew point, degC. Errors: non_finite,
   --  out_of_range (hum_ratio, pressure, t_dry_bulb), no_convergence.
   function T_Dew_Point_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Real) return Value;

   --  T_Celsius_From_T_Kelvin: t - 273.15, degC. Errors: non_finite,
   --  out_of_range (t_kelvin, on overflow).
   function T_Celsius_From_T_Kelvin (T_Kelvin : Real) return Value;

   --  T_Kelvin_From_T_Celsius: t + 273.15, K. Errors: non_finite,
   --  out_of_range (t_celsius, on overflow).
   function T_Kelvin_From_T_Celsius (T_Celsius : Real) return Value;
end Ricemath_Psychro.Si_Units;
