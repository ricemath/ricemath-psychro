with Ada.Text_IO;
with Interfaces.C;
with Ricemath_Psychro.Si_Units;
with System;

procedure Nonfinite_Uncertain is
   package Si is new Ricemath_Psychro.Si_Units (Long_Float);
   use type Interfaces.C.int;
   function Scan (Text, Format, Output : System.Address) return Interfaces.C.int
     with Import, Convention => C, External_Name => "sscanf";
   Text : aliased Interfaces.C.char_array := Interfaces.C.To_C ("nan");
   Format : aliased Interfaces.C.char_array := Interfaces.C.To_C ("%lf");
   Input : Si.Measured := (25.0, 0.0);
   Parsed : Interfaces.C.int;
   Output : Si.Measured_Result;
begin
   Parsed := Scan (Text'Address, Format'Address, Input.Std_Dev'Address);
   pragma Assert (Parsed = 1);
   Output := Si.Sat_Vap_Pres (Input);
   pragma Assert (not Output.Available);
   pragma Assert (Si.Image (Output) = "bad_std_dev: std_dev t_dry_bulb");
   Text := Interfaces.C.To_C ("inf");
   Parsed := Scan (Text'Address, Format'Address, Input.Std_Dev'Address);
   pragma Assert (Parsed = 1);
   Output := Si.Sat_Vap_Pres (Input);
   pragma Assert (not Output.Available);
   pragma Assert (Si.Image (Output) = "bad_std_dev: std_dev t_dry_bulb");
   Ada.Text_IO.Put_Line ("Ada nonfinite deviations return named errors: passed");
end Nonfinite_Uncertain;
