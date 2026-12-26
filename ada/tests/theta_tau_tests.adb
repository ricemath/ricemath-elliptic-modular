--  Test code: theta_tau against theta1..theta4 at q = exp(i pi tau) for
--  Im tau >= 0.17, the theta3^4 identity for a reduced tau, and one
--  invalid tau.

with Ada.Numerics;
with AUnit.Assertions; use AUnit.Assertions;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Theta;

package body Theta_Tau_Tests is

   package Th is new Ricemath_Elliptic_Modular.Theta (Real);
   use Ricemath_Elliptic_Modular;

   Pi : constant Real := Real (Ada.Numerics.Pi);

   --  Relative tolerance of 1000 machine epsilons.
   function Close (A, B : Th.Complex) return Boolean is
      Tol   : constant Long_Float := 1.0e3 * Long_Float (Real'Model_Epsilon);
      Scale : constant Long_Float :=
        1.0 + abs (Long_Float (B.Re)) + abs (Long_Float (B.Im));
   begin
      return
        abs (Long_Float (A.Re) - Long_Float (B.Re)) <= Tol * Scale
        and then abs (Long_Float (A.Im) - Long_Float (B.Im)) <= Tol * Scale;
   end Close;

   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Z   : constant Th.Complex := (Real (0.3), Real (0.2));
      Tau : constant Th.Complex := (Real (0.1), Real (0.9));
      Arg : constant Th.Complex := (-(Pi * Tau.Im), Pi * Tau.Re);
      Q   : constant Th.Complex := Th.Cx.Exp (Arg);
      R   : constant Th.Tau_Result := Th.Theta_Tau (Z, Tau);
   begin
      Assert (R.Success, "theta_tau direct path succeeds");
      for N in 1 .. 4 loop
         declare
            V : constant Th.Result := Th.Theta (N, Z, Q);
         begin
            Assert (V.Success, "theta direct succeeds");
            Assert
              (Close (R.Values (N), V.Value),
               "theta_tau equals theta at exp(i pi tau), n="
               & Integer'Image (N));
         end;
      end loop;

      declare
         Tau_Red : constant Th.Complex := (Real (0.2), Real (0.1));
         Z0      : constant Th.Complex := (0.0, 0.0);
         RR      : constant Th.Tau_Result := Th.Theta_Tau (Z0, Tau_Red);
         function P4 (X : Th.Complex) return Th.Complex
         is ((X.Re * X.Re - X.Im * X.Im)
             * (X.Re * X.Re - X.Im * X.Im)
             - (2.0 * X.Re * X.Im) * (2.0 * X.Re * X.Im),
             2.0 * (X.Re * X.Re - X.Im * X.Im) * (2.0 * X.Re * X.Im));
         T3      : Th.Complex;
         T2      : Th.Complex;
         T4      : Th.Complex;
      begin
         Assert (RR.Success, "theta_tau reduced path succeeds");
         T2 := RR.Values (2);
         T3 := RR.Values (3);
         T4 := RR.Values (4);
         Assert
           (Close (P4 (T3), Th.Cx."+" (P4 (T2), P4 (T4))),
            "theta3^4 = theta2^4 + theta4^4 at a reduced tau");
      end;

      declare
         Bad : constant Th.Tau_Result := Th.Theta_Tau (Z, (Real (0.5), 0.0));
      begin
         Assert
           (not Bad.Success and then Bad.Err.Kind = Invalid_Input,
            "theta_tau invalid tau (Im <= 0)");
      end;
   end Run_Test;

   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Theta_Tau " & Label);
   end Name;

end Theta_Tau_Tests;
