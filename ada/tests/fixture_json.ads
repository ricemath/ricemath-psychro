with Ada.Containers.Indefinite_Vectors;
with Ada.Strings.Unbounded;
with Ricemath_Psychro;

--  Test-only JSONL reader and replay arithmetic use binary64 values.
package Fixture_JSON with SPARK_Mode => Off is
   type Document is new Ada.Strings.Unbounded.Unbounded_String;
   package Documents is new Ada.Containers.Indefinite_Vectors (Positive, Document);
   Fixture_Error : exception;
   function Parse (Source : String) return Document;
   function Load (Path : String) return Document;
   function Read_Rows (Path : String) return Documents.Vector;
   function Get (Value : Document; Name : String) return Document;
   function Item (Value : Document; Index : Positive) return Document;
   function Key (Value : Document; Index : Positive) return String;
   function Length (Value : Document) return Natural;
   function Text (Value : Document) return String;
   function Number (Value : Document) return Long_Float;
   function Close (Got, Want, Tolerance : Long_Float) return Boolean;
   function Measure
     (Got, Want : Long_Float; Quantity, Variant : String;
      Solver : Boolean := False) return Long_Float;
   function Matches_Error (Row : Document; Failure : Ricemath_Psychro.Error) return Boolean;
   function Matches
     (Row, Config : Document; Function_Name, Quantity : String;
      Got : Long_Float) return Boolean;
end Fixture_JSON;
