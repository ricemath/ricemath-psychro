with AUnit.Test_Cases;
--  Tests use float arithmetic outside the SPARK proofs.
package Si_Replay with SPARK_Mode => Off is
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class);
end Si_Replay;
