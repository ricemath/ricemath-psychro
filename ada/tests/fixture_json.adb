with Ada.Characters.Handling;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixture_JSON is
   use Ada.Strings.Unbounded;

   procedure Skip (S : String; P : in out Positive) is
   begin
      while P <= S'Last and then S (P) in ' ' | ASCII.HT | ASCII.LF | ASCII.CR loop
         P := P + 1;
      end loop;
   end Skip;

   procedure Need (S : String; P : in out Positive; C : Character) is
   begin
      Skip (S, P);
      if P > S'Last or else S (P) /= C then
         raise Fixture_Error with "expected '" & C & "' at column" & P'Image;
      end if;
      P := P + 1;
   end Need;

   procedure Scan_String (S : String; P : in out Positive) is
   begin
      Need (S, P, '"');
      while P <= S'Last and then S (P) /= '"' loop
         if S (P) < ' ' then
            raise Fixture_Error with "control character in string";
         elsif S (P) = '\' then
            P := P + 1;
            if P > S'Last or else S (P) not in '"' | '\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' | 'u' then
               raise Fixture_Error with "bad string escape";
            end if;
            if S (P) = 'u' then
               for I in 1 .. 4 loop
                  P := P + 1;
                  if P > S'Last or else S (P) not in '0' .. '9' | 'a' .. 'f' | 'A' .. 'F' then
                     raise Fixture_Error with "bad unicode escape";
                  end if;
               end loop;
            end if;
         end if;
         P := P + 1;
      end loop;
      Need (S, P, '"');
   end Scan_String;

   procedure Digits_At (S : String; P : in out Positive) is
      Start : constant Positive := P;
   begin
      while P <= S'Last and then S (P) in '0' .. '9' loop
         P := P + 1;
      end loop;
      if P = Start then
         raise Fixture_Error with "expected digits";
      end if;
   end Digits_At;

   procedure Scan_Number (S : String; P : in out Positive) is
   begin
      if S (P) = '-' then
         P := P + 1;
      end if;
      if P <= S'Last and then S (P) = '0' then
         P := P + 1;
      else
         Digits_At (S, P);
      end if;
      if P <= S'Last and then S (P) = '.' then
         P := P + 1;
         Digits_At (S, P);
      end if;
      if P <= S'Last and then S (P) in 'e' | 'E' then
         P := P + 1;
         if P <= S'Last and then S (P) in '+' | '-' then
            P := P + 1;
         end if;
         Digits_At (S, P);
      end if;
   end Scan_Number;

   procedure Scan (S : String; P : in out Positive; Depth : Natural := 0) is
      Closing : Character;
      Object : Boolean;
   begin
      Skip (S, P);
      if P > S'Last or else Depth > 64 then
         raise Fixture_Error with "missing value or excessive nesting";
      end if;
      case S (P) is
         when '"' => Scan_String (S, P);
         when '{' | '[' =>
            Object := S (P) = '{';
            Closing := (if Object then '}' else ']');
            P := P + 1;
            Skip (S, P);
            if P <= S'Last and then S (P) = Closing then
               P := P + 1;
               return;
            end if;
            loop
               if Object then
                  Scan_String (S, P);
                  Need (S, P, ':');
               end if;
               Scan (S, P, Depth + 1);
               Skip (S, P);
               exit when P > S'Last or else S (P) /= ',';
               P := P + 1;
               Skip (S, P);
            end loop;
            Need (S, P, Closing);
         when 't' | 'f' | 'n' =>
            declare
               Word : constant String :=
                 (case S (P) is when 't' => "true", when 'f' => "false", when others => "null");
            begin
               if P + Word'Length - 1 > S'Last or else S (P .. P + Word'Length - 1) /= Word then
                  raise Fixture_Error with "bad literal";
               end if;
               P := P + Word'Length;
            end;
         when '-' | '0' .. '9' => Scan_Number (S, P);
         when others => raise Fixture_Error with "bad value at column" & P'Image;
      end case;
   end Scan;

   function Parse (Source : String) return Document is
      P : Positive := Source'First;
      Start, Finish : Positive;
   begin
      Skip (Source, P);
      Start := P;
      Scan (Source, P);
      Finish := P;
      Skip (Source, P);
      if P <= Source'Last then
         raise Fixture_Error with "trailing text";
      end if;
      return Document'(To_Unbounded_String (Source (Start .. Finish - 1)));
   end Parse;

   function Is_Object (Value : Document) return Boolean is
     (Length (Unbounded_String (Value)) > 0 and then
      Element (Unbounded_String (Value), 1) = '{');

   function Text (Value : Document) return String is
      S : constant String := To_String (Unbounded_String (Value));
   begin
      if S'Length >= 2 and then S (S'First) = '"' then
         return S (S'First + 1 .. S'Last - 1);
      end if;
      return S;
   end Text;

   procedure Member
     (S : String; P : in out Positive; Name, Value : out Document) is
      Start : Positive;
   begin
      Skip (S, P);
      Name := Document (Null_Unbounded_String);
      if S (S'First) = '{' then
         Start := P;
         Scan_String (S, P);
         Name := Parse (S (Start .. P - 1));
         Need (S, P, ':');
      end if;
      Skip (S, P);
      Start := P;
      Scan (S, P);
      Value := Parse (S (Start .. P - 1));
      Skip (S, P);
      if P <= S'Last and then S (P) = ',' then
         P := P + 1;
      end if;
   end Member;

   function Select_Member
     (Value : Document; Index : Natural; Name : String; Return_Key : Boolean := False)
      return Document is
      S : constant String := To_String (Unbounded_String (Value));
      P : Positive := S'First + 1;
      K, V : Document;
      N : Natural := 0;
   begin
      if S'Length < 2 or else S (S'First) not in '{' | '[' then
         raise Fixture_Error with "expected container";
      end if;
      Skip (S, P);
      while P < S'Last loop
         Member (S, P, K, V);
         N := N + 1;
         if (Index > 0 and then N = Index) or else (Index = 0 and then Text (K) = Name) then
            return (if Return_Key then K else V);
         end if;
         Skip (S, P);
      end loop;
      raise Fixture_Error with "missing member " & Name & Index'Image;
   end Select_Member;

   function Get (Value : Document; Name : String) return Document is
     (Select_Member (Value, 0, Name));
   function Item (Value : Document; Index : Positive) return Document is
     (Select_Member (Value, Index, ""));
   function Key (Value : Document; Index : Positive) return String is
     (Text (Select_Member (Value, Index, "", True)));

   function Length (Value : Document) return Natural is
      S : constant String := To_String (Unbounded_String (Value));
      P : Positive := S'First + 1;
      K, V : Document;
      N : Natural := 0;
   begin
      Skip (S, P);
      while P < S'Last loop
         Member (S, P, K, V);
         N := N + 1;
         Skip (S, P);
      end loop;
      return N;
   end Length;

   function Load (Path : String) return Document is
      File : Ada.Text_IO.File_Type;
      Source : Unbounded_String;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Append (Source, Ada.Text_IO.Get_Line (File) & ASCII.LF);
      end loop;
      Ada.Text_IO.Close (File);
      return Parse (To_String (Source));
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Load;

   function Read_Rows (Path : String) return Documents.Vector is
      File : Ada.Text_IO.File_Type;
      Rows : Documents.Vector;
      Line : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            S : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line := Line + 1;
            if Line = 1 then
               if not Is_Object (Get (Parse (S), "header")) then
                  raise Fixture_Error with "missing header object";
               end if;
            elsif Ada.Strings.Fixed.Trim (S, Ada.Strings.Both) /= "" then
               declare
                  Row : constant Document := Parse (S);
               begin
                  if not Is_Object (Row) then
                     raise Fixture_Error with "expected row object";
                  end if;
                  Rows.Append (Row);
               end;
            end if;
         end;
      end loop;
      if Line = 0 then
         raise Fixture_Error with "missing header";
      end if;
      Ada.Text_IO.Close (File);
      return Rows;
   exception
      when E : others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise Fixture_Error with Path & ": line" & Line'Image & ": " &
           Ada.Exceptions.Exception_Message (E);
   end Read_Rows;

   function Number (Value : Document) return Long_Float is
      function From_Bits is new Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);
      S : constant String := Ada.Characters.Handling.To_Lower (Text (Value));
   begin
      if S = "nan" then
         return From_Bits (16#7FF8_0000_0000_0000#);
      elsif S = "inf" or else S = "+inf" or else S = "infinity" then
         return From_Bits (16#7FF0_0000_0000_0000#);
      elsif S = "-inf" or else S = "-infinity" then
         return From_Bits (16#FFF0_0000_0000_0000#);
      end if;
      return Long_Float'Value (S);
   exception
      when Constraint_Error => raise Fixture_Error with "not a number: " & S;
   end Number;

   function Close (Got, Want, Tolerance : Long_Float) return Boolean is
     (abs (Got - Want) <= Tolerance * abs Want);

   function Measure
     (Got, Want : Long_Float; Quantity, Variant : String;
      Solver : Boolean := False) return Long_Float is
      D : constant Long_Float := abs (Got - Want);
      Scale : Long_Float := 0.0;
   begin
      if D /= D then
         return Number (Parse ("""inf"""));
      end if;
      if Solver and then Quantity in "t_dew_point" | "t_wet_bulb" then
         return (if Variant = "ip" then D * 5.0 / 9.0 else D);
      end if;
      if Quantity in "hum_ratio" | "specific_hum" | "sat_hum_ratio" then
         Scale := 1.0e-7;
      elsif Quantity = "vapor_pressure_deficit" then
         Scale := 1.0e-9;
      elsif Quantity in "t_dry_bulb" | "t_dew_point" | "t_wet_bulb" | "t_celsius" |
        "t_kelvin" | "t_fahrenheit" | "t_rankine" | "rel_hum" | "degree_of_saturation" |
        "sat_air_enthalpy" | "dry_air_enthalpy" | "moist_air_enthalpy" | "enthalpy" |
        "standard_atm_temperature"
      then
         Scale := 1.0;
      end if;
      return (if abs Want + Scale > 0.0 then D / (abs Want + Scale) else D);
   end Measure;

   function Matches_Error (Row : Document; Failure : Ricemath_Psychro.Error) return Boolean is
      Expected : constant Document := Get (Row, "error");
   begin
      return Text (Get (Expected, "kind")) = Ricemath_Psychro.Kind_Name (Failure.Kind)
        and then Text (Get (Expected, "input")) = Failure.Input;
   end Matches_Error;

   function Matches
     (Row, Config : Document; Function_Name, Quantity : String;
      Got : Long_Float) return Boolean is
      Route : constant String := Text (Get (Row, "route"));
      Want : constant Long_Float := Number (Get (Get (Row, "expected"), Quantity));
      Spec : constant Document := Get (Get (Config, "functions"), Function_Name);
      Tolerance : Long_Float;
   begin
      if Route = "T" then
         declare
            Tol : constant Document := Get (Row, "tolerance");
         begin
            for I in 1 .. Length (Tol) loop
               if Key (Tol, I) = "rel" then
                  return abs (Got - Want) <= Number (Get (Tol, "rel")) * abs Want;
               end if;
            end loop;
            return abs (Got - Want) <= Number (Get (Tol, "abs"));
         end;
      end if;
      Tolerance := Number (Get (Get (Spec, "tol"), Route));
      return Measure (Got, Want, Quantity, Text (Get (Row, "variant")),
        Text (Get (Spec, "solver")) = "true") <= Tolerance;
   end Matches;
end Fixture_JSON;
