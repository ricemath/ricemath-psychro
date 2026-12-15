with Ada.Directories;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with GNAT.Expect;
with GNAT.OS_Lib;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro.Math;
package body Fixture_Checks is
   package F32 is new Ricemath_Psychro.Math (Float);
   package F64 is new Ricemath_Psychro.Math (Long_Float);
   procedure Test_Bad_Row is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad-row.jsonl";
      Failed : Boolean := False;
   begin
      --  Given malformed row 3, when read, then the error names its line.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "{""header"":{}}" & ASCII.LF & ASCII.LF & "{""inputs"": [1,]}");
      Ada.Text_IO.Close (File);
      begin
         Assert (Read_Rows (Path).Is_Empty, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Failed := Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Path & ": line 3:") > 0;
      end;
      Assert (Failed, "bad row diagnostic lacks path and line");
   end Test_Bad_Row;
   procedure Run (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Args : GNAT.OS_Lib.Argument_List := [new String'("run"), new String'("ada/tests/reference.go")];
   Status : aliased Integer;
      Reference : constant String := GNAT.Expect.Get_Command_Output
        ("go", Args, "", Status'Access);
      Doc : constant Document := Parse (Reference);
      Counts : constant Document := Get (Doc, "counts");
      Config : constant Document := Get (Doc, "config");
      Bound : constant Long_Float := Number
        (Get (Get (Get (Get (Config, "functions"), "sat_vap_pres"), "tol"), "O"));
      Samples : constant Document := Get (Doc, "math");
   begin
      for Arg of Args loop
         GNAT.OS_Lib.Free (Arg);
      end loop;
      Assert (Status = 0, "Go reference failed");
      Test_Bad_Row;
      Assert (Measure (Number (Parse ("""NaN""")), 1.0, "pressure", "si") > Bound, "NaN");
      --  Given each fixture, when read, then its count equals the Go reader.
      for I in 1 .. Length (Counts) loop
         declare
            Path : constant String := Key (Counts, I);
            Rows : constant Documents.Vector := Read_Rows (Path);
         begin
            Assert (Long_Float (Rows.Length) = Number (Get (Counts, Path)), Path);
            --  Given expected values, when replayed, then bounds accept equality.
            for Row of Rows loop
               if Ada.Strings.Fixed.Index (Path, "/table/") > 0 then
                     declare
                        Expected : constant Document := Get (Row, "expected");
                        Quantity : constant String := Key (Expected, 1);
                        File : constant String := Ada.Directories.Simple_Name (Path);
                     begin
                        Assert (Matches (Row, Config, File (1 .. File'Last - 6), Quantity,
                          Number (Get (Expected, Quantity))), Path);
                        Assert (not Matches (Row, Config, File (1 .. File'Last - 6), Quantity,
                          Number (Get (Expected, Quantity)) * 2.0 + 1.0), "reject wrong value");
                     end;
               end if;
            end loop;
         end;
      end loop;
      for I in 1 .. Length (Samples) loop
         declare
            S : constant Document := Item (Samples, I);
            X : constant Long_Float := Number (Get (S, "x"));
         begin
            Assert (Measure (F64.Exp (X), Number (Get (S, "exp")), "pressure", "si") <= Bound, "exp");
            Assert (Measure (F64.Ln (X), Number (Get (S, "ln")), "pressure", "si") <= Bound, "ln");
            Assert (Measure (F64.Pow (X, 0.5), Number (Get (S, "pow")), "pressure", "si") <= Bound, "pow");
            Assert (Measure (Long_Float (F32.Exp (Float (X))), Number (Get (S, "exp32")), "pressure", "si") <= Bound, "exp32");
            Assert (Measure (Long_Float (F32.Ln (Float (X))), Number (Get (S, "ln32")), "pressure", "si") <= Bound, "ln32");
            Assert (Measure (Long_Float (F32.Pow (Float (X), 0.5)), Number (Get (S, "pow32")), "pressure", "si") <= Bound, "pow32");
         end;
      end loop;
   end Run;
end Fixture_Checks;
