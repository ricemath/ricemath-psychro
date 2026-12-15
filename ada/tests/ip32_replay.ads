with AUnit.Test_Cases;
--  Given IP fixtures, replay f64 and widened f32; compare all outputs and errors.
package Ip32_Replay with SPARK_Mode => Off is --  Tests use float arithmetic.
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Ip32_Replay;
