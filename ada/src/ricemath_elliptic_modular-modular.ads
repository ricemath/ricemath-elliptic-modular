with Ricemath_Elliptic_Modular.Modular_Group;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Modular with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Group is new Ricemath_Elliptic_Modular.Modular_Group (Real);
   package Cx renames Group.Cx;
   subtype Complex is Cx.Complex;
   subtype Result is Cx.Complex_Result;
   --  All inputs are dimensionless period ratios with Im tau > 0.
   --  All functions pass through reduction errors: Invalid_Input "tau"
   --  for nonfinite parts or Im tau <= 0; Unsupported "tau" for inexact
   --  matrix entries; No_Convergence after 1000 reduction steps.
   --  No_Value means a nonfinite reduced point or final result.
   --  E4 = 1 + 240 sum sigma_3(n) q**n, q = exp(2 pi i tau), dimensionless.
   --  Errors above; No_Convergence if the series exceeds 64 terms.
   function Eisenstein_E4 (Tau : Complex) return Result;
   --  E6 = 1 - 504 sum sigma_5(n) q**n, dimensionless, with the E4 errors.
   function Eisenstein_E6 (Tau : Complex) return Result;
   --  Disc = q prod (1-q**n)**24, dimensionless; errors above and
   --  No_Convergence if the product exceeds 64 factors.
   function Modular_Discriminant (Tau : Complex) return Result;
   --  j = E4**3/Disc, dimensionless, j(i)=1728; series and product errors.
   function Klein_J (Tau : Complex) return Result;
   --  g2 = (4 pi**4/3) E4 for periods 1,tau, inverse fourth lattice units.
   --  Errors of E4, including No_Value on overflow.
   function Weierstrass_G2 (Tau : Complex) return Result;
   --  g3 = (8 pi**6/27) E6, inverse sixth lattice units; errors of E6.
   function Weierstrass_G3 (Tau : Complex) return Result;
private
   function Series (Q : Complex; K : Positive; C : Long_Float) return Result;
   function Product (Q : Complex) return Result;
end Ricemath_Elliptic_Modular.Modular;
