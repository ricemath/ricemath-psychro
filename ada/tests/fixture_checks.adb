with Ada.Containers;
with AUnit.Assertions; use AUnit.Assertions;
with GNAT.Expect;
with GNAT.OS_Lib;
with Fixture_JSON; use Fixture_JSON;
with Ricemath_Psychro.Math;

package body Fixture_Checks is
   use type Ada.Containers.Count_Type;
   package F32 is new Ricemath_Psychro.Math (Float);
   package F64 is new Ricemath_Psychro.Math (Long_Float);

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
      Total : Natural := 0;
   begin
      for Arg of Args loop
         GNAT.OS_Lib.Free (Arg);
      end loop;
      Assert (Status = 0, "Go reference failed");
      --  Given each fixture, when decoded, then its count equals the Go reader.
      for I in 1 .. Length (Counts) loop
         declare
            Path : constant String := Key (Counts, I);
            Rows : constant Documents.Vector := Read_Rows (Path);
         begin
            Assert (Rows.Length > 0, Path & ": empty fixture");
            Assert (Long_Float (Rows.Length) = Number (Get (Counts, Path)), Path);
            Total := Total + Natural (Rows.Length);
            for Row of Rows loop
               Assert (Text (Get (Row, "id")) /= "", "missing row id");
            end loop;
         end;
      end loop;
      Assert (Long_Float (Total) = Number
        (Get (Get (Load ("tests/fixtures/measurements.json"), "totals"), "rows")),
        "total rows");
      --  Given Go math values, when helpers run, then fixture bounds hold.
      for I in 1 .. Length (Samples) loop
         declare
            Sample : constant Document := Item (Samples, I);
            X : constant Long_Float := Number (Get (Sample, "x"));
         begin
            Assert (Close (F64.Exp (X), Number (Get (Sample, "exp")), Bound), "exp");
            Assert (Close (F64.Ln (X), Number (Get (Sample, "ln")), Bound), "ln");
            Assert (Close (F64.Pow (X, 0.5), Number (Get (Sample, "pow")), Bound), "pow");
            Assert (F32.Exp (Float (X)) > 0.0, "single exp");
            Assert (F32.Pow (Float (X), 0.5) > 0.0, "single pow");
            Assert (F32.Ln (1.0) = 0.0, "single ln");
         end;
      end loop;
   end Run;
end Fixture_Checks;
