with Ricemath_Elliptic_Modular.Complex_Ops;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Theta with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Cx is new Ricemath_Elliptic_Modular.Complex_Ops (Real);
   subtype Complex is Cx.Complex;
   subtype Result is Cx.Complex_Result;

   --  The series of theta_n(z,q) with the nome q (|q|<=0.6), dimensionless.
   --  theta_n=sum of terms exp(l*h**2 +- 2*i*h*w), l=ln q, h=j+1/2 (n=1,2)
   --  or h=j (n=3,4), with z reduced by the periods of l and pi.
   --  Derivative=True gives d theta_n/dz. The terms stop when
   --  lam*j*(j-1) reaches (digits+4)*ln 2 (plus the derivative weight);
   --  at most 200 terms. Log_Factor, when Has_Log, replaces ln q and skips
   --  the input checks (for the later row of theta_tau).
   --  Errors: Invalid_Input "q" (not finite, or |q|>=1), "z" (not finite);
   --  Unsupported "q" if |q|>0.6; No_Convergence after 200 terms;
   --  No_Value if the result is not finite. At q=0 the result is 0 for
   --  n<=2 and for a derivative, else 1.
   function Theta
     (N          : Positive;
      Z, Q       : Complex;
      Derivative : Boolean := False;
      Has_Log    : Boolean := False;
      Log_Factor : Complex := (0.0, 0.0)) return Result
   with Pre => N <= 4;

   --  The four theta values at (z,tau), as src/theta.rs theta_tau:
   --  Values (K) is theta_K. Errors: Invalid_Input "tau" (not finite, or
   --  Im tau <= 0), "z" (not finite); Unsupported "tau" when the reduction
   --  takes more than 64 steps; No_Value on an overflow of the reduction.
   type Theta_Values is array (1 .. 4) of Complex;
   type Tau_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Values : Theta_Values;

         when False =>
            Err : Error;
      end case;
   end record;

   function Theta_Tau (Z, Tau : Complex) return Tau_Result;

   --  theta1..theta4 at (z,q); the formula and errors of Theta.
   function Theta1 (Z, Q : Complex) return Result;
   function Theta2 (Z, Q : Complex) return Result;
   function Theta3 (Z, Q : Complex) return Result;
   function Theta4 (Z, Q : Complex) return Result;

   --  The derivatives with respect to z of theta1..theta4.
   function Theta1_Prime (Z, Q : Complex) return Result;
   function Theta2_Prime (Z, Q : Complex) return Result;
   function Theta3_Prime (Z, Q : Complex) return Result;
   function Theta4_Prime (Z, Q : Complex) return Result;
end Ricemath_Elliptic_Modular.Theta;
