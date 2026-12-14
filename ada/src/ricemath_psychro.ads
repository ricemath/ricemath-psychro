--  Psychrometric functions for moist air. This package holds the parts that
--  do not use float arithmetic: the version, the error values and their texts.
package Ricemath_Psychro
  with SPARK_Mode => On, Pure
is

   Version : constant String := "0.1.1";
   --  Same as the version in Cargo.toml.

   Batch_Chunk : constant := 64;
   --  Same as BATCH_CHUNK in src/batch.rs.

   type Units is (Si, Ip);

   type Error_Kind is
     (Out_Of_Range, Inconsistent_Inputs, No_Convergence, Non_Finite);

   Max_Name : constant := 64;

   --  An error is a value, not an exception.
   type Error (Length : Natural) is record
      Kind  : Error_Kind := Out_Of_Range;
      Input : String (1 .. Length) := [others => ' '];
   end record;

   type Batch_Error (Length : Natural) is record
      Argument : String (1 .. Length) := [others => ' '];
      Expected : Natural := 0;
      Found    : Natural := 0;
   end record;

   function Kind_Name (Kind : Error_Kind) return String
   with Post => Kind_Name'Result'Length <= 19;
   --  Name of the kind as the specifications write it.

   function Text (E : Error) return String
   with
     Pre  => E.Length <= Max_Name,
     Post => Text'Result'Length <= 140;
   --  Same text as the Rust Display of Error.

   function Text (E : Batch_Error) return String
   with
     Pre  => E.Length <= Max_Name,
     Post => Text'Result'Length <= 140;
   --  Same text as the Rust Display of BatchError.

   --  The public structs of src/ for a float type. Later rows add float
   --  arithmetic here, so this unit is not in SPARK.
   generic
      type Real is digits <>;
   package Generic_Types
     with SPARK_Mode => Off  --  Float arithmetic is outside the proofs.
   is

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

   end Generic_Types;

   package Single is new Generic_Types (Float);
   package Double is new Generic_Types (Long_Float);

end Ricemath_Psychro;
