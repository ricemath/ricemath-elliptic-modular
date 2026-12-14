--  SPARK_Mode is Off: this unit holds float constants and float records.
generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Numeric
  with SPARK_Mode => Off
is

   --  A constant that Rust builds from an f64 is built from a Long_Float.
   C64_Theta_Q_Max : constant Long_Float := 0.6;

   --  The largest |q| of the theta functions (design point C9).
   Theta_Q_Max : constant Real := Real (C64_Theta_Q_Max);

   type Complex is record
      Re : Real;
      Im : Real;
   end record;

   --  The result of the reduction of tau: the point and the matrix.
   type Reduced is record
      Tau      : Complex;
      A, B     : Long_Long_Integer;
      C, D     : Long_Long_Integer;
      Eta_Root : Natural range 0 .. 23;
   end record;

end Ricemath_Elliptic_Modular.Numeric;
