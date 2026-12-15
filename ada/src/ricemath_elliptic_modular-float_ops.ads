--  The float helpers of the Rust Float trait (src/float.rs). Math functions
--  come from Ada.Numerics.Generic_Elementary_Functions: no libm port. A result
--  can differ from Rust in the last bits; a test compares within the fixture
--  tolerance.

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Float_Ops with
    SPARK_Mode => Off  --  float arithmetic and NaN tests
is

   function Epsilon return Real;

   --  Real (V) for a value that Rust holds as an f64.
   function From_F64 (V : Long_Float) return Real;
   function To_F64 (X : Real) return Long_Float;

   function Is_Finite (X : Real) return Boolean;
   function Is_NaN (X : Real) return Boolean;

   function Abs_Of (X : Real) return Real;
   function Min (X, Y : Real) return Real;
   function Max (X, Y : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Exp (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Sin (X : Real) return Real;
   function Cos (X : Real) return Real;
   function Sinh (X : Real) return Real;
   function Cosh (X : Real) return Real;
   function Tanh (X : Real) return Real;
   function Asin (X : Real) return Real;
   function Atan (X : Real) return Real;

   --  The angle of the point (X, Y); the Rust call is Y.atan2 (X).
   function Atan2 (Y, X : Real) return Real;
   function Hypot (X, Y : Real) return Real;
   function Floor (X : Real) return Real;

   --  Rounds half away from zero, as the Rust round.
   function Round (X : Real) return Real;

   --  X * A + B. The switch -ffp-contract=off keeps the two roundings.
   function Mul_Add (X, A, B : Real) return Real;

   --  X * 2 ** N.
   function Scalbn (X : Real; N : Integer) return Real;

end Ricemath_Elliptic_Modular.Float_Ops;
