--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Si_Units_32
  with SPARK_Mode => Off
is
   function Round (V : Wide.Value) return Value
   is (if V.Ok then (True, Real (V.Data)) else (False, V.Failure));
end Ricemath_Psychro.Si_Units_32;
