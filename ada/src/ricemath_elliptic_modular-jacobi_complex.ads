with Ricemath_Elliptic_Modular.Complex_Ops;
with Ricemath_Elliptic_Modular.Jacobi;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Jacobi_Complex with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Cx is new Ricemath_Elliptic_Modular.Complex_Ops (Real);
   package Real_Jacobi is new Ricemath_Elliptic_Modular.Jacobi (Real);
   subtype Complex is Cx.Complex;
   subtype Result is Cx.Complex_Result;
   type Triple_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Sn, Cn, Dn : Complex;

         when False =>
            Err : Error;
      end case;
   end record;
   --  The argument z=x+iy and the parameter m=k**2 are dimensionless.
   --  Invalid_Input "m": m not finite or outside [0,1], checked first.
   --  Invalid_Input "z": a part of z is not finite.
   --  No_Value: the denominator is zero (a pole) or a part is not finite.
   --  No_Convergence: a real Landen iteration reached its 30-entry limit.
   --  With (s,c,d) at (x|m) and (s1,c1,d1) at (y|1-m), den=c1**2+m*s**2*s1**2,
   --  sn=(s*d1+i*c*d*s1*c1)/den, cn=(c*c1-i*s*d*s1*d1)/den and
   --  dn=(d*c1*d1-i*m*s*c*s1)/den. Each part is divided on its own.
   function Jacobi_Sn_Cn_Dn_Complex
     (Z : Complex; M : Real) return Triple_Result;
   --  sn(z|m). Units and errors follow Jacobi_Sn_Cn_Dn_Complex.
   function Jacobi_Sn_Complex (Z : Complex; M : Real) return Result;
   --  cn(z|m). Units and errors follow Jacobi_Sn_Cn_Dn_Complex.
   function Jacobi_Cn_Complex (Z : Complex; M : Real) return Result;
   --  dn(z|m). Units and errors follow Jacobi_Sn_Cn_Dn_Complex.
   function Jacobi_Dn_Complex (Z : Complex; M : Real) return Result;
end Ricemath_Elliptic_Modular.Jacobi_Complex;
