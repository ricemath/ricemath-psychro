with AUnit.Test_Cases;
--  Replay of the fixture rows of the functions of src/ip32.rs, in f64 and f32.
package Ip_Replay with SPARK_Mode => Off is  --  Test code uses float arithmetic.
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Ip_Replay;
