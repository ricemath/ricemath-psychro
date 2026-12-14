package body Ricemath_Psychro
  with SPARK_Mode => On
is

   function Kind_Name (Kind : Error_Kind) return String
   is (case Kind is
         when Out_Of_Range        => "out_of_range",
         when Inconsistent_Inputs => "inconsistent_inputs",
         when No_Convergence      => "no_convergence",
         when Non_Finite          => "non_finite");

   function What (Kind : Error_Kind) return String
   with Post => What'Result'Length <= 40;

   function What (Kind : Error_Kind) return String
   is (case Kind is
         when Out_Of_Range        => "is out of range",
         when Inconsistent_Inputs => "is inconsistent with the other inputs",
         when No_Convergence      => "did not give a converged solution",
         when Non_Finite          => "is not a finite number");

   function Image (N : Natural) return String
   with Post => Image'Result'Length <= 10;

   function Image (N : Natural) return String is
      Digit_Text : String (1 .. 10) := (others => '0');
      Rest       : Natural := N;
      Pos        : Positive := Digit_Text'Last;
   begin
      loop
         pragma Loop_Invariant (Pos in 1 .. Digit_Text'Last);
         pragma Loop_Variant (Decreases => Rest);
         Digit_Text (Pos) := Character'Val (Character'Pos ('0') + Rest mod 10);
         Rest := Rest / 10;
         exit when Rest = 0 or else Pos = 1;
         Pos := Pos - 1;
      end loop;
      return Digit_Text (Pos .. Digit_Text'Last);
   end Image;

   function Text (E : Error) return String
   is ("input `" & E.Input & "` " & What (E.Kind));

   function Text (E : Batch_Error) return String
   is ("length of `"
       & E.Argument
       & "` is "
       & Image (E.Found)
       & ", expected "
       & Image (E.Expected));

end Ricemath_Psychro;
