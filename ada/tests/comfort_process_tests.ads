with AUnit.Test_Cases;
--  Replay of tests/fixtures/comfort/comfort.tsv, invalid inputs, and checks
--  of the IP processes (the process reference file holds SI rows only).
package Comfort_Process_Tests with SPARK_Mode => Off is
   procedure Run_Comfort (T : in out AUnit.Test_Cases.Test_Case'Class);
   procedure Run_Process (T : in out AUnit.Test_Cases.Test_Case'Class);
   --  Replay of the _u rows of the same file, the processes with an
   --  uncertainty and invalid input.
   procedure Run_Uncertain (T : in out AUnit.Test_Cases.Test_Case'Class);
end Comfort_Process_Tests;
