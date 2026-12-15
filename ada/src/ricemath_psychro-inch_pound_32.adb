--  Float arithmetic is outside the proofs.

package body Ricemath_Psychro.Inch_Pound_32
  with SPARK_Mode => Off
is
   function Round (V : Wide.Value) return Value
   is (if V.Ok then (True, Real (V.Data)) else (False, V.Failure));
   function Round (V : Wide.State_Result) return State_Result
   is (if V.Ok
       then
         (True,
          (Real (V.Value.Hum_Ratio),
           Real (V.Value.T_Wet_Bulb),
           Real (V.Value.T_Dew_Point),
           Real (V.Value.Rel_Hum),
           Real (V.Value.Vap_Pres),
           Real (V.Value.Moist_Air_Enthalpy),
           Real (V.Value.Moist_Air_Volume),
           Real (V.Value.Degree_Of_Saturation)))
       else (False, V.Failure));
end Ricemath_Psychro.Inch_Pound_32;
