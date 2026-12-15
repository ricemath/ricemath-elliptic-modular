with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Eta
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Cx;

   C64_Pi : constant Long_Float := Ada.Numerics.Pi;
   Pi     : constant Real := Real (C64_Pi);
   One    : constant Complex := (1.0, 0.0);

   function Fail (E : Error) return Result
   is (False, E);

   function Dedekind_Eta (Tau : Complex) return Result is
      Reduced                    : constant Group.Reduce_Result :=
        Group.Reduce_Tau (Tau);
      Tp, S, Q, P, Qn, Pre, Root : Complex;
      Stopped                    : Boolean := False;
      Twelve                     : constant Real := 12.0;
   begin
      if not Reduced.Success then
         return Fail (Reduced.Err);
      end if;
      Tp := Reduced.Value.Tau;
      S := Group.Automorphy_Factor (Reduced.Value, Tau);
      Q := Exp ((-(2.0 * Pi * Tp.Im), 2.0 * Pi * Tp.Re));
      P := One;
      Qn := One;
      for Unused_N in 1 .. 64 loop
         Qn := Qn * Q;
         P := P * (One - Qn);
         if Abs_C (Qn) <= Ops.Epsilon / 64.0 then
            Stopped := True;
            exit;
         end if;
      end loop;
      if not Stopped then
         return Fail (No_Convergence_Error ("the Dedekind eta product"));
      end if;
      Pre := Exp ((-(Pi * Tp.Im / Twelve), Pi * Tp.Re / Twelve));
      Root := Exp ((0.0, Pi * Real (Reduced.Value.Eta_Root) / Twelve));
      return Value_C (Pre * P / (Root * Sqrt (S)));
   end Dedekind_Eta;

   function Eisenstein_E2 (Tau : Complex) return Result is
      Reduced                 : constant Group.Reduce_Result :=
        Group.Reduce_Tau (Tau);
      S, Q, E, Qn, Correction : Complex;
      C                       : Real;
      Nt                      : Real;
   begin
      if not Reduced.Success then
         return Fail (Reduced.Err);
      end if;
      S := Group.Automorphy_Factor (Reduced.Value, Tau);
      --  At i the imaginary part of c*i+d is the exact matrix coefficient c.
      C := Group.Automorphy_Factor (Reduced.Value, (0.0, 1.0)).Im;
      Q :=
        Exp
          ((-(2.0 * Pi * Reduced.Value.Tau.Im),
            2.0 * Pi * Reduced.Value.Tau.Re));
      E := One;
      Qn := One;
      for N in 1 .. 64 loop
         Nt := Real (N);
         Qn := Qn * Q;
         E := E - Scale (Scale (Qn, Nt) / (One - Qn), 24.0);
         if Nt * Abs_C (Qn) <= Ops.Epsilon / 64.0 then
            Correction := (0.0, 6.0 * C / Pi) * S;
            return Value_C ((E + Correction) / (S * S));
         end if;
      end loop;
      return Fail (No_Convergence_Error ("the Eisenstein E2 series"));
   end Eisenstein_E2;

end Ricemath_Elliptic_Modular.Eta;
