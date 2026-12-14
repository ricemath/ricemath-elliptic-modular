--  SPARK_Mode is Off: these helpers require IEEE float arithmetic.
generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Floats with SPARK_Mode => Off is
   Epsilon : constant Real := 2.0 ** (1 - Real'Machine_Mantissa);
   function Is_Nan (X : Real) return Boolean is (X /= X);
   function Is_Finite (X : Real) return Boolean is
     (X >= Real'First and then X <= Real'Last);
   function Minimum (X, Y : Real) return Real is
     (if X < Y then X else Y);
   function Maximum (X, Y : Real) return Real is
     (if X > Y then X else Y);
   function Round (X : Real) return Real;
   function Scalbn (X : Real; Exponent : Integer) return Real;
end Ricemath_Elliptic_Modular.Floats;
