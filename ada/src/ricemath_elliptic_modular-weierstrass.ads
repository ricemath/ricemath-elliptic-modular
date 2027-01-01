--  Weierstrass zeta and sigma of the lattice Z + Z*tau (src/modular.rs,
--  weierstrass_zeta_sigma). Same formulas and order of operations as Rust.

with Ricemath_Elliptic_Modular.Eta;
with Ricemath_Elliptic_Modular.Theta;

generic
   type Real is digits <>;
package Ricemath_Elliptic_Modular.Weierstrass with
    SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Th is new Ricemath_Elliptic_Modular.Theta (Real);
   package Et is new Ricemath_Elliptic_Modular.Eta (Real);
   subtype Complex is Th.Complex;
   subtype Result is Th.Result;

   --  Weierstrass zeta(z) for the lattice Z+Z*tau. Im tau>0.
   --  Errors: those of Reduce_Tau (name "tau"); Invalid_Input "z" when z
   --  is not finite; No_Value at a lattice pole, or when the result is
   --  not finite.
   function Zeta (Z, Tau : Complex) return Result;

   --  Weierstrass sigma(z), normalized by sigma(z) ~ z. Lattice points
   --  give 0. Errors as Zeta, without the pole error.
   function Sigma (Z, Tau : Complex) return Result;

   --  Weierstrass p(z) for the lattice Z+Z*tau (src/modular.rs,
   --  weierstrass_p). Errors as P_Prime; a pole gives No_Value.
   function P (Z, Tau : Complex) return Result;

   --  Derivative of the Weierstrass p function, dp/dz (src/modular.rs,
   --  weierstrass_p_prime). Errors as Zeta; a pole (theta1 = 0 or a
   --  lattice point) gives No_Value.
   function P_Prime (Z, Tau : Complex) return Result;
private
   function To_Eta (Z : Complex) return Et.Complex;
   function To_Th (Z : Et.Complex) return Complex;
   function P_Or_Prime (Z, Tau : Complex; Derivative : Boolean) return Result;
   function Zeta_Sigma (Z, Tau : Complex; Sig : Boolean) return Result;
end Ricemath_Elliptic_Modular.Weierstrass;
