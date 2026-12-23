with Interfaces.C;
with Ricemath_Psychro.Uncertainty;
--  The SI functions: degC, Pa, kg, m, J. Port of src/si.rs and of the part of
--  src/system.rs that it calls. Each function returns a Value: a number or an
--  Error, never an exception. Float arithmetic is outside the proofs.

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
   --  BEGIN GENERATED UNCERTAINTY
   package U is new Uncertainty (Real, Interfaces.C.double, Si);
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
   function Hum_Ratio_From_Rel_Hum
     (T_Dry_Bulb, Rel_Hum, Pressure : Measured;
      Links                         : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_T_Dew_Point
     (T_Dew_Point, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Hum_Ratio_From_Vap_Pres
     (Vap_Pres, Pressure : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_Hum_Ratio
     (T_Dry_Bulb, Hum_Ratio, Pressure : Measured;
      Links                           : Correlation := U.Independent)
      return Measured_Result;
   function Rel_Hum_From_Vap_Pres
     (T_Dry_Bulb, Vap_Pres : Measured; Links : Correlation := U.Independent)
      return Measured_Result;
   function Sat_Vap_Pres
     (T_Dry_Bulb : Measured; Links : Correlation := U.Independent)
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
   --  END GENERATED UNCERTAINTY
end Ricemath_Psychro.Si_Units;
