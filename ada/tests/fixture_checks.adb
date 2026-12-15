with Ada.Containers;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with GNAT.Expect;
with GNAT.OS_Lib;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro.Math;
package body Fixture_Checks is
   use type Ada.Containers.Count_Type;
   package F32 is new Ricemath_Psychro.Math (Float);
   package F64 is new Ricemath_Psychro.Math (Long_Float);
   procedure Test_Bad_Row is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad-row.jsonl";
      Failed : Boolean := False;
   begin
      --  Given malformed row 3, when read, then the error names its line.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "{""header"":{}}" & ASCII.LF & "{""inputs"": [1,]}");
      Ada.Text_IO.Close (File);
      begin
         Assert (Read_Rows (Path).Is_Empty, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Ada.Text_IO.Put_Line (Ada.Exceptions.Exception_Message (E));
            Failed := Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Path & ": line 3:") > 0;
      end;
      Assert (Failed, "bad row diagnostic lacks path and line");
   end Test_Bad_Row;
   procedure Run is
      Args : GNAT.OS_Lib.Argument_List :=
        [new String'("run"), new String'("ada/tests/reference.go")];
      Status : aliased Integer;
      Reference : constant String := GNAT.Expect.Get_Command_Output
        ("go", Args, "", Status'Access);
      Doc : constant Document := Parse (Reference);
      Counts : constant Document := Get (Doc, "counts");
      Config : constant Document := Load ("wasm/replay-config.json");
      Bound : constant Long_Float := Number
        (Get (Get (Get (Get (Config, "functions"), "sat_vap_pres"), "tol"), "O"));
      Samples : constant Document := Get (Doc, "math");
   begin
      for Arg of Args loop
         GNAT.OS_Lib.Free (Arg);
      end loop;
      Assert (Status = 0, "Go reference failed");
      Test_Bad_Row;
      --  Given each fixture, when read, then its count equals the Go reader.
      for I in 1 .. Length (Counts) loop
         declare
            Path : constant String := Key (Counts, I);
            Rows : constant Documents.Vector := Read_Rows (Path);
         begin
            Assert (Rows.Length > 0 and then
              Long_Float (Rows.Length) = Number (Get (Counts, Path)), Path);
            --  Given expected values, when replayed, then bounds accept equality.
            for Row of Rows loop
               for J in 1 .. Length (Row) loop
                  if Key (Row, J) = "expected" then
                     declare
                        Expected : constant Document := Get (Row, "expected");
                        Quantity : constant String := Key (Expected, 1);
                        Name : constant String := Ada.Strings.Fixed.Head
                          (Path (Ada.Strings.Fixed.Index (Path, "/", Ada.Strings.Backward) + 1 ..
                           Path'Last), Path'Last - Ada.Strings.Fixed.Index
                             (Path, "/", Ada.Strings.Backward) - 6);
                     begin
                        Assert (Matches (Row, Config, Name, Quantity,
                          Number (Get (Expected, Quantity))), Path);
                     end;
                  end if;
               end loop;
            end loop;
         end;
      end loop;
      --  Given Go math values, when helpers run, then fixture bounds hold.
      for I in 1 .. Length (Samples) loop
         declare
            S : constant Document := Item (Samples, I);
            X : constant Long_Float := Number (Get (S, "x"));
         begin
            Assert (Close (F64.Exp (X), Number (Get (S, "exp")), Bound), "exp");
            Assert (Close (F64.Ln (X), Number (Get (S, "ln")), Bound), "ln");
            Assert (Close (F64.Pow (X, 0.5), Number (Get (S, "pow")), Bound), "pow");
            Assert (Close (Long_Float (F32.Exp (Float (X))), Number (Get (S, "exp32")), Bound), "exp32");
            Assert (Close (Long_Float (F32.Ln (Float (X))), Number (Get (S, "ln32")), Bound), "ln32");
            Assert (Close (Long_Float (F32.Pow (Float (X), 0.5)), Number (Get (S, "pow32")), Bound), "pow32");
         end;
      end loop;
   end Run;
end Fixture_Checks;
