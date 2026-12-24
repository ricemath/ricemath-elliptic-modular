with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Elliptic_Modular.Float_Ops
  with SPARK_Mode => Off
is

   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);

   function Epsilon return Real
   is (Real'Model_Epsilon);

   function From_F64 (V : Long_Float) return Real
   is (Real (V));

   function To_F64 (X : Real) return Long_Float
   is (Long_Float (X));

   function Is_Finite (X : Real) return Boolean
   is (X >= Real'First and then X <= Real'Last);

   --  An infinity passes one of the two tests; a NaN passes none.
   function Is_NaN (X : Real) return Boolean
   is (not (X >= Real'First or else X <= Real'Last));

   function Abs_Of (X : Real) return Real
   is (abs X);

   function Min (X, Y : Real) return Real is
   begin
      return (if X < Y then X else Y);
   end Min;

   function Max (X, Y : Real) return Real is
   begin
      return (if X > Y then X else Y);
   end Max;

   function Sqrt (X : Real) return Real is
   begin
      return Fn.Sqrt (X);
   end Sqrt;

   function Exp (X : Real) return Real is
   begin
      return Fn.Exp (X);
   end Exp;

   function Ln (X : Real) return Real is
   begin
      return Fn.Log (X);
   end Ln;

   function Sin (X : Real) return Real is
   begin
      return Fn.Sin (X);
   end Sin;

   function Cos (X : Real) return Real is
   begin
      return Fn.Cos (X);
   end Cos;

   function Sinh (X : Real) return Real is
   begin
      return Fn.Sinh (X);
   end Sinh;

   function Cosh (X : Real) return Real is
   begin
      return Fn.Cosh (X);
   end Cosh;

   function Tanh (X : Real) return Real is
   begin
      return Fn.Tanh (X);
   end Tanh;

   function Asin (X : Real) return Real is
   begin
      return Fn.Arcsin (X);
   end Asin;

   function Atan (X : Real) return Real is
   begin
      return Fn.Arctan (X);
   end Atan;

   function Atan2 (Y, X : Real) return Real is
   begin
      if X = 0.0 and then Y = 0.0 then
         return 0.0;  --  Arctan (0, 0) raises Argument_Error in Ada

      end if;
      return Fn.Arctan (Y, X);
   end Atan2;

   --  The larger value scales the smaller, so the squares do not overflow.
   function Hypot (X, Y : Real) return Real is
      A                 : constant Real := abs X;
      B                 : constant Real := abs Y;
      Big, Small, Ratio : Real;
   begin
      if A >= B then
         Big := A;
         Small := B;
      else
         Big := B;
         Small := A;
      end if;
      if Big = 0.0 or else not Is_Finite (Big) then
         return Big;
      end if;
      Ratio := Small / Big;
      return Big * Fn.Sqrt (1.0 + Ratio * Ratio);
   end Hypot;

   function Floor (X : Real) return Real
   is (Real'Floor (X));

   function Round (X : Real) return Real
   is (Real'Rounding (X));

   function Mul_Add (X, A, B : Real) return Real
   is (X * A + B);

   function Scalbn (X : Real; N : Integer) return Real
   is (Real'Scaling (X, N));

end Ricemath_Elliptic_Modular.Float_Ops;
