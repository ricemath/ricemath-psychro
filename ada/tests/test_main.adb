with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Crate_Tests;

procedure Test_Main is

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
      Crate    : constant AUnit.Test_Cases.Test_Case_Access :=
        new Crate_Tests.Test_Case;
   begin
      AUnit.Test_Suites.Add_Test (Result, Crate);
      return Result;
   end Suite;

   procedure Run is new AUnit.Run.Test_Runner (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;

begin
   Run (Reporter);
end Test_Main;
