--  The public structs of src/ for a float type. Later rows add float
--  arithmetic here, so this unit is not in SPARK.
generic
   type Real is digits <>;
package Ricemath_Psychro.Generic_Types
  with SPARK_Mode => Off  --  Float arithmetic is outside the proofs.
is

   Batch_Chunk : constant Natural := Ricemath_Psychro.Batch_Chunk;

   type Moist_Air is record
      Hum_Ratio            : Real := 0.0;
      T_Wet_Bulb           : Real := 0.0;
      T_Dew_Point          : Real := 0.0;
      Rel_Hum              : Real := 0.0;
      Vap_Pres             : Real := 0.0;
      Moist_Air_Enthalpy   : Real := 0.0;
      Moist_Air_Volume     : Real := 0.0;
      Degree_Of_Saturation : Real := 0.0;
   end record;

   --  A result is a value or an error. No exception.
   type Result (Ok : Boolean := False) is record
      case Ok is
         when True  =>
            Value : Moist_Air;
         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

end Ricemath_Psychro.Generic_Types;
