with Ricemath_Elliptic_Modular.Modular_Group;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Eta with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Group is new Ricemath_Elliptic_Modular.Modular_Group (Real);
   package Cx renames Group.Cx;
   subtype Complex is Cx.Complex;
   subtype Result is Cx.Complex_Result;
   --  The argument tau is dimensionless, with Im tau>0.
   --  eta(tau)=exp(i*pi*t/12)*prod(1-q**n)*exp(i*pi*r/12)**(-1)/sqrt(s),
   --  with t the reduced point, q=exp(2*i*pi*t), r the 24th root index
   --  and s=c*tau+d. The product stops at |q**n|<=eps/64.
   --  Errors: those of Reduce_Tau; No_Convergence at 64 terms;
   --  No_Value when a part of the value is not finite.
   function Dedekind_Eta (Tau : Complex) return Result;
   --  E2(tau)=(1-24*sum(n*q**n/(1-q**n))+6*i*c/(pi)*s)/s**2 on the
   --  reduced point; s=c*tau+d. Dimensionless. The series stops at
   --  n*|q**n|<=eps/64. Errors follow Dedekind_Eta.
   function Eisenstein_E2 (Tau : Complex) return Result;
end Ricemath_Elliptic_Modular.Eta;
