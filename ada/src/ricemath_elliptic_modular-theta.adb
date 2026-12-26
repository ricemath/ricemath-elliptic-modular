with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Theta
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Cx;

   C64_Pi  : constant Long_Float := Ada.Numerics.Pi;
   C64_Ln2 : constant Long_Float := 0.693_147_180_559_945_309_4;
   Pi      : constant Real := Real (C64_Pi);

   function Fail (E : Error) return Result
   is (False, E);

   function Ln (Z : Complex) return Complex;

   function Ln (Z : Complex) return Complex is
   begin
      return (Ops.Ln (Abs_C (Z)), Arg (Z));
   end Ln;

   function Odd (V : Real) return Boolean;

   function Odd (V : Real) return Boolean is
   begin
      return V - 2.0 * Ops.Floor (V * 0.5) /= 0.0;
   end Odd;

   --  The checks of the theta series; Ok is False when Err is set.
   procedure Check_Input
     (Z, Q : Complex; Modulus : out Real; Err : out Error; Ok : out Boolean);

   procedure Check_Input
     (Z, Q : Complex; Modulus : out Real; Err : out Error; Ok : out Boolean) is
   begin
      Err := No_Value_Error ("");
      Ok := False;
      Modulus := 0.0;
      if not Is_Finite (Q) then
         Err := Invalid_Input_Error ("q", "both parts must be finite");
         return;
      end if;
      Modulus := Abs_C (Q);
      if Modulus >= 1.0 then
         Err := Invalid_Input_Error ("q", "modulus must be less than one");
      elsif not Is_Finite (Z) then
         Err := Invalid_Input_Error ("z", "both parts must be finite");
      elsif Modulus > Ops.From_F64 (0.6) then
         Err := Unsupported_Error ("q", "modulus exceeds THETA_Q_MAX");
      else
         Ok := True;
      end if;
   end Check_Input;

   --  sin X for a complex X. For |X| <= 1 the Taylor series is summed, so
   --  that the n = 1 series does not subtract two values near 1 (exp(iX) and
   --  exp(-iX)), which loses the digits of a small argument in Float.
   function Sin_Complex (X : Complex) return Complex;

   function Sin_Complex (X : Complex) return Complex is
      One : constant Complex := (1.0, 0.0);
      Y   : constant Complex := X * X;
      T   : Complex := One;
   begin
      if abs X.Re + abs X.Im <= 1.0 then
         for K in reverse 1 .. 6 loop
            T := One - Scale (Y, 1.0 / Real (2 * K * (2 * K + 1))) * T;
         end loop;
         return X * T;
      end if;
      declare
         IX : constant Complex := (0.0, 1.0) * X;
      begin
         --  (exp(iX) - exp(-iX)) / (2i)
         return Scale ((Exp (IX) - Exp ((0.0, -1.0) * X)) * (0.0, -1.0), 0.5);
      end;
   end Sin_Complex;

   procedure Series_Term
     (N     : Positive;
      J_Int : Natural;
      H     : Real;
      L, W  : Complex;
      V, D  : out Complex);

   procedure Series_Term
     (N     : Positive;
      J_Int : Natural;
      H     : Real;
      L, W  : Complex;
      V, D  : out Complex)
   is
      E  : constant Complex := Scale (L, H * H);
      Iw : constant Complex := (0.0, 2.0 * H) * W;
      A  : constant Complex := Exp (E + Iw);
      B  : constant Complex := Exp (E - Iw);
   begin
      if N = 1 then
         --  For a large imaginary part, exp(E) is applied to the
         --  combined exponents, as in src/theta.rs, so that the
         --  sine does not overflow before exp(E) scales it back.
         if 2.0 * H * abs W.Im > 1.0 then
            V := (A - B) * (0.0, -1.0);
         else
            V := Scale (Exp (E), 2.0) * Sin_Complex (Scale (W, 2.0 * H));
         end if;
         D := Scale (A + B, 2.0 * H);
      else
         V := A + B;
         D := (A - B) * (0.0, 2.0 * H);
      end if;
      if (N = 1 or else N = 4) and then J_Int mod 2 /= 0 then
         V := -V;
         D := -D;
      end if;
   end Series_Term;

   function Sum_Flipped (N : Positive; K, N1 : Real) return Boolean;

   function Sum_Flipped (N : Positive; K, N1 : Real) return Boolean is
      Flip_K : constant Boolean := (N = 1 or else N = 4) and then Odd (K);
      Flip_N : constant Boolean := (N = 1 or else N = 2) and then Odd (N1);
   begin
      goto Done;
      <<Done>>
      return Flip_K /= Flip_N;
   end Sum_Flipped;

   function Theta
     (N          : Positive;
      Z, Q       : Complex;
      Derivative : Boolean := False;
      Has_Log    : Boolean := False;
      Log_Factor : Complex := (0.0, 0.0)) return Result
   is
      Modulus    : Real;
      Err        : Error := No_Value_Error ("");
      Ok         : Boolean;
      L, W, F    : Complex;
      Lam, K, N1 : Real;
      Bound      : constant Real :=
        Ops.From_F64 (Long_Float (Real'Machine_Mantissa + 4) * C64_Ln2);
      Sum, Prime : Complex;
      Converged  : Boolean := False;
   begin
      if not Has_Log then
         Check_Input (Z, Q, Modulus, Err, Ok);
         if not Ok then
            return Fail (Err);
         elsif Modulus = 0.0 then
            if Derivative or else N <= 2 then
               return (True, (0.0, 0.0));
            end if;
            return (True, (1.0, 0.0));
         end if;
      end if;
      L := (if Has_Log then Q else Ln (Q));
      Lam := -L.Re;
      K := Ops.Round (Z.Im / Lam);
      W := Z + (0.0, K) * L;
      N1 := Ops.Round (W.Re / Pi);
      W.Re := W.Re - N1 * Pi;
      Sum := (if N <= 2 then (0.0, 0.0) else (1.0, 0.0));
      Prime := (0.0, 0.0);
      for Term in 0 .. 199 loop
         declare
            J_Int  : constant Natural := (if N <= 2 then Term else Term + 1);
            J      : constant Real := Real (J_Int);
            H      : constant Real := (if N <= 2 then J + 0.5 else J);
            V, D   : Complex;
            Weight : Real;
         begin
            Series_Term (N, J_Int, H, L, W, V, D);
            Prime := Prime + D;
            Sum := Sum + V;
            Weight := (if Derivative then Ops.Ln (1.0 + 2.0 * H) else 0.0);
            if J_Int >= 1 and then Lam * J * (J - 1.0) >= Bound + Weight then
               Converged := True;
               exit;
            end if;
         end;
      end loop;
      if not Converged then
         return
           Fail
             (No_Convergence_Error
                ("theta series did not converge in 200 terms"));
      end if;
      F :=
        Exp
          ((if Has_Log then Log_Factor else (0.0, 0.0))
           + Scale (L, -K * K)
           - (0.0, 2.0 * K) * W);
      if Derivative then
         Sum := Prime - (0.0, 2.0 * K) * Sum;
      end if;
      if Sum_Flipped (N, K, N1) then
         Sum := -Sum;
      end if;
      return Value_C (F * Sum);
   end Theta;

   function Theta_Tau (Z, Tau : Complex) return Tau_Result is
      I        : constant Complex := (0.0, 1.0);
      Zc       : Complex := Z;
      Tc       : Complex := Tau;
      Orders   : array (1 .. 4) of Positive := [1, 2, 3, 4];
      Factors  : array (1 .. 4) of Complex := [others => (0.0, 0.0)];
      Values   : Theta_Values := [others => (0.0, 0.0)];
      Shift    : Real;
      Residue  : Real;
      Common   : Complex;
      Bad      : Boolean;
      Tc_Check : constant Cx.Complex_Result := Cx.Check_Finite_C ("tau", Tau);
      Z_Check  : constant Cx.Complex_Result := Cx.Check_Finite_C ("z", Z);
   begin
      if not Tc_Check.Success then
         return (Success => False, Err => Tc_Check.Err);
      elsif Tau.Im <= 0.0 then
         return
           (Success => False,
            Err     =>
              Invalid_Input_Error ("tau", "imaginary part must be positive"));
      elsif not Z_Check.Success then
         return (Success => False, Err => Z_Check.Err);
      end if;

      for Round in 1 .. 64 loop
         Shift := Real'Rounding (Tc.Re);
         Tc.Re := Tc.Re - Shift;
         --  exp(i pi tau (j+1/2)^2) gives exp(i pi shift/4) (orders 1, 2);
         --  an odd shift exchanges theta3 and theta4.
         Residue := Shift - 8.0 * Real'Floor (Shift / 8.0);
         for K in 1 .. 4 loop
            if Orders (K) <= 2 then
               Factors (K) := Factors (K) + (0.0, Pi * Residue / 4.0);
            elsif Shift - 2.0 * Real'Floor (Shift * 0.5) /= 0.0 then
               Orders (K) := 7 - Orders (K);
            end if;
         end loop;

         if Tc.Im >= 0.17 then
            for K in 1 .. 4 loop
               declare
                  T : constant Result :=
                    Theta
                      (Orders (K),
                       Zc,
                       I * Scale (Tc, Pi),
                       Has_Log    => True,
                       Log_Factor => Factors (K));
               begin
                  if not T.Success then
                     return (Success => False, Err => T.Err);
                  end if;
                  Values (K) := T.Value;
               end;
            end loop;
            return (Success => True, Values => Values);
         end if;

         --  Poisson summation: (-i tau)^(-1/2) exp(-i z^2/(pi tau)). Half
         --  shifts exchange theta2 and theta4.
         Common :=
           -Scale (Ln ((-I) * Tc), 0.5) - I * (Zc / Tc) * Scale (Zc, 1.0 / Pi);
         for K in 1 .. 4 loop
            Factors (K) := Factors (K) + Common;
            if Orders (K) = 1 then
               Factors (K) := Factors (K) + (0.0, Pi / 2.0);
            elsif Orders (K) = 2 or else Orders (K) = 4 then
               Orders (K) := 6 - Orders (K);
            end if;
         end loop;

         Zc := Zc / Tc;
         Tc := (-1.0, 0.0) / Tc;
         Bad := not Cx.Is_Finite (Zc) or else not Cx.Is_Finite (Tc);
         for K in 1 .. 4 loop
            Bad := Bad or else not Cx.Is_Finite (Factors (K));
         end loop;
         if Bad then
            return
              (Success => False,
               Err     => No_Value_Error ("theta transformation overflow"));
         end if;
      end loop;

      return
        (Success => False,
         Err     =>
           Unsupported_Error ("tau", "theta reduction exceeded 64 steps"));
   end Theta_Tau;

   function Theta1 (Z, Q : Complex) return Result
   is (Theta (1, Z, Q));
   function Theta2 (Z, Q : Complex) return Result
   is (Theta (2, Z, Q));
   function Theta3 (Z, Q : Complex) return Result
   is (Theta (3, Z, Q));
   function Theta4 (Z, Q : Complex) return Result
   is (Theta (4, Z, Q));
   function Theta1_Prime (Z, Q : Complex) return Result
   is (Theta (1, Z, Q, True));
   function Theta2_Prime (Z, Q : Complex) return Result
   is (Theta (2, Z, Q, True));
   function Theta3_Prime (Z, Q : Complex) return Result
   is (Theta (3, Z, Q, True));
   function Theta4_Prime (Z, Q : Complex) return Result
   is (Theta (4, Z, Q, True));
end Ricemath_Elliptic_Modular.Theta;
