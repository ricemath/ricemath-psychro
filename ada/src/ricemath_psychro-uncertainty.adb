with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Interfaces.C.Strings;
with Ricemath_Psychro.Differentials;
with Ricemath_Psychro.C_Propagation;

package body Ricemath_Psychro.Uncertainty is
   use type Interfaces.C.int;
   package D is new Differentials (Long_Float, Unit_System);
   function Note_Text
     (Note : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
   renames C_Propagation.Note_Text;
   function Kind_Text
     (Kind : Interfaces.C.int) return Interfaces.C.Strings.chars_ptr
   renames C_Propagation.Kind_Text;
   function Input_Name (Name : String; Position : Natural) return String is
      First : Positive := Name'First;
      Last  : Natural;
   begin
      goto Done;
      <<Done>> null;
      for I in 1 .. Position loop
         Last := Ada.Strings.Fixed.Index (Name (First .. Name'Last), ",");
         if I = Position then
            return Name (First .. (if Last = 0 then Name'Last else Last - 1));
         end if;
         First := Last + 1;
      end loop;
      return "";
   end Input_Name;
   function Image (Output : Result) return String is
   begin
      if Output.Status /= 0 or else not Output.Available then
         return Ada.Strings.Fixed.Trim (Output.Reason, Ada.Strings.Both);
      elsif Output.Note mod 256 = 1 and then Output.Note / 256 > 0 then
         return
           "near_limit: "
           & Ada.Strings.Fixed.Trim (Output.Input_Name, Ada.Strings.Both);
      end if;
      return Interfaces.C.Strings.Value (Note_Text (Output.Note));
   end Image;
   function Failure_Text (Kind : Interfaces.C.int) return String
   is (if Kind = 6
       then "bad_std_dev: std_dev"
       elsif Kind = 7
       then "bad_correlation"
       elsif Kind = 8
       then "unavailable: jump at formula seam"
       else Interfaces.C.Strings.Value (Kind_Text (Kind)));
   function Identity (J, K : Positive) return Long_Float
   is (if J = K then 1.0 else 0.0);
   function Apply
     (Call    : Handler;
      Name    : String;
      Inputs  : Input_Array;
      Nominal : Vector;
      Indices : Index_Array;
      Links   : Correlation := Independent) return Results
   is
      N             : constant Positive := Inputs'Length;
      M             : constant Positive := Nominal'Length;
      type C_Array is array (Positive range <>) of aliased C_Real
      with Convention => C;
      type Notes_Array is array (Positive range <>) of aliased Interfaces.C.int
      with Convention => C;
      V, S          : C_Array (1 .. N);
      R             : C_Array (1 .. N * N);
      Ov, Os        : C_Array (1 .. M);
      Notes         : Notes_Array (1 .. M);
      G             : C_Array (1 .. M * N);
      R_Address     : Standard.System.Address := Standard.System.Null_Address;
      Code          : Interfaces.C.int;
      Answer        : Results (1 .. M);
      X             : D.Vector := [others => 0.0];
      Native        : D.Matrix;
      Variance      : Long_Float;
      Separator     : constant Natural := Ada.Strings.Fixed.Index (Name, ":");
      Function_Name : constant String := Name (Name'First .. Separator - 1);
      Input_Names   : constant String := Name (Separator + 1 .. Name'Last);
      procedure Fail (Text : String) is
      begin
         for Output of Answer loop
            Output := (Available => False, Status => Code, others => <>);
            Output.Reason (1 .. Text'Length) := Text;
         end loop;
      end Fail;
   begin
      if Call = null then
         Code := 5;
         Fail ("uncertainty C library is not linked");
         return Answer;
      end if;
      if Links'Length (1) /= 0 then
         if Links'Length (1) /= N or else Links'Length (2) /= N then
            Code := 7;
            Fail ("bad_correlation: wrong dimensions");
            return Answer;
         end if;
         for I in 1 .. N loop
            for J in 1 .. N loop
               R ((I - 1) * N + J) :=
                 C_Real
                   (Links (Links'First (1) + I - 1, Links'First (2) + J - 1));
            end loop;
         end loop;
         R_Address := R'Address;
      end if;
      for I in 1 .. N loop
         V (I) := C_Real (Inputs (Inputs'First + I - 1).Value);
         S (I) := C_Real (Inputs (Inputs'First + I - 1).Std_Dev);
         X (I) := Long_Float (V (I));
      end loop;
      Code :=
        Call
          (V'Address,
           S'Address,
           R_Address,
           Ov'Address,
           Os'Address,
           Notes'Address,
           G'Address);
      if Code /= 0 then
         declare
            Text : constant String := Failure_Text (Code mod 256);
         begin
            Fail (Text & " " & Input_Name (Input_Names, Natural (Code / 256)));
         end;
         return Answer;
      end if;
      --  C compares every combination of nearby seam sides. Native Ada
      --  derivatives are used away from those neighborhoods.
      Native := [others => [others => 0.0]];
      if (for some E of S => E /= 0.0) then
         Native := D.Evaluate (Function_Name, X);
      end if;
      for I in 1 .. M loop
         if Notes (I) mod 256 = 2 then
            Answer (I) :=
              (Available => False, Note => Notes (I), others => <>);
            declare
               Text : constant String :=
                 Interfaces.C.Strings.Value (Note_Text (Notes (I)));
            begin
               Answer (I).Reason (1 .. Text'Length) := Text;
            end;
         else
            Answer (I) :=
              (Available => True,
               Note      => Notes (I),
               Value     => Nominal (Nominal'First + I - 1),
               Std_Dev   => Real (Os (I)),
               others    => <>);
            for J in 1 .. N loop
               Answer (I).Gradient (J) := Real (G ((I - 1) * N + J));
            end loop;
            if Notes (I) = 0 then
               Variance := 0.0;
               for J in 1 .. N loop
                  Answer (I).Gradient (J) :=
                    (if S (J) = 0.0
                     then 0.0
                     else Real (Native (Indices (I)) (J)));
                  for K in 1 .. N loop
                     Variance :=
                       Variance
                       + Native (Indices (I)) (J)
                         * Native (Indices (I)) (K)
                         * Long_Float (S (J))
                         * Long_Float (S (K))
                         * (if Links'Length (1) = 0
                            then Identity (J, K)
                            else Long_Float (R ((J - 1) * N + K)));
                  end loop;
               end loop;
               Answer (I).Std_Dev :=
                 Real
                   (Ada.Numerics.Long_Elementary_Functions.Sqrt
                      (Long_Float'Max (Variance, 0.0)));
            end if;
            declare
               Text : constant String :=
                 Input_Name (Input_Names, Natural (Notes (I) / 256));
            begin
               Answer (I).Input_Name (1 .. Text'Length) := Text;
            end;
         end if;
      end loop;
      return Answer;
   end Apply;
end Ricemath_Psychro.Uncertainty;
