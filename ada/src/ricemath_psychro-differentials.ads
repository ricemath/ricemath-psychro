--  Forward derivatives of the published formulas. Floating arithmetic is
--  outside SPARK; plain calls do not instantiate this package.

generic
   type Real is digits <>;
   System : Units;
package Ricemath_Psychro.Differentials with SPARK_Mode => Off is
   type Vector is array (Positive range 1 .. 3) of Real;
   type Matrix is array (Positive range 1 .. 8) of Vector;
   function Evaluate (Name : String; X : Vector) return Matrix;
end Ricemath_Psychro.Differentials;
