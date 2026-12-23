with Interfaces.C;
with Ricemath_Psychro.Uncertainty;
with Ricemath_Psychro.Si_Units;

--  Port of src/si32.rs for the functions that Si_Units already ports. The
--  other functions follow when Si_Units has them (continuation row).

generic
   type Real is digits <>;
package Ricemath_Psychro.Si_Units_32 with SPARK_Mode => Off is
   --  Float arithmetic is outside the proofs.
   type Value (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Real;

         when False =>
            Failure : Error (Max_Name);
      end case;
   end record;
   package Wide is new Si_Units (Long_Float);
   subtype W is Long_Float; -- Widen inputs to binary64.
   function Round (V : Wide.Value) return Value;
   --  Formula: round(SI(widen(inputs))); units follow each function below.
   --  SI is the same named Si_Units function, with unchanged checks and errors.
   function Sat_Vap_Pres (Dry : Real) return Value
   is (Round (Wide.Sat_Vap_Pres (W (Dry)))); -- Pa; non_finite, out_of_range
   function Vap_Pres_From_Rel_Hum (Dry, Rh : Real) return Value
   is (Round (Wide.Vap_Pres_From_Rel_Hum (W (Dry), W (Rh)))); -- Pa
   function Rel_Hum_From_Vap_Pres (Dry, Pw : Real) return Value
   is (Round (Wide.Rel_Hum_From_Vap_Pres (W (Dry), W (Pw)))); -- fraction
   function Vap_Pres_From_T_Dew_Point (Dew : Real) return Value
   is (Round (Wide.Vap_Pres_From_T_Dew_Point (W (Dew)))); -- Pa
   function Hum_Ratio_From_Vap_Pres (Pw, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Vap_Pres (W (Pw), W (P)))); -- kg/kg
   function Vap_Pres_From_Hum_Ratio (Hum, P : Real) return Value
   is (Round (Wide.Vap_Pres_From_Hum_Ratio (W (Hum), W (P)))); -- Pa
   function Hum_Ratio_From_Rel_Hum (Dry, Rh, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_Rel_Hum (W (Dry), W (Rh), W (P)))); -- kg/kg
   function Rel_Hum_From_Hum_Ratio (Dry, Hum, P : Real) return Value
   is (Round
         (Wide.Rel_Hum_From_Hum_Ratio (W (Dry), W (Hum), W (P)))); -- fraction
   function Hum_Ratio_From_T_Dew_Point (Dew, P : Real) return Value
   is (Round (Wide.Hum_Ratio_From_T_Dew_Point (W (Dew), W (P)))); -- kg/kg
   --  BEGIN GENERATED UNCERTAINTY
   package U is new Uncertainty (Real, Interfaces.C.C_float, Si);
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
end Ricemath_Psychro.Si_Units_32;
