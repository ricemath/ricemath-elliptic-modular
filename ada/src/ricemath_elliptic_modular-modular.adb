with Ada.Numerics;
with Interfaces;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Modular
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Cx;
   use type Interfaces.Unsigned_32;
   C64_Pi : constant Long_Float := Ada.Numerics.Pi;
   Pi     : constant Real := Real (C64_Pi);
   One    : constant Complex := (1.0, 0.0);
   function Fail (E : Error) return Result
   is (False, E);
   function Nome (Tp : Complex) return Complex
   is (Exp ((-(2.0 * Pi * Tp.Im), 2.0 * Pi * Tp.Re)));
   function Series (Q : Complex; K : Positive; C : Long_Float) return Result is
      Sum, Qn : Complex := One;
      An, Nk  : Real := 1.0;
      Aq      : constant Real := Abs_C (Q);
      Sigma   : Interfaces.Unsigned_32;
   begin
      for N in 1 .. 64 loop
         Qn := Qn * Q;
         An := An * Aq;
         Sigma := 0;
         for D in 1 .. N loop
            if N mod D = 0 then
               Sigma := Sigma + Interfaces.Unsigned_32 (D)**(K - 1);
            end if;
         end loop;
         Sum := Sum + Scale (Qn, Real (C) * Real (Long_Float (Sigma)));
         Nk := 1.0;
         for Unused in 1 .. K loop
            Nk := Nk * Real (N);
         end loop;
         if An * Nk * 1024.0 <= Ops.Epsilon then
            return (True, Sum);
         end if;
      end loop;
      return
        Fail
          (No_Convergence_Error
             ("the Eisenstein series at the reduced point"));
   end Series;
   function Product (Q : Complex) return Result is
      P, Qn, P2, P4, P8, P16 : Complex := One;
   begin
      for Unused in 1 .. 64 loop
         Qn := Qn * Q;
         P := P * (One - Qn);
         if Abs_C (Qn) <= Ops.Epsilon / 64.0 then
            P2 := P * P;
            P4 := P2 * P2;
            P8 := P4 * P4;
            P16 := P8 * P8;
            return (True, Q * (P16 * P8));
         end if;
      end loop;
      return
        Fail
          (No_Convergence_Error
             ("the discriminant product at the reduced point"));
   end Product;
   function Eisenstein_E4 (Tau : Complex) return Result is
      R         : constant Group.Reduce_Result := Group.Reduce_Tau (Tau);
      S, S2, S4 : Complex;
      E         : Result;
   begin
      if not R.Success then
         return Fail (R.Err);
      end if;
      S := Group.Automorphy_Factor (R.Value, Tau);
      S2 := S * S;
      S4 := S2 * S2;
      E := Series (Nome (R.Value.Tau), 4, 240.0);
      if not E.Success then
         return E;
      end if;
      return Value_C (E.Value / S4);
   end Eisenstein_E4;
   function Eisenstein_E6 (Tau : Complex) return Result is
      R     : constant Group.Reduce_Result := Group.Reduce_Tau (Tau);
      S, S2 : Complex;
      E     : Result;
   begin
      if not R.Success then
         return Fail (R.Err);
      end if;
      S := Group.Automorphy_Factor (R.Value, Tau);
      S2 := S * S;
      E := Series (Nome (R.Value.Tau), 6, -504.0);
      if not E.Success then
         return E;
      end if;
      return Value_C (E.Value / (S2 * S2 * S2));
   end Eisenstein_E6;
   function Modular_Discriminant (Tau : Complex) return Result is
      R         : constant Group.Reduce_Result := Group.Reduce_Tau (Tau);
      S, S2, S4 : Complex;
      D         : Result;
   begin
      if not R.Success then
         return Fail (R.Err);
      end if;
      S := Group.Automorphy_Factor (R.Value, Tau);
      S2 := S * S;
      S4 := S2 * S2;
      D := Product (Nome (R.Value.Tau));
      if not D.Success then
         return D;
      end if;
      return Value_C (D.Value / (S4 * S4 * S4));
   end Modular_Discriminant;
   function Klein_J (Tau : Complex) return Result is
      R    : constant Group.Reduce_Result := Group.Reduce_Tau (Tau);
      Q    : Complex;
      E, D : Result;
   begin
      if not R.Success then
         return Fail (R.Err);
      end if;
      Q := Nome (R.Value.Tau);
      E := Series (Q, 4, 240.0);
      if not E.Success then
         return E;
      end if;
      D := Product (Q);
      if not D.Success then
         return D;
      end if;
      return Value_C (E.Value * E.Value * E.Value / D.Value);
   end Klein_J;
   function Weierstrass_G2 (Tau : Complex) return Result is
      Pi2 : constant Real := Pi * Pi;
      E   : constant Result := Eisenstein_E4 (Tau);
   begin
      if not E.Success then
         return E;
      end if;
      return Value_C (Scale (E.Value, 4.0 * Pi2 * Pi2 / 3.0));
   end Weierstrass_G2;
   function Weierstrass_G3 (Tau : Complex) return Result is
      Pi2 : constant Real := Pi * Pi;
      E   : constant Result := Eisenstein_E6 (Tau);
   begin
      if not E.Success then
         return E;
      end if;
      return Value_C (Scale (E.Value, 8.0 * Pi2 * Pi2 * Pi2 / 27.0));
   end Weierstrass_G3;
end Ricemath_Elliptic_Modular.Modular;
