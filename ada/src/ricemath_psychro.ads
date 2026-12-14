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
   type Error (Length : Natural := 0) is record
      Kind  : Error_Kind := Out_Of_Range;
      Input : String (1 .. Length) := (others => ' ');
   end record;

   type Batch_Error (Length : Natural := 0) is record
      Argument : String (1 .. Length) := (others => ' ');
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

end Ricemath_Psychro;
