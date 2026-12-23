with Ada.Text_IO;
with Ricemath_Psychro.Inch_Pound;
with Ricemath_Psychro.Si_Units;

procedure Uncertain_Contract is
   package Si is new Ricemath_Psychro.Si_Units (Long_Float);
   package Ip is new Ricemath_Psychro.Inch_Pound (Long_Float);
   Plain : constant Si.Value := Si.Sat_Vap_Pres (25.0);
   Exact : constant Si.Measured_Result := Si.Sat_Vap_Pres ((25.0, 0.0));
   Near : constant Si.Measured_Result := Si.Sat_Vap_Pres ((200.0, 0.1));
   State : constant Ip.Measured_State :=
     Ip.Calc_From_Rel_Hum ((35.6, 0.0), (0.69, 0.0), (14.696, 0.0));
   Linked_State : constant Ip.Measured_State :=
     Ip.Calc_From_Rel_Hum ((77.0, 0.1), (0.5, 0.02), (14.696, 0.0));
   Limit_State : constant Ip.Measured_State :=
     Ip.Calc_From_Rel_Hum ((77.0, 0.0), (1.0, 0.01), (14.696, 0.0));
   Raised : Boolean := False;
   function Read_Value (Output : Ip.Measured_Result) return Long_Float is
     (Output.Value);
begin
   pragma Assert (Plain.Ok and then Exact.Available);
   pragma Assert (Plain.Data = Exact.Value and then Exact.Std_Dev = 0.0);
   pragma Assert (Near.Available and then Si.Image (Near) = "near_limit: t_dry_bulb");
   pragma Assert (State.Hum_Ratio.Available and then not State.T_Wet_Bulb.Available);
   begin
      Ada.Text_IO.Put_Line (Long_Float'Image (Read_Value (State.T_Wet_Bulb)));
   exception
      when Constraint_Error =>
         Raised := True;
   end;
   pragma Assert (Raised);
   pragma Assert (Linked_State.Rel_Hum.Available);
   pragma Assert (Linked_State.Rel_Hum.Std_Dev = 0.02);
   pragma Assert (Linked_State.Rel_Hum.Gradient (2) = 1.0);
   pragma Assert (Ip.Image (Limit_State.Rel_Hum) = "near_limit: rel_hum");
   Ada.Text_IO.Put_Line ("Ada plain literals, exact inputs, notes and unavailable access: passed");
end Uncertain_Contract;
