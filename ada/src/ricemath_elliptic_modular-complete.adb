with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Complete
  with SPARK_Mode => Off
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Ops;
   C64_Pi      : constant Long_Float := Ada.Numerics.Pi;
   C64_Half_Pi : constant Long_Float := Ada.Numerics.Pi / 2.0;
   Pi          : constant Real := Real (C64_Pi);
   Half_Pi     : constant Real := Real (C64_Half_Pi);
   Eps         : constant Real := Epsilon;
   Q           : constant Real := 0.25;
   type Vector is array (Natural range <>) of Real;
   function Ok (V : Real) return Result
   is (True, V);
   function Fail (E : Error) return Result
   is (False, E);
   function Value (V : Real) return Result
   is (if Is_Finite (V)
       then Ok (V)
       else
         Fail
           (No_Value_Error ("the result is not a finite value of the type")));
   function Finite (Name : String; V : Real) return Result
   is (if Is_Finite (V)
       then Ok (0.0)
       else Fail (Invalid_Input_Error (Name, "must be finite")));
   function In_Range (Name : String; V, Lo, Hi : Real) return Result
   is (if V >= Lo and then V <= Hi
       then Ok (0.0)
       else
         Fail
           (Invalid_Input_Error (Name, "outside the domain of the function")));
   function Check_M (M : Real) return Result;
   function Check_M (M : Real) return Result is
      R : constant Result := Finite ("m", M);
   begin
      if not R.Success then
         return R;
      end if;
      return In_Range ("m", M, -Real'Last, 1.0);
   end Check_M;
   function Check_N (N : Real) return Result;
   function Check_N (N : Real) return Result is
      R : constant Result := Finite ("n", N);
   begin
      if not R.Success then
         return R;
      end if;
      return In_Range ("n", N, -Real'Last, 1.0 - Eps * 0.5);
   end Check_N;
   function AGM (A, B : Real) return Result is
      AA : Real := A;
      BB : Real := B;
      S  : Real;
   begin
      for I in 1 .. AGM_Max_Steps loop
         if abs (AA - BB) <= Eps * AA then
            return Ok ((AA + BB) * 0.5);
         end if;
         S := Sqrt (AA * BB);
         AA := (AA + BB) * 0.5;
         BB := S;
      end loop;
      return Fail (No_Convergence_Error ("the arithmetic-geometric mean"));
   end AGM;
   function Ellipk (M : Real) return Result is
      R : Result := Check_M (M);
   begin
      if not R.Success then
         return R;
      end if;
      if M = 1.0 then
         return Fail (No_Value_Error ("K(1) is infinite"));
      end if;
      R := AGM (1.0, Sqrt (1.0 - M));
      if not R.Success then
         return R;
      end if;
      return Value (Half_Pi / R.Value);
   end Ellipk;
   function Ellipe (M : Real) return Result is
      R                       : constant Result := Check_M (M);
      A, B, Csq, S, P, A1, C1 : Real;
   begin
      if not R.Success then
         return R;
      end if;
      if M = 1.0 then
         return Ok (1.0);
      end if;
      A := 1.0;
      B := Sqrt (1.0 - M);
      Csq := M;
      S := M * 0.5;
      P := 0.5;
      for I in 1 .. AGM_Max_Steps loop
         A1 := (A + B) * 0.5;
         C1 := Csq / (4.0 * A1);
         B := Sqrt (A * B);
         A := A1;
         Csq := C1 * C1;
         P := P * 2.0;
         S := S + P * Csq;
         if abs C1 <= Eps * A then
            return Value ((Half_Pi / A) * (1.0 - S));
         end if;
      end loop;
      return
        Fail (No_Convergence_Error ("the arithmetic-geometric mean of E(m)"));
   end Ellipe;
   --  After u=A/(t+A), degree n integrates to 1/(2n+1), or 3/(2n+3).
   function Series (D : Vector; RD : Boolean) return Real;
   function Series (D : Vector; RD : Boolean) return Real is
      P                        : Vector (0 .. 5) := [1.0, others => 0.0];
      Next                     : Vector (0 .. 5);
      Coefficient, Exponent, S : Real;
   begin
      for I in D'Range loop
         Next := [others => 0.0];
         Coefficient := 1.0;
         for K in 0 .. 5 loop
            for J in K .. 5 loop
               Next (J) := Next (J) + P (J - K) * Coefficient;
            end loop;
            Exponent :=
              (if I = 3
               then 1.0
               elsif RD and D'Length = 3 and I = 2
               then 1.5
               else 0.5);
            Coefficient :=
              Coefficient
              * D (I)
              * Real (Long_Float (K) + Long_Float (Exponent))
              / Real (K + 1);
         end loop;
         P := Next;
      end loop;
      S := 0.0;
      for N in P'Range loop
         S :=
           S
           + P (N)
             * (if RD then 3.0 else 1.0)
             / Real (2 * N + (if RD then 3 else 1));
      end loop;
      return S;
   end Series;
   function Nonnegative (A : Vector) return Result;
   function Nonnegative (A : Vector) return Result is
      Names : constant String := "xyz";
      R     : Result;
   begin
      for I in A'Range loop
         R := Finite (Names (I + 1 .. I + 1), A (I));
         if not R.Success then
            return R;
         end if;
         R := In_Range (Names (I + 1 .. I + 1), A (I), 0.0, Real'Last);
         if not R.Success then
            return R;
         end if;
      end loop;
      return Ok (0.0);
   end Nonnegative;
   function Check_Carlson (A : Vector; RD : Boolean) return Result;
   function Check_Carlson (A : Vector; RD : Boolean) return Result is
      R     : constant Result := Nonnegative (A);
      Zeros : Natural := 0;
   begin
      if not R.Success then
         return R;
      end if;
      for V of A loop
         if V = 0.0 then
            Zeros := Zeros + 1;
         end if;
      end loop;
      if Zeros > 1 or else (RD and A (2) = 0.0) then
         return
           Fail
             (Invalid_Input_Error
                ((if RD and A (2) = 0.0 then "z" else "x"),
                 "singular Carlson arguments"));
      end if;
      return Ok (0.0);
   end Check_Carlson;
   function Symmetric (Input : Vector; RD : Boolean) return Result;
   function Symmetric (Input : Vector; RD : Boolean) return Result is
      A                   : Vector := Input;
      D, Roots            : Vector (0 .. 2);
      Sum                 : Real := 0.0;
      Weight              : Real := 1.0;
      Tolerance           : constant Real := Sqrt (Sqrt (Eps)) * Q;
      Mean, Tail, Lambda4 : Real;
   begin
      for I in 1 .. 1000 loop
         Mean := A (0) / 3.0 + A (1) / 3.0 + A (2) / 3.0;
         for J in D'Range loop
            D (J) := (Mean - A (J)) / Mean;
         end loop;
         if (for all V of D => abs V <= Tolerance) then
            Tail := Series (D, RD) / Sqrt (Mean);
            return
              Value (if RD then 3.0 * Sum + Weight * (Tail / Mean) else Tail);
         end if;
         for J in Roots'Range loop
            Roots (J) := Sqrt (A (J));
         end loop;
         Lambda4 :=
           (Roots (0) * Q)
           * Roots (1)
           + (Roots (1) * Q) * Roots (2)
           + (Roots (2) * Q) * Roots (0);
         if RD then
            Sum := Sum + (Weight / Roots (2)) * Q / (A (2) * Q + Lambda4);
            Weight := Weight * Q;
         end if;
         for V of A loop
            V := V * Q + Lambda4;
         end loop;
      end loop;
      return
        Fail (No_Convergence_Error ("Carlson duplication after 1000 steps"));
   end Symmetric;
   function Carlson_RF (X, Y, Z : Real) return Result is
      R : constant Result := Check_Carlson ([X, Y, Z], False);
   begin
      if not R.Success then
         return R;
      end if;
      return Symmetric ([X, Y, Z], False);
   end Carlson_RF;
   function Carlson_RD (X, Y, Z : Real) return Result is
      R : constant Result := Check_Carlson ([X, Y, Z], True);
   begin
      if not R.Success then
         return R;
      end if;
      return Symmetric ([X, Y, Z], True);
   end Carlson_RD;
   function RC_Positive (X, Y : Real) return Result;
   function RC_Positive (X, Y : Real) return Result is
      XX                    : Real := X;
      YY                    : Real := Y;
      Mean, DX, DY, Lambda4 : Real;
   begin
      for I in 1 .. 1000 loop
         Mean := XX / 3.0 + (YY / 3.0) * 2.0;
         DX := (Mean - XX) / Mean;
         DY := (Mean - YY) / Mean;
         if Max (abs DX, abs DY) <= Sqrt (Sqrt (Eps)) * Q then
            return Value (Series ([DX, DY, DY], False) / Sqrt (Mean));
         end if;
         Lambda4 := (Sqrt (XX) * 0.5) * Sqrt (YY) + YY * Q;
         XX := XX * Q + Lambda4;
         YY := YY * Q + Lambda4;
      end loop;
      return Fail (No_Convergence_Error ("RC duplication after 1000 steps"));
   end RC_Positive;
   function Carlson_RC (X, Y : Real) return Result is
      R        : Result := Finite ("x", X);
      Scale, D : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := In_Range ("x", X, 0.0, Real'Last);
      if not R.Success then
         return R;
      end if;
      R := Finite ("y", Y);
      if not R.Success then
         return R;
      end if;
      if Y = 0.0 then
         return Fail (Invalid_Input_Error ("y", "must be nonzero"));
      end if;
      if Y < 0.0 then
         if X = 0.0 then
            return Ok (0.0);
         end if;
         Scale := (if Max (X, -Y) > Real'Last * 0.5 then 0.5 else 1.0);
         D := X * Scale - Y * Scale;
         R := RC_Positive (D, -Y * Scale);
         if not R.Success then
            return R;
         end if;
         return Value ((Sqrt (X) / Sqrt (D)) * R.Value * Scale);
      end if;
      return RC_Positive (X, Y);
   end Carlson_RC;
   function Incomplete (Phi, M : Real; Second : Boolean) return Result;
   function Incomplete (Phi, M : Real; Second : Boolean) return Result is
      R                    : Result := Finite ("phi", Phi);
      J, T, S, C, Y, Local : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_M (M);
      if not R.Success then
         return R;
      end if;
      if M = 0.0 then
         return Ok (Phi);
      end if;
      J := Round (Phi / Pi);
      T := Phi - J * Pi;
      if M = 1.0 and not Second and (J /= 0.0 or abs T >= Half_Pi) then
         return Fail (No_Value_Error ("F crosses a singularity at m=1"));
      end if;
      S := Sin (T);
      if M = 1.0 and Second then
         return Value (S + 2.0 * J);
      end if;
      C := Cos (T);
      Y := (if M > 0.0 then (1.0 - M) + M * C * C else 1.0 - M * S * S);
      R := Carlson_RF (C * C, Y, 1.0);
      if not R.Success then
         return R;
      end if;
      Local := S * R.Value;
      if Second then
         R := Carlson_RD (C * C, Y, 1.0);
         if not R.Success then
            return R;
         end if;
         Local := Local - M * S * S * S * R.Value / 3.0;
      end if;
      if J = 0.0 then
         return Value (Local);
      end if;
      R := (if Second then Ellipe (M) else Ellipk (M));
      if not R.Success then
         return R;
      end if;
      return Value (Local + 2.0 * J * R.Value);
   end Incomplete;
   function Ellipf (Phi, M : Real) return Result
   is (Incomplete (Phi, M, False));
   function Ellipe_Incomplete (Phi, M : Real) return Result
   is (Incomplete (Phi, M, True));
   function Carlson_RJ (X, Y, Z, P : Real) return Result is
      R                                                  : Result :=
        Check_Carlson ([X, Y, Z], False);
      Scale, Mean, Sum, Weight, Lambda, Alpha, Beta_Root : Real;
      A, D, Roots                                        : Vector (0 .. 3);
   begin
      if not R.Success then
         return R;
      end if;
      R := Finite ("p", P);
      if not R.Success then
         return R;
      end if;
      if P <= 0.0 then
         return Fail (Invalid_Input_Error ("p", "must be positive"));
      end if;
      Scale := Max (Max (Max (X, Y), Z), P);
      A := [X / Scale, Y / Scale, Z / Scale, P / Scale];
      Sum := 0.0;
      Weight := 1.0;
      for I in 1 .. 1000 loop
         Mean := 0.0;
         for V of A loop
            Mean := Mean + V * Q;
         end loop;
         for J in D'Range loop
            D (J) := (Mean - A (J)) / Mean;
         end loop;
         if (for all V of D => abs V <= Sqrt (Sqrt (Eps)) * Q) then
            return
              Value
                ((3.0 * Sum + Weight * Series (D, True) / Sqrt (Mean) / Mean)
                 / Sqrt (Scale)
                 / Scale);
         end if;
         for J in Roots'Range loop
            Roots (J) := Sqrt (A (J));
         end loop;
         Lambda :=
           Roots (0)
           * Roots (1)
           + Roots (1) * Roots (2)
           + Roots (2) * Roots (0);
         Alpha :=
           A (3)
           * (Roots (0) + Roots (1) + Roots (2))
           + Roots (0) * Roots (1) * Roots (2);
         Beta_Root := Roots (3) * (A (3) + Lambda);
         R := Carlson_RC (Alpha * Alpha, Beta_Root * Beta_Root);
         if not R.Success then
            return R;
         end if;
         Sum := Sum + Weight * R.Value;
         Weight := Weight * Q;
         for V of A loop
            V := (V + Lambda) * Q;
         end loop;
      end loop;
      return Fail (No_Convergence_Error ("RJ duplication after 1000 steps"));
   end Carlson_RJ;
   function Carlson_RG (X, Y, Z : Real) return Result is
      R                : Result := Nonnegative ([X, Y, Z]);
      A                : Vector (0 .. 2) := [X, Y, Z];
      Temp, XX, YY, RF : Real;
   begin
      if not R.Success then
         return R;
      end if;
      for I in 0 .. 1 loop
         for J in I + 1 .. 2 loop
            if A (I) > A (J) then
               Temp := A (I);
               A (I) := A (J);
               A (J) := Temp;
            end if;
         end loop;
      end loop;
      if A (1) = 0.0 then
         return Ok (Sqrt (A (2)) * 0.5);
      end if;
      XX := A (0) / A (2);
      YY := A (1) / A (2);
      if YY = 0.0 then
         return Ok (Sqrt (A (2)) * 0.5);
      end if;
      R := Carlson_RF (XX, YY, 1.0);
      if not R.Success then
         return R;
      end if;
      RF := R.Value;
      R := Carlson_RD (XX, YY, 1.0);
      if not R.Success then
         return R;
      end if;
      return
        Value
          ((RF
            - (XX - 1.0) * (YY - 1.0) * R.Value / 3.0
            + Sqrt (XX) * Sqrt (YY))
           * 0.5
           * Sqrt (A (2)));
   end Carlson_RG;
   function Ellippi (N, M : Real) return Result is
      R  : Result := Check_N (N);
      RF : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_M (M);
      if not R.Success then
         return R;
      end if;
      if M = 1.0 then
         return Fail (Invalid_Input_Error ("m", "must be less than one"));
      end if;
      R := Carlson_RF (0.0, 1.0 - M, 1.0);
      if not R.Success then
         return R;
      end if;
      RF := R.Value;
      R := Carlson_RJ (0.0, 1.0 - M, 1.0, 1.0 - N);
      if not R.Success then
         return R;
      end if;
      return Value (RF + N / 3.0 * R.Value);
   end Ellippi;
   function Ellippi_Incomplete (N, Phi, M : Real) return Result is
      R                           : Result := Check_N (N);
      J, T, S, C, Y, P, RF, Local : Real;
   begin
      if not R.Success then
         return R;
      end if;
      R := Finite ("phi", Phi);
      if not R.Success then
         return R;
      end if;
      R := Check_M (M);
      if not R.Success then
         return R;
      end if;
      J := Round (Phi / Pi);
      T := Phi - J * Pi;
      if M = 1.0 and (J /= 0.0 or abs T >= Half_Pi) then
         return Fail (No_Value_Error ("Pi crosses a singularity at m=1"));
      end if;
      S := Sin (T);
      C := Cos (T);
      Y := (if M > 0.0 then (1.0 - M) + M * C * C else 1.0 - M * S * S);
      P := (if N > 0.0 then (1.0 - N) + N * C * C else 1.0 - N * S * S);
      R := Carlson_RF (C * C, Y, 1.0);
      if not R.Success then
         return R;
      end if;
      RF := R.Value;
      R := Carlson_RJ (C * C, Y, 1.0, P);
      if not R.Success then
         return R;
      end if;
      Local := S * RF + (N / 3.0) * S * S * S * R.Value;
      if J = 0.0 then
         return Value (Local);
      end if;
      R := Ellippi (N, M);
      if not R.Success then
         return R;
      end if;
      return Value (Local + 2.0 * J * R.Value);
   end Ellippi_Incomplete;
end Ricemath_Elliptic_Modular.Complete;
