with Ada.Characters.Latin_1;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Example_Run;

package body Doc_Checks is

   use Ada.Strings.Unbounded;
   use AUnit.Assertions;

   Page : constant String := "docs/ada.md";
   LF   : constant Character := Ada.Characters.Latin_1.LF;

   function Read (Path : String) return String is
      File   : Ada.Text_IO.File_Type;
      Result : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Result, Ada.Text_IO.Get_Line (File) & LF);
      end loop;
      Ada.Text_IO.Close (File);
      return To_String (Result);
   end Read;

   --  The text between a marker line and the fence after it.
   function Block (Text, Marker : String) return String is
      Start : constant Natural := Ada.Strings.Fixed.Index (Text, Marker);
      Open  : constant Natural :=
        Ada.Strings.Fixed.Index (Text, LF, Start + Marker'Length + 1);
      Close : constant Natural :=
        Ada.Strings.Fixed.Index (Text, "```" & LF, Open + 1);
   begin
      Assert (Start > 0 and then Close > Open, "block missing: " & Marker);
      return Text (Open + 1 .. Close - 1);
   end Block;

   --  Name the first line of Want that differs from Got.
   procedure Same_Lines (Want, Got, Label : String) is
      Line  : Positive := 1;
      First : Positive := Want'First;
   begin
      for I in Want'Range loop
         if Want (I) = LF then
            Assert
              (I <= Got'Last and then Got (First .. I) = Want (First .. I),
               Label & ": line" & Line'Image & " differs: "
               & Want (First .. I - 1));
            Line := Line + 1;
            First := I + 1;
         end if;
      end loop;
      Assert (Want = Got, Label & ": length differs");
   end Same_Lines;

   procedure Example_Matches_Page
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Text : constant String := Read (Page);
   begin
      Same_Lines
        (Block (Text, "<!-- example code -->"),
         Read ("ada/examples/example_run.adb"),
         "example code");
      Same_Lines
        (Block (Text, "<!-- example output -->"),
         Example_Run.Output,
         "example output");
   end Example_Matches_Page;

   procedure Every_Function_Is_On_Page
     (T : in out AUnit.Test_Cases.Test_Case'Class)
   is
      pragma Unreferenced (T);
      Text  : constant String := Read (Page);
      Units : constant array (1 .. 4) of Unbounded_String :=
        [To_Unbounded_String ("si_units"),
         To_Unbounded_String ("si_units_32"),
         To_Unbounded_String ("inch_pound"),
         To_Unbounded_String ("inch_pound_32")];
      Count : Natural := 0;
   begin
      for U of Units loop
         declare
            Spec : constant String :=
              Read ("ada/src/ricemath_psychro-" & To_String (U) & ".ads");
            Pos  : Natural := 1;
         begin
            loop
               Pos := Ada.Strings.Fixed.Index (Spec, LF & "   function ", Pos);
               exit when Pos = 0;
               Pos := Pos + 13;
               declare
                  Stop : Natural := Pos;
               begin
                  while Spec (Stop) not in ' ' | LF loop
                     Stop := Stop + 1;
                  end loop;
                  Count := Count + 1;
                  Assert
                    (Ada.Strings.Fixed.Index
                       (Text, LF & "### " & Spec (Pos .. Stop - 1) & LF)
                     > 0,
                     Spec (Pos .. Stop - 1) & " has no section in " & Page);
               end;
            end loop;
         end;
      end loop;
      Assert (Count > 100, "the spec scan found too few functions");
   end Every_Function_Is_On_Page;

   procedure Check (Text, Field : String) is
   begin
      Assert
        (Ada.Strings.Fixed.Index (Text, LF & Field) > 0, "missing: " & Field);
   end Check;

   procedure Alire_Fields (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Text : constant String := Read ("ada/alire.toml");
      Key  : constant String := LF & "description = """;
      Pos  : constant Natural := Ada.Strings.Fixed.Index (Text, Key);
      Stop : constant Natural :=
        Ada.Strings.Fixed.Index (Text, """" & LF, Pos + Key'Length);
   begin
      Assert (Pos > 0, "description missing");
      Assert (Stop - Pos - Key'Length + 1 <= 72, "description over 72");
      Check (Text, "long-description = """"");
      Check (Text, "website = ""https://ricemath.com/psychro""");
      Check (Text, "authors = [""Kevin J. Rice""]");
      Check (Text, "maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Check (Text, "maintainers-logins = [""justanyone""]");
      Check (Text, "licenses = ");
      Check (Text, "tags = [");
      Assert
        (Ada.Strings.Fixed.Index (Text, "https://ricemath.com/psychro") > 0,
         "link missing");
   end Alire_Fields;

end Doc_Checks;
