with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Nome
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);

   C64_Pi : constant Long_Float := Ada.Numerics.Pi;
   Pi     : constant Real := Real (C64_Pi);

   function Fail (E : Error) return Result
   is (False, E);

   --  The range check of src/error.rs: a NaN fails.
   function Range_Error (Name : String) return Result;

   function Range_Error (Name : String) return Result is
   begin
      return
        Fail
          (Invalid_Input_Error (Name, "outside the domain of the function"));
   end Range_Error;

   function Finite (V : Real) return Result;

   function Finite (V : Real) return Result is
   begin
      if Ops.Is_Finite (V) then
         return (True, V);
      end if;
      return
        Fail (No_Value_Error ("the result is not a finite value of the type"));
   end Finite;

   function Nome (M : Real) return Result is
      Kp, R, One_Plus_R, Lam, L2, L4, Q : Real;
   begin
      if not (M >= 0.0 and then M <= 1.0) then
         return Range_Error ("m");
      elsif M = 0.0 or else M = 1.0 then
         return (True, M);
      elsif M <= 0.5 then
         Kp := Ops.Sqrt (1.0 - M);
         R := Ops.Sqrt (Kp);
         One_Plus_R := 1.0 + R;
         Lam := M / (2.0 * (1.0 + Kp) * (One_Plus_R * One_Plus_R));
         L2 := Lam * Lam;
         L4 := L2 * L2;
         Q :=
           Lam
           * (1.0
              + L4
                * (2.0
                   + L4
                     * (Ops.From_F64 (15.0)
                        + L4
                          * (Ops.From_F64 (150.0)
                             + L4 * Ops.From_F64 (1707.0)))));
      else
         declare
            G1 : constant Result := Comp.AGM (1.0, Ops.Sqrt (1.0 - M));
            G2 : Result;
         begin
            if not G1.Success then
               return G1;
            end if;
            G2 := Comp.AGM (1.0, Ops.Sqrt (M));
            if not G2.Success then
               return G2;
            end if;
            Q := Ops.Exp (-Pi * G1.Value / G2.Value);
         end;
      end if;
      return Finite (Q);
   end Nome;

   function Parameter_From_Nome (Q : Real) return Result is
      Q2, P, T2, T3, S2, S3, R, R2 : Real;
   begin
      if not (Q >= 0.0 and then Q <= 1.0) then
         return Range_Error ("q");
      elsif Q = 0.0 then
         return (True, 0.0);
      elsif Q >= Ops.From_F64 (0.9) then
         return (True, 1.0);
      end if;
      Q2 := Q * Q;
      P := Q;
      T2 := 1.0;
      T3 := 1.0;
      S2 := 1.0;
      S3 := 1.0;
      for Unused_N in 1 .. 60 loop
         T3 := T3 * P;
         T2 := T2 * P * Q;
         S2 := S2 + T2;
         S3 := S3 + 2.0 * T3;
         if T3 < Ops.Epsilon / 8.0 then
            R := S2 / S3;
            R2 := R * R;
            return Finite (16.0 * Q * (R2 * R2));
         end if;
         P := P * Q2;
      end loop;
      return
        Fail (No_Convergence_Error ("the theta-null sums of the parameter"));
   end Parameter_From_Nome;
end Ricemath_Elliptic_Modular.Nome;
