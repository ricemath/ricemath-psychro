with Ada.Text_IO;
with Ada.Command_Line;
with Fixture_Checks;
with Comfort_Process_Tests;
with Ip_Replay;
with Endpoint_Checks;
with Si_Replay;
with Si32_Replay;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Psychro; use Ricemath_Psychro;

--  One file holds the whole test run, so the crate keeps few files.
procedure Test_Main is

   use AUnit.Assertions;
   use type AUnit.Status;

   type Crate_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding
   function Name (T : Crate_Case) return AUnit.Message_String;

   overriding
   procedure Register_Tests (T : in out Crate_Case);

   --  The gate runs from the repository root.
   Cargo_Toml : constant String := "Cargo.toml";

   function Cargo_Version return String is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Cargo_Toml);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 10 and then Line (1 .. 10) = "version = " then
               Ada.Text_IO.Close (File);
               return Line (12 .. Line'Last - 1);
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return "";
   end Cargo_Version;

   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Name : constant String := "rel_hum";
      Pre  : constant String := "input `rel_hum` ";
   begin
      Assert
        (Text (Error'(Length => 7, Kind => Out_Of_Range, Input => Name))
         = Pre & "is out of range",
         "out_of_range");
      Assert
        (Text
           (Error'(Length => 7, Kind => Inconsistent_Inputs, Input => Name))
         = Pre & "is inconsistent with the other inputs",
         "inconsistent_inputs");
      Assert
        (Text (Error'(Length => 7, Kind => No_Convergence, Input => Name))
         = Pre & "did not give a converged solution",
         "no_convergence");
      Assert
        (Text (Error'(Length => 7, Kind => Non_Finite, Input => Name))
         = Pre & "is not a finite number",
         "non_finite");
      Assert
        (Text
           (Batch_Error'
              (Length => 3, Argument => "wet", Expected => 4, Found => 12))
         = "length of `wet` is 12, expected 4",
         "length_mismatch");
      Assert
        (Text
           (Batch_Error'
              (Length => 1, Argument => "x", Expected => 0, Found => 0))
         = "length of `x` is 0, expected 0",
         "zero lengths");
   end Test_Error_Texts;

   procedure Test_Kind_Names (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Kind_Name (Out_Of_Range) = "out_of_range", "name 1");
      Assert
        (Kind_Name (Inconsistent_Inputs) = "inconsistent_inputs", "name 2");
      Assert (Kind_Name (No_Convergence) = "no_convergence", "name 3");
      Assert (Kind_Name (Non_Finite) = "non_finite", "name 4");
   end Test_Kind_Names;

   function Same (A, B : Integer) return Boolean
   is (A = B);
   --  A call, so that the compiler does not fold the test.

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust_Batch_Chunk : constant := 64;  --  src/batch.rs BATCH_CHUNK
      Zero_Single      : constant Single.Moist_Air := (others => 0.0);
      Zero_Double      : constant Double.Moist_Air := (others => 0.0);
   begin
      Assert (Same (Batch_Chunk, Rust_Batch_Chunk), "root constant");
      Assert (Units'Pos (Si) = 0 and then Units'Pos (Ip) = 1, "units order");
      Assert (Zero_Single.Rel_Hum = 0.0, "Float record");
      Assert (Zero_Double.Rel_Hum = 0.0, "Long_Float record");
   end Test_Constants;

   procedure Test_Result (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      R : constant Single.Result :=
        (Ok => True, Value => (others => 1.5));
      F : constant Double.Result :=
        (Ok      => False,
         Failure =>
           (Length => Max_Name, Kind => Non_Finite, Input => [others => 'x']));
   begin
      Assert (R.Ok and then R.Value.Rel_Hum = 1.5, "value");
      Assert (not F.Ok, "failure");
   end Test_Result;

   overriding
   function Name (T : Crate_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Psychro crate");
   end Name;

   overriding
   procedure Register_Tests (T : in out Crate_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Endpoint_Checks.Run'Access, "Rounded saturation endpoints");
      Register_Routine (T, Fixture_Checks.Run'Access, "Fixture replay helpers");
      Register_Routine (T, Ip_Replay.Run'Access, "IP32 fixtures, rounding and input errors");
      Register_Routine (T, Si_Replay.Run'Access, "SI fixtures");
      Register_Routine
        (T, Comfort_Process_Tests.Run_Comfort'Access,
         "Comfort fixtures and invalid input");
      Register_Routine
        (T, Comfort_Process_Tests.Run_Process'Access,
         "IP processes and invalid input");
      Register_Routine
        (T, Comfort_Process_Tests.Run_Uncertain'Access,
         "Comfort and process with an uncertainty");
      Register_Routine (T, Si32_Replay.Run'Access, "SI32 fixtures and rounding");
      Register_Routine
        (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine
        (T, Test_Error_Texts'Unrestricted_Access, "Error texts");
      Register_Routine (T, Test_Kind_Names'Unrestricted_Access, "Kind names");
      Register_Routine (T, Test_Constants'Unrestricted_Access, "Constants");
      Register_Routine
        (T, Test_Result'Unrestricted_Access, "Result for both types");
   end Register_Tests;

   Crate_Test : aliased Crate_Case;
   The_Suite  : aliased AUnit.Test_Suites.Test_Suite;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test
        (The_Suite'Unchecked_Access, Crate_Test'Unchecked_Access);
      return The_Suite'Unchecked_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);

   Reporter : AUnit.Reporter.Text.Text_Reporter;

begin
   Ada.Command_Line.Set_Exit_Status
     (if Run (Reporter) = AUnit.Success then Ada.Command_Line.Success
      else Ada.Command_Line.Failure);
end Test_Main;
