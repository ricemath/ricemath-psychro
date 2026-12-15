with Ada.Numerics.Generic_Elementary_Functions;

--  Float operations are outside the SPARK proofs.
generic
   type Real is digits <>;
package Ricemath_Psychro.Math
  with SPARK_Mode => Off, Pure
is
   package Elementary is new Ada.Numerics.Generic_Elementary_Functions (Real);

   --  Callers check the domain before these internal operations.
   function Exp (Value : Real) return Real renames Elementary.Exp;
   function Ln (Value : Real) return Real renames Elementary.Log;
   function Pow (Base, Exponent : Real) return Real renames Elementary."**";
end Ricemath_Psychro.Math;
