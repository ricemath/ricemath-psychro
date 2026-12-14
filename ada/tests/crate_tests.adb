with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Psychro;        use Ricemath_Psychro;
with Ricemath_Psychro.Double;
with Ricemath_Psychro.Single;

package body Crate_Tests is

   use AUnit.Assertions;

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
         = Pre & "is out of range", "out_of_range");
      Assert
        (Text (Error'(Length => 7, Kind => Inconsistent_Inputs, Input => Name))
         = Pre & "is inconsistent with the other inputs",
         "inconsistent_inputs");
      Assert
        (Text (Error'(Length => 7, Kind => No_Convergence, Input => Name))
         = Pre & "did not give a converged solution", "no_convergence");
      Assert
        (Text (Error'(Length => 7, Kind => Non_Finite, Input => Name))
         = Pre & "is not a finite number", "non_finite");
      Assert
        (Text (Batch_Error'(Length => 3, Argument => "wet",
                            Expected => 4, Found => 12))
         = "length of `wet` is 12, expected 4", "length_mismatch");
      Assert
        (Text (Batch_Error'(Length => 1, Argument => "x",
                            Expected => 0, Found => 0))
         = "length of `x` is 0, expected 0", "zero lengths");
   end Test_Error_Texts;

   procedure Test_Kind_Names (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Kind_Name (Out_Of_Range) = "out_of_range", "name 1");
      Assert (Kind_Name (Inconsistent_Inputs) = "inconsistent_inputs",
              "name 2");
      Assert (Kind_Name (No_Convergence) = "no_convergence", "name 3");
      Assert (Kind_Name (Non_Finite) = "non_finite", "name 4");
   end Test_Kind_Names;

   function Same (A, B : Integer) return Boolean is (A = B);
   --  A call, so that the compiler does not fold the test.

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Rust_Batch_Chunk : constant := 64;  --  src/batch.rs BATCH_CHUNK
   begin
      Assert (Same (Batch_Chunk, Rust_Batch_Chunk), "root constant");
      Assert (Same (Ricemath_Psychro.Single.Batch_Chunk, Rust_Batch_Chunk),
              "Float constant");
      Assert (Same (Ricemath_Psychro.Double.Batch_Chunk, Rust_Batch_Chunk),
              "Long_Float constant");
      Assert (Units'Pos (Si) = 0 and then Units'Pos (Ip) = 1, "units order");
   end Test_Constants;

   procedure Test_Result (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ricemath_Psychro.Single;
      R : constant Result := (Ok => True, Value => (others => 1.5));
      F : constant Result :=
        (Ok => False,
         Failure => (Length => Max_Name, Kind => Non_Finite,
                     Input => [others => 'x']));
   begin
      Assert (R.Ok and then R.Value.Rel_Hum = 1.5, "value");
      Assert (not F.Ok, "failure");
   end Test_Result;

   overriding function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Psychro crate");
   end Name;

   overriding procedure Register_Tests (T : in out Test_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "Error texts");
      Register_Routine (T, Test_Kind_Names'Access, "Kind names");
      Register_Routine (T, Test_Constants'Access, "Constants");
      Register_Routine (T, Test_Result'Access, "Result for Float");
   end Register_Tests;

end Crate_Tests;
