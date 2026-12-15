with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Modular_Group
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Cx;

   C64_Pi      : constant Long_Float := Ada.Numerics.Pi;
   C64_Half_Pi : constant Long_Float := Ada.Numerics.Pi / 2.0;
   Pi          : constant Real := Real (C64_Pi);
   Half_Pi     : constant Real := Real (C64_Half_Pi);
   Two_63      : constant Long_Float := 2.0**63;

   type Matrix is array (0 .. 3) of Real;

   function Matrix_Float (V : Long_Long_Integer) return Long_Float
   is (Long_Float (V));

   function Matrix_Integer (V : Long_Float) return Long_Long_Integer is
   begin
      if not (V >= Long_Float'First and then V <= Long_Float'Last) then
         if V > 0.0 then
            return Long_Long_Integer'Last;
         elsif V < 0.0 then
            return Long_Long_Integer'First;
         end if;
         return 0;
      elsif abs V < 1.0 then
         return 0;
      elsif V >= Two_63 then
         return Long_Long_Integer'Last;
      elsif V <= -Two_63 then
         return Long_Long_Integer'First;
      end if;
      return Long_Long_Integer (Long_Float'Truncation (V));
   end Matrix_Integer;

   function Automorphy_Factor (R : Reduced; Tau : Complex) return Complex is
      C : constant Real := Real (Matrix_Float (R.C));
      D : constant Real := Real (Matrix_Float (R.D));
   begin
      return (Ops.Mul_Add (C, Tau.Re, D), C * Tau.Im);
   end Automorphy_Factor;

   --  The point (a tau + b) / (c tau + d) for tau = x + i y.
   function Mobius (X, Y : Real; M : Matrix) return Complex
   is ((Ops.Mul_Add (M (0), X, M (1)), M (0) * Y)
       / (Ops.Mul_Add (M (2), X, M (3)), M (2) * Y));

   function Int (V : Real) return Long_Long_Integer
   is (Matrix_Integer (Ops.To_F64 (V)));

   function Reduce_Tau (Tau : Complex) return Reduce_Result is
      Finite    : constant Complex_Result := Check_Finite_C ("tau", Tau);
      X         : constant Real := Tau.Re;
      Y         : constant Real := Tau.Im;
      Limit     : constant Real :=
        Ops.Scalbn (1.0, Real'Machine_Mantissa);
      Threshold : constant Real := 1.0 - 8.0 * Ops.Epsilon;
      M         : Matrix := [1.0, 0.0, 0.0, 1.0];
      Nmod      : Long_Long_Integer := 0;
      Phase     : Real := 0.0;
      Stopped   : Boolean := False;
      T         : Complex;
      N, Rr     : Real;
      S         : Complex;
      Point     : Complex_Result;
      R         : Long_Long_Integer;
   begin
      if not Finite.Success then
         return (False, Finite.Err);
      elsif Y <= 0.0 then
         return
           (False,
            Invalid_Input_Error ("tau", "Im tau must be greater than 0"));
      end if;
      for Unused_Step in 1 .. Reduce_Max_Steps loop
         T := Mobius (X, Y, M);
         N := Ops.Round (T.Re);
         if N /= 0.0 then
            M (0) := M (0) - N * M (2);
            M (1) := M (1) - N * M (3);
            if abs M (0) >= Limit or else abs M (1) >= Limit then
               return
                 (False,
                  Unsupported_Error
                    ("tau",
                     "the matrix of the reduction is not exact in the type"));
            end if;
            Nmod := (Nmod - Int (N) mod 24) mod 24;
            T := Mobius (X, Y, M);
         end if;
         if not (T.Re * T.Re + T.Im * T.Im < Threshold) then
            Stopped := True;
            exit;
         end if;
         Phase := Phase + (Arg (T) - Half_Pi) * 0.5;
         M := [-M (2), -M (3), M (0), M (1)];
      end loop;
      if not Stopped then
         return
           (False,
            No_Convergence_Error ("the reduction to the fundamental domain"));
      end if;
      if M (2) < 0.0 or else (M (2) = 0.0 and then M (3) < 0.0) then
         M := [-M (0), -M (1), -M (2), -M (3)];
      end if;
      S := (Ops.Mul_Add (M (2), X, M (3)), M (2) * Y);
      Rr := (Phase - Arg (S) * 0.5) * 12.0 / Pi;
      R := (Nmod + Int (Ops.Round (Rr)) mod 24) mod 24;
      Point := Value_C (Mobius (X, Y, M));
      if not Point.Success then
         return (False, Point.Err);
      end if;
      return
        (True,
         (Tau      => Point.Value,
          A        => Int (M (0)),
          B        => Int (M (1)),
          C        => Int (M (2)),
          D        => Int (M (3)),
          Eta_Root => Natural (R)));
   end Reduce_Tau;

end Ricemath_Elliptic_Modular.Modular_Group;
