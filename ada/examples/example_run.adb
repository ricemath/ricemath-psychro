with Ada.Long_Float_Text_IO;
with Ada.Strings.Fixed;
with Ricemath_Psychro;
with Ricemath_Psychro.Si_Units;

package body Example_Run is

   package Si is new Ricemath_Psychro.Si_Units (Long_Float);

   function Show (V : Si.Value; Aft : Natural) return String is
      Text : String (1 .. 24);
   begin
      if not V.Ok then
         return "error: " & Ricemath_Psychro.Text (V.Failure);
      end if;
      Ada.Long_Float_Text_IO.Put (Text, V.Data, Aft => Aft, Exp => 0);
      return Ada.Strings.Fixed.Trim (Text, Ada.Strings.Both);
   end Show;

   function Output return String is
      LF  : constant Character := ASCII.LF;
      Pws : constant Si.Value := Si.Sat_Vap_Pres (25.0);
      W   : constant Si.Value :=
        Si.Hum_Ratio_From_Rel_Hum (25.0, 0.5, 101_325.0);
      Bad : constant Si.Value := Si.Vap_Pres_From_Rel_Hum (25.0, 1.5);
   begin
      return
        "saturation pressure " & Show (Pws, 2) & " Pa" & LF
        & "humidity ratio " & Show (W, 6) & " kg/kg" & LF
        & Show (Bad, 0) & LF;
   end Output;

end Example_Run;
