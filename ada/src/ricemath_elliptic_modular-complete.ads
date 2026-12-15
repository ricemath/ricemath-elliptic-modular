--  Real elliptic integrals. The parameter is m = k**2.

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Complete with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   type Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Err : Error;
      end case;
   end record;
   AGM_Max_Steps : constant := 40;
   --  AGM(a,b) iterates ((a+b)/2,sqrt(a*b)); units equal those of a,b.
   --  Internal helper for positive a and nonnegative b. No_Convergence at 40.
   function AGM (A, B : Real) return Result;
   --  K(m) = pi/(2*AGM(1,sqrt(1-m))), dimensionless.
   --  Invalid_Input: nonfinite m or m>1. No_Value: m=1 or overflow.
   --  No_Convergence: AGM limit.
   function Ellipk (M : Real) return Result;
   --  E(m) = K(m)*(1-sum(2**(n-1)*c_n**2)), dimensionless; E(1)=1.
   --  Invalid_Input: nonfinite m or m>1. No_Value: overflow.
   --  No_Convergence: AGM limit.
   function Ellipe (M : Real) return Result;
   --  RF = integral_0^inf dt/(2*sqrt((t+x)*(t+y)*(t+z))).
   --  Units: argument**(-1/2). Invalid_Input names nonfinite, negative or
   --  singular arguments. No_Value: overflow. No_Convergence: duplication limit.
   function Carlson_RF (X, Y, Z : Real) return Result;
   --  RD = 3/2*integral_0^inf dt/((t+z)*sqrt((t+x)*(t+y)*(t+z))).
   --  Units: argument**(-3/2). Invalid_Input: RF rules and z>0.
   --  No_Value: overflow. No_Convergence: duplication limit.
   function Carlson_RD (X, Y, Z : Real) return Result;
   --  RC(x,y) = RF(x,y,y), in argument**(-1/2) units; y<0 gives the
   --  real principal value. Invalid_Input: nonfinite inputs, x<0 or y=0.
   --  No_Value: overflow. No_Convergence: duplication limit.
   function Carlson_RC (X, Y : Real) return Result;
   --  F(phi|m) = integral_0^phi dt/sqrt(1-m*sin(t)**2), dimensionless.
   --  Phi is in radians. Invalid_Input: nonfinite phi,m or m>1.
   --  No_Value: m=1 singularity or overflow. No_Convergence: iteration limit.
   function Ellipf (Phi, M : Real) return Result;
   --  E(phi|m) = integral_0^phi sqrt(1-m*sin(t)**2) dt, dimensionless.
   --  Phi is in radians. Invalid_Input: nonfinite phi,m or m>1.
   --  No_Value: overflow. No_Convergence: iteration limit.
   function Ellipe_Incomplete (Phi, M : Real) return Result;
   --  RJ = 3/2*integral_0^inf dt/((t+p)*sqrt((t+x)*(t+y)*(t+z))).
   --  Units: argument**(-3/2). Invalid_Input: RF rules or nonfinite p, p<=0.
   --  No_Value: overflow. No_Convergence: duplication limit.
   function Carlson_RJ (X, Y, Z, P : Real) return Result;
   --  RG = (z*RF-(x-z)*(y-z)*RD/3+sqrt(x*y/z))/2, with zero limits.
   --  Units: argument**(1/2). Invalid_Input: nonfinite or negative inputs.
   --  No_Value: overflow. No_Convergence: duplication limit.
   function Carlson_RG (X, Y, Z : Real) return Result;
   --  Pi(n|m) integrates 1/((1-n*sin(t)**2)*sqrt(1-m*sin(t)**2))
   --  from 0 to pi/2; dimensionless. Invalid_Input: nonfinite n,m or n>=1,
   --  m>=1. No_Value: overflow. No_Convergence: duplication limit.
   function Ellippi (N, M : Real) return Result;
   --  Pi(n;phi|m) uses the same integrand from 0 to phi, in radians.
   --  Dimensionless. Invalid_Input: nonfinite n,phi,m or n>=1,m>1.
   --  No_Value: m=1 singularity or overflow. No_Convergence: iteration limit.
   function Ellippi_Incomplete (N, Phi, M : Real) return Result;
end Ricemath_Elliptic_Modular.Complete;
