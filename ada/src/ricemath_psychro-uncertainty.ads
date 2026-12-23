with Interfaces.C;
with System;

generic
   type Real is digits <>;
   type C_Real is digits <>;
   Unit_System : Units;
package Ricemath_Psychro.Uncertainty with SPARK_Mode => Off is
   type Measured is record
      Value   : Real;
      Std_Dev : Real;
   end record;
   type Vector is array (Positive range <>) of Real;
   type Correlation is array (Positive range <>, Positive range <>) of Real;
   Independent : constant Correlation (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];
   type Input_Array is array (Positive range <>) of Measured;
   type Index_Array is array (Positive range <>) of Positive;
   type Result (Available : Boolean := False) is record
      Status     : Interfaces.C.int := 0;
      Note       : Interfaces.C.int := 0;
      Gradient   : Vector (1 .. 3) := [others => 0.0];
      Input_Name : String (1 .. Max_Name) := [others => ' '];
      case Available is
         when True =>
            Value   : Real := 0.0;
            Std_Dev : Real := 0.0;

         when False =>
            Reason : String (1 .. 160) := [others => ' '];
      end case;
   end record;
   type Results is array (Positive range <>) of Result;
   type Handler is
     access function
       (V, S, R, Ov, Os, Notes, G : Standard.System.Address)
        return Interfaces.C.int
   with Convention => C;
   function Apply
     (Call    : Handler;
      Name    : String;
      Inputs  : Input_Array;
      Nominal : Vector;
      Indices : Index_Array;
      Links   : Correlation := Independent) return Results;
   function Image (Output : Result) return String;
end Ricemath_Psychro.Uncertainty;
