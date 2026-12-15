--  The complex type and its operations (src/complex.rs, src/error.rs).
--  Same formulas and order of operations as Rust. Each part is a Real.

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Complex_Ops with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is

   package Num is new Ricemath_Elliptic_Modular.Numeric (Real);
   subtype Complex is Num.Complex;

   type Complex_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Complex;

         when False =>
            Err : Error;
      end case;
   end record;

   function Is_Finite (Z : Complex) return Boolean;

   --  Invalid_Input Name when a part is not finite.
   function Check_Finite_C (Name : String; Z : Complex) return Complex_Result;

   --  No_Value when a part is not finite.
   function Value_C (Z : Complex) return Complex_Result;

   function "+" (L, R : Complex) return Complex;
   function "-" (L, R : Complex) return Complex;
   function "-" (Z : Complex) return Complex;
   function "*" (L, R : Complex) return Complex;

   --  Smith division by the larger part, as src/complex.rs.
   function "/" (L, R : Complex) return Complex;

   function Scale (Z : Complex; K : Real) return Complex;
   function Abs_C (Z : Complex) return Real;
   function Arg (Z : Complex) return Real;
   function Exp (Z : Complex) return Complex;

   --  The principal root. Im keeps the sign of a negative zero.
   function Sqrt (Z : Complex) return Complex;

end Ricemath_Elliptic_Modular.Complex_Ops;
