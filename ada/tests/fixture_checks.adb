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

   procedure Test_Bad_Rows is
      File : Ada.Text_IO.File_Type;
      Path : constant String := "target/ada/bad-row.jsonl";
      Raised : Boolean := False;
   begin
      --  Given malformed row 3, when read, then the error names its line.
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "{""header"":{}}");
      Ada.Text_IO.New_Line (File);
      Ada.Text_IO.Put_Line (File, "{""inputs"": [1,]}");
      Ada.Text_IO.Close (File);
      begin
         declare
            Rows : constant Documents.Vector := Read_Rows (Path);
         begin
            Assert (Rows.Is_Empty, "bad row was accepted");
         end;
      exception
         when E : Fixture_Error =>
            Raised := True;
            Assert (Ada.Strings.Fixed.Index
              (Ada.Exceptions.Exception_Message (E), Path & ": line 3:") > 0,
              "bad row diagnostic lacks path and line");
      end;
      Assert (Raised, "bad row must fail");
   end Test_Bad_Rows;

   procedure Test_Comparisons (Config : Document) is
      NaN : constant Long_Float := Number (Parse ("""NaN"""));
      Inf : constant Long_Float := Number (Parse ("""inf"""));
      Rows : constant Documents.Vector := Read_Rows
        ("tests/fixtures/table/sat_vap_pres.jsonl");
   begin
      --  Given table rows, when replayed, then row bounds accept and reject.
      for Row of Rows loop
         declare
            Want : constant Long_Float := Number (Get (Get (Row, "expected"), "sat_vap_pres"));
         begin
            Assert (Matches (Row, Config, "sat_vap_pres", "sat_vap_pres", Want), "equal table");
            Assert (not Matches (Row, Config, "sat_vap_pres", "sat_vap_pres", Want * 2.0),
              "wrong table value");
         end;
      end loop;
      Assert (not Close (NaN, 1.0, 1.0), "NaN must fail");
      Assert (not Close (Inf, Inf, 1.0), "infinite difference must fail");
      Assert (Inf > Long_Float'Last, "positive infinity");
      Assert (Number (Parse ("""-inf""")) < Long_Float'First, "negative infinity");
      Assert (Text (Get (Parse ("{""empty"":""""}"), "empty")) = "", "empty string");
      Assert (Measure (11.0, 2.0, "t_dew_point", "ip", True) = 5.0, "solver IP");
      Assert (Measure (11.0, 2.0, "t_wet_bulb", "si", True) = 9.0, "solver SI");
      Assert (Measure (2.0, 1.0, "rel_hum", "si") = 0.5, "scale one");
      Assert (Measure (1.0e-7, 0.0, "hum_ratio", "si") = 1.0, "humidity floor");
      Assert (Measure (1.0e-9, 0.0, "vapor_pressure_deficit", "si") = 1.0, "pressure floor");
      Assert (Measure (0.0, 0.0, "pressure", "si") = 0.0, "zero denominator");
   end Test_Comparisons;

   procedure Test_Oracle (Config : Document) is
      Rows : constant Documents.Vector := Read_Rows
        ("tests/fixtures/oracle/sat_vap_pres.jsonl");
   begin
      --  Given oracle rows, when compared, then spec bounds reject wrong values.
      for Row of Rows loop
         for I in 1 .. Length (Row) loop
            if Key (Row, I) = "expected" then
               declare
                  Want : constant Long_Float := Number
                    (Get (Get (Row, "expected"), "sat_vap_pres"));
               begin
                  Assert (Matches (Row, Config, "sat_vap_pres", "sat_vap_pres", Want),
                    "equal oracle value");
                  Assert (not Matches (Row, Config, "sat_vap_pres", "sat_vap_pres", Want * 2.0),
                    "wrong oracle value");
               end;
            end if;
         end loop;
      end loop;
   end Test_Oracle;

   procedure Test_Parser is
      procedure Reject (Source : String) is
         Failed : Boolean := False;
      begin
         begin
            declare
               Doc : constant Document := Parse (Source);
            begin
               Assert (Length (Doc) = 0, "invalid JSON accepted");
            end;
         exception
            when Fixture_Error => Failed := True;
         end;
         Assert (Failed, "invalid JSON must fail: " & Source);
      end Reject;
      Row : constant Document := Parse
        ("{""error"": {""kind"": ""non_finite"", ""input"": ""x""}}");
   begin
      --  Given JSON syntax edges, when decoded, then valid values survive.
      Reject ("");
      Reject ("[1,]");
      Reject ("{""x"":}");
      Reject ("01");
      Reject ("1e");
      Reject ("1.");
      Reject ("true false");
      Reject ("# comment");
      Assert (Length (Parse (ASCII.HT & "[]" & ASCII.CR)) = 0, "JSON whitespace");
      Assert (Number (Parse ("-0")) = 0.0, "negative zero");
      Assert (Matches_Error (Row,
        (Length => 1, Kind => Ricemath_Psychro.Non_Finite, Input => "x")), "error value");
      Assert (not Matches_Error (Row,
        (Length => 1, Kind => Ricemath_Psychro.Out_Of_Range, Input => "x")), "error kind");
      Assert (not Matches_Error (Row,
        (Length => 1, Kind => Ricemath_Psychro.Non_Finite, Input => "y")), "error input");
   end Test_Parser;

   procedure Test_Math (Samples : Document; Bound : Long_Float) is
   begin
      --  Given Go math values, when helpers run, then fixture bounds hold.
      for I in 1 .. Length (Samples) loop
         declare
            Sample : constant Document := Item (Samples, I);
            X : constant Long_Float := Number (Get (Sample, "x"));
         begin
            Assert (Close (F64.Exp (X), Number (Get (Sample, "exp")), Bound), "exp");
            Assert (Close (F64.Ln (X), Number (Get (Sample, "ln")), Bound), "ln");
            Assert (Close (F64.Pow (X, 0.5), Number (Get (Sample, "pow")), Bound), "pow");
            Assert (Close (Long_Float (F32.Exp (Float (X))), Number (Get (Sample, "exp32")), Bound), "single exp");
            Assert (Close (Long_Float (F32.Pow (Float (X), 0.5)), Number (Get (Sample, "pow32")), Bound), "single pow");
            Assert (Close (Long_Float (F32.Ln (Float (X))), Number (Get (Sample, "ln32")), Bound), "single ln");
         end;
      end loop;
   end Test_Math;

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
      Assert (Long_Float (Length (Counts)) = Number
        (Get (Get (Load ("tests/fixtures/measurements.json"), "totals"), "files")), "fixture files");
      Test_Bad_Rows;
      Test_Parser;
      Test_Comparisons (Config);
      Test_Oracle (Config);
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
      Test_Math (Samples, Bound);
   end Run;
end Fixture_Checks;
