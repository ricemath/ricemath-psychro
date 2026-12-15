with AUnit.Test_Cases;
--  Tests use float arithmetic outside the SPARK proofs.
procedure Fixture_Checks (T : in out AUnit.Test_Cases.Test_Case'Class)
  with SPARK_Mode => Off;
