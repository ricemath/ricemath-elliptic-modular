with Ricemath_Elliptic_Modular.Complex_Ops;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Modular_Group with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Cx is new Ricemath_Elliptic_Modular.Complex_Ops (Real);
   subtype Complex is Cx.Complex;
   subtype Reduced is Cx.Num.Reduced;
   type Reduce_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Reduced;

         when False =>
            Err : Error;
      end case;
   end record;
   --  A signed integer as a float: the nearest value, in one rounding.
   function Matrix_Float (V : Long_Long_Integer) return Long_Float;
   --  A float as a signed integer: the part before the point. A NaN and a
   --  value of modulus below 1 give 0. A value past the range saturates.
   function Matrix_Integer (V : Long_Float) return Long_Long_Integer;
   --  c*tau+d for the matrix of R. Dimensionless. No error.
   function Automorphy_Factor (R : Reduced; Tau : Complex) return Complex;
   --  The reduction of tau to the fundamental domain, in at most
   --  Reduce_Max_Steps steps. The matrix (a b; c d) has a*d-b*c=1, with
   --  c>0 or c=0 and d=1; the point is (a*tau+b)/(c*tau+d) and Eta_Root
   --  is the index r in 0..23 of the 24th root of unity exp(i*pi*r/12).
   --  Invalid_Input "tau": a part is not finite, or Im tau<=0.
   --  Unsupported "tau": a matrix entry is not exact in Real.
   --  No_Convergence: the step limit was reached.
   --  No_Value: the reduced point is not finite.
   function Reduce_Tau (Tau : Complex) return Reduce_Result;
end Ricemath_Elliptic_Modular.Modular_Group;
