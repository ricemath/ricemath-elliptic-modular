--  Numbers with an uncertainty. An overload of each function, with the plain
--  name, takes Measured numbers (Value, Std_Dev) in the order of the plain
--  function. The work is done by the C functions with the ending _propagate:
--  link the C library with the program. A plain call does not change.

package Ricemath_Elliptic_Modular.Uncertain
  with SPARK_Mode => Off  --  The calls go to the C library.
is
   type Measured is record
      Value   : Long_Float;
      Std_Dev : Long_Float := 0.0;
   end record;

   type Gradient_Array is array (1 .. 4) of Long_Float;

   type Matrix is array (Positive range <>, Positive range <>) of Long_Float;

   No_Correlation : constant Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];
   --  The default: the identity matrix (inputs not correlated).

   Unavailable : exception;
   --  Raised to read the value of an output that is unavailable, or of a
   --  failed call.

   --  Note: 0 nothing to report; else kind + 256 * (input position + 1).
   --  Kind 1 near_limit: the result is valid. Kind 2 unavailable.
   Note_Near_Limit  : constant := 1;
   Note_Unavailable : constant := 2;

   type Output is private;
   --  Status 0 is success; a near_limit note gives status 0.
   function Status (O : Output) return Integer;
   function Note (O : Output) return Integer;
   function Gradient (O : Output) return Gradient_Array;
   function Value (O : Output) return Long_Float;
   function Std_Dev (O : Output) return Long_Float;
   function Image (Note : Integer) return String;
   --  The text of a note (from the C library).
   function Image (O : Output) return String;

   type Triple_Output is record
      Sn, Cn, Dn : Output;
   end record;

   function Ellipk
     (M : Measured; Corr : Matrix := No_Correlation) return Output;
   function Ellipe
     (M : Measured; Corr : Matrix := No_Correlation) return Output;
   function Ellipf
     (Phi : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Ellipe_Incomplete
     (Phi : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Ellippi
     (N : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Ellippi_Incomplete
     (N    : Measured;
      Phi  : Measured;
      M    : Measured;
      Corr : Matrix := No_Correlation) return Output;
   function Carlson_RF
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output;
   function Carlson_RD
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output;
   function Carlson_RC
     (X : Measured; Y : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Carlson_RJ
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      P    : Measured;
      Corr : Matrix := No_Correlation) return Output;
   function Carlson_RG
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output;
   function Nome (M : Measured; Corr : Matrix := No_Correlation) return Output;
   function Parameter_From_Nome
     (Q : Measured; Corr : Matrix := No_Correlation) return Output;
   function Jacobi_Sn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Cn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Dn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Am
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Epsilon
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Zeta
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Sn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Cn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Dn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Arcsn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Arccn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Arcdn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output;
   function Jacobi_Sn_Cn_Dn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Triple_Output;
   function Jacobi_Sn_Cn_Dn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Triple_Output;

private

   type Output is record
      Code      : Integer := 0;
      Kind_Note : Integer := 0;
      Val       : Long_Float := 0.0;
      SD        : Long_Float := 0.0;
      Grad      : Gradient_Array := [others => 0.0];
   end record;

end Ricemath_Elliptic_Modular.Uncertain;
