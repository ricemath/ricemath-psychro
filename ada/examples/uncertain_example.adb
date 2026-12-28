with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Psychro;
with Ricemath_Psychro.Si_Units;

procedure Main is

   package Si is new Ricemath_Psychro.Si_Units (Long_Float);

   function Show (X : Long_Float; Aft : Natural) return String is
      Text : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (Text, X, Aft => Aft, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Show;

   Pws : constant Si.Measured_Result :=
     Si.Sat_Vap_Pres (Si.Measured'(25.0, 0.1));
begin
   if Pws.Available then
      Ada.Text_IO.Put_Line
        ("saturation pressure " & Show (Pws.Value, 2) & " Pa, standard deviation "
         & Show (Pws.Std_Dev, 2) & " Pa");
   else
      Ada.Text_IO.Put_Line ("error: " & Si.Image (Pws));
   end if;
end Main;
