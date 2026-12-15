with Ricemath_Elliptic_Modular.Complete;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Nome with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Comp is new Ricemath_Elliptic_Modular.Complete (Real);
   subtype Result is Comp.Result;
   --  q(m)=exp(-pi*K(1-m)/K(m)); m and q are dimensionless. Exact at 0 and 1.
   --  For m<=1/2 a series in lambda is used, else the AGM form.
   --  Errors: Invalid_Input "m" if m is not finite or not in [0,1];
   --  No_Convergence if an AGM fails; No_Value if q is not finite.
   function Nome (M : Real) return Result;
   --  m(q)=(theta2(0,q)/theta3(0,q))**4=16*q*(s2/s3)**4, dimensionless.
   --  Exact 0 at q=0 and exact 1 at q>=0.9.
   --  Errors: Invalid_Input "q" if q is not finite or not in [0,1];
   --  No_Convergence after 60 terms; No_Value if m is not finite.
   function Parameter_From_Nome (Q : Real) return Result;
end Ricemath_Elliptic_Modular.Nome;
