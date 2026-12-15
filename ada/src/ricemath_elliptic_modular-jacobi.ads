with Ricemath_Elliptic_Modular.Complete;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Jacobi with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Real);
   subtype Result is Integrals.Result;
   type Triple_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Sn, Cn, Dn : Real;

         when False =>
            Err : Error;
      end case;
   end record;
   --  All arguments and values are dimensionless, except am in radians.
   --  The bounded functions check finite m in [0,1], then finite u.
   --  Invalid_Input names that first bad input. No_Convergence means the
   --  descending Landen transformation exhausted its 30 entries.
   --  sn=sin(am), cn=cos(am), dn=sqrt(1-m+m*cn**2).
   function Jacobi_Sn_Cn_Dn (U, M : Real) return Triple_Result;
   --  sn=sin(am). Units and errors follow Jacobi_Sn_Cn_Dn.
   function Jacobi_Sn (U, M : Real) return Result;
   --  cn=cos(am). Units and errors follow Jacobi_Sn_Cn_Dn.
   function Jacobi_Cn (U, M : Real) return Result;
   --  dn=sqrt(1-m+m*cn**2). Units and errors follow Jacobi_Sn_Cn_Dn.
   function Jacobi_Dn (U, M : Real) return Result;
   --  F(am|m)=u; am=atan(sinh(u)) at m=1. Returns radians.
   --  Errors follow Jacobi_Sn_Cn_Dn.
   function Jacobi_Am (U, M : Real) return Result;
   --  For m>1: (s/sqrt(m),d,c) at (u*sqrt(m),1/m).
   --  For m<0: (s/(d*r),c/d,1/d) at (u*r,-m/(1-m)), r=sqrt(1-m).
   --  Dimensionless. Invalid_Input checks finite m, then u (also scaled u).
   --  No_Convergence follows Jacobi_Sn_Cn_Dn.
   function Jacobi_Sn_Cn_Dn_Any_M (U, M : Real) return Triple_Result;
   --  Select sn from the transformations above. Same units and errors.
   function Jacobi_Sn_Any_M (U, M : Real) return Result;
   --  Select cn from the transformations above. Same units and errors.
   function Jacobi_Cn_Any_M (U, M : Real) return Result;
   --  Select dn from the transformations above. Same units and errors.
   function Jacobi_Dn_Any_M (U, M : Real) return Result;
   --  F(asin(x)|m), dimensionless. Invalid_Input checks x in [-1,1],
   --  then m in [0,1], both finite. No_Value: singularity or overflow.
   --  No_Convergence: integral iteration limit.
   function Jacobi_Arcsn (X, M : Real) return Result;
   --  F(atan2(sqrt((1-x)*(1+x)),x)|m), dimensionless.
   --  Same errors and checks as Jacobi_Arcsn.
   function Jacobi_Arccn (X, M : Real) return Result;
   --  F(asin(sqrt((1-x)*(1+x)/m))|m), dimensionless.
   --  Invalid_Input checks finite x, finite m in (0,1], then
   --  x in [sqrt(1-m),1]. Other errors follow Jacobi_Arcsn.
   function Jacobi_Arcdn (X, M : Real) return Result;
   --  E(am(u|m)|m), dimensionless. Input errors follow Jacobi_Am.
   --  No_Value: integral overflow. No_Convergence: iteration limit.
   function Jacobi_Epsilon (U, M : Real) return Result;
   --  epsilon(u|m)-u*(E(m)/K(m)), dimensionless; epsilon at m=1.
   --  Errors follow Jacobi_Epsilon.
   function Jacobi_Zeta (U, M : Real) return Result;
end Ricemath_Elliptic_Modular.Jacobi;
