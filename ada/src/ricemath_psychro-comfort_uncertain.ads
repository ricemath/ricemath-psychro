--  The comfort indices and air processes for numbers with an uncertainty.
--  Port of the _u functions of src/comfort.rs and src/process.rs. The inputs
--  are independent. The value is the value of the plain function. The
--  standard deviation is first order: the comfort functions use the formula
--  derivative and add Fit_Uncertainty in quadrature; the processes use
--  central differences (step 1.0e-6 of the input, at least 1.0e-8 or
--  100 * Real'Model_Epsilon, the larger). The processes use the inch-pound
--  units of Ricemath_Psychro.Process. Each function returns a value: a result
--  or an Error, never an exception.

generic
   type Real is digits <>;
package Ricemath_Psychro.Comfort_Uncertain with SPARK_Mode => Off is

   type Measured is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   type Estimate is record
      Value   : Real := 0.0;
      Std_Dev : Real := 0.0;
   end record;

   type Result (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Estimate;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   --  Fit_Uncertainty is in the unit of the result (0.0 for none). Errors:
   --  those of the plain function; out_of_range for a Fit_Uncertainty or a
   --  Std_Dev that is negative, infinite or NaN (input fit_uncertainty or the
   --  name of the input).
   function Heat_Index_F_U
     (T_F, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result;
   function Heat_Index_C_U
     (T_C, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result;
   function Wind_Chill_F_U
     (T_F, V_Mph : Measured; Fit_Uncertainty : Real) return Result;
   function Wind_Chill_C_U
     (T_C, V_Kmh : Measured; Fit_Uncertainty : Real) return Result;
   function Humidex_U
     (T_C, Dew_Point_C : Measured; Fit_Uncertainty : Real) return Result;
   function Humidex_From_Rh_U
     (T_C, Rel_Hum : Measured; Fit_Uncertainty : Real) return Result;

   type Mix_U is record
      Dry_Air_Flow : Estimate;
      T_Dry_Bulb   : Estimate;
      Hum_Ratio    : Estimate;
      Enthalpy     : Estimate;
      Rel_Hum      : Estimate;
      Fog          : Boolean := False;
   end record;

   type Mix_Result_U (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Mix_U;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   type Coil_U is record
      Condensate_Flow     : Estimate;
      Total               : Estimate;
      Sensible            : Estimate;
      Latent              : Estimate;
      Sensible_Heat_Ratio : Estimate;
   end record;

   type Coil_Result_U (Ok : Boolean := False) is record
      case Ok is
         when True =>
            Data : Coil_U;

         when False =>
            Failure : Error (Length => Max_Name);
      end case;
   end record;

   --  Mix_Streams_U: the pressure is exact (psi). Errors: those of
   --  Process.Mix_Streams, or a bad Std_Dev.
   function Mix_Streams_U
     (M1, T1, W1, M2, T2, W2 : Measured; Pressure : Real) return Mix_Result_U;
   --  Coil_Loads_U: errors of Process.Coil_Loads, or a bad Std_Dev.
   function Coil_Loads_U
     (M, T_In, W_In, T_Out, W_Out, T_Condensate : Measured)
      return Coil_Result_U;

end Ricemath_Psychro.Comfort_Uncertain;
