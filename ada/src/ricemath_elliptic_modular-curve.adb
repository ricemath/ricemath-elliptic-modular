with Ada.Containers.Generic_Array_Sort;
with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;

package body Ricemath_Elliptic_Modular.Curve
  with SPARK_Mode => Off  --  128-bit overflow checks and float functions.
is

   package Fn renames Ada.Numerics.Long_Elementary_Functions;

   type U128 is mod 2 ** 128;

   function Infinity return Long_Float;

   function Infinity return Long_Float is
      Big : Long_Float := Long_Float'Last;
   begin
      Big := Big * 2.0;
      return Big;
   end Infinity;

   function Add_Mod (A, B, P : U64) return U64;

   function Add_Mod (A, B, P : U64) return U64 is
      S : constant U64 := A + B;
   begin
      return (if S >= P then S - P else S);
   end Add_Mod;

   function Sub_Mod (A, B, P : U64) return U64;

   function Sub_Mod (A, B, P : U64) return U64
   is (if A >= B then A - B else A + P - B);

   function Mul_Mod (A, B, P : U64) return U64;

   function Mul_Mod (A, B, P : U64) return U64
   is (U64 ((U128 (A) * U128 (B)) mod U128 (P)));

   function Pow_Mod (A, E : U64; P : U64) return U64;

   function Pow_Mod (A, E : U64; P : U64) return U64 is
      Base : U64 := A mod P;
      Acc  : U64 := 1 mod P;
      Exp  : U64 := E;
   begin
      while Exp > 0 loop
         if Exp mod 2 = 1 then
            Acc := Mul_Mod (Acc, Base, P);
         end if;
         Base := Mul_Mod (Base, Base, P);
         Exp := Exp / 2;
      end loop;
      return Acc;
   end Pow_Mod;

   function Inv_Mod (A, P : U64) return U64;

   function Inv_Mod (A, P : U64) return U64
   is (Pow_Mod (A, P - 2, P));

   --  The Legendre symbol (A / P) for an odd prime P: 0, 1 or -1.
   function Legendre (A, P : U64) return Integer;

   function Legendre (A, P : U64) return Integer is
      R : constant U64 := Pow_Mod (A mod P, (P - 1) / 2, P);
   begin
      return (if R = 0 then 0 elsif R = 1 then 1 else -1);
   end Legendre;

   type Root is record
      Found : Boolean;
      Value : U64;
   end record;

   --  Tonelli and Shanks.
   function Sqrt_Mod (A0, P : U64) return Root;

   function Sqrt_Mod (A0, P : U64) return Root is
      A : constant U64 := A0 mod P;
      Q : U64 := P - 1;
      S : Natural := 0;
      Z : U64 := 2;
   begin
      if A = 0 then
         return (True, 0);
      elsif Legendre (A, P) /= 1 then
         return (False, 0);
      end if;
      while Q mod 2 = 0 loop
         Q := Q / 2;
         S := S + 1;
      end loop;
      while Legendre (Z, P) /= -1 loop
         Z := Z + 1;
      end loop;
      declare
         M  : Natural := S;
         C  : U64 := Pow_Mod (Z, Q, P);
         T  : U64 := Pow_Mod (A, Q, P);
         R  : U64 := Pow_Mod (A, (Q + 1) / 2, P);
         I  : Natural;
         T2 : U64;
         B  : U64;
      begin
         while T /= 1 loop
            I := 0;
            T2 := T;
            while T2 /= 1 loop
               T2 := Mul_Mod (T2, T2, P);
               I := I + 1;
               if I >= M then
                  return (False, 0);
               end if;
            end loop;
            B := C;
            for J in 1 .. M - I - 1 loop
               B := Mul_Mod (B, B, P);
            end loop;
            M := I;
            C := Mul_Mod (B, B, P);
            T := Mul_Mod (T, C, P);
            R := Mul_Mod (R, B, P);
         end loop;
         return (True, R);
      end;
   end Sqrt_Mod;

   function Isqrt (N0 : U64) return U64;

   function Isqrt (N0 : U64) return U64 is
      N   : U64 := N0;
      R   : U64 := 0;
      Bit : U64 := 2 ** 62;
   begin
      while Bit > N loop
         Bit := Bit / 4;
      end loop;
      while Bit /= 0 loop
         if N >= R + Bit then
            N := N - (R + Bit);
            R := R / 2 + Bit;
         else
            R := R / 2;
         end if;
         Bit := Bit / 4;
      end loop;
      return R;
   end Isqrt;

   function Is_Prime (N : U64) return Boolean is
      Bases : constant array (1 .. 12) of U64 :=
        [2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37];
      D     : U64 := N - 1;
      S     : Natural := 0;
      X     : U64;
      Pass  : Boolean;
   begin
      if N < 2 then
         return False;
      end if;
      for Q of Bases loop
         if N = Q then
            return True;
         elsif N mod Q = 0 then
            return False;
         end if;
      end loop;
      while D mod 2 = 0 loop
         D := D / 2;
         S := S + 1;
      end loop;
      for A of Bases loop
         X := Pow_Mod (A, D, N);
         if X /= 1 and then X /= N - 1 then
            Pass := False;
            for K in 2 .. S loop
               X := Mul_Mod (X, X, N);
               if X = N - 1 then
                  Pass := True;
                  exit;
               end if;
            end loop;
            if not Pass then
               return False;
            end if;
         end if;
      end loop;
      return True;
   end Is_Prime;

   function Overflow_Result return Error;

   function Overflow_Result return Error
   is (No_Value_Error ("4 a^3 + 27 b^2 does not fit in i128"));

   function New_Curve (A, B : I64) return Curve_Result is
      IA  : constant I128 := I128 (A);
      IB  : constant I128 := I128 (B);
      Sum : I128;
   begin
      Sum := 4 * (IA * IA * IA) + 27 * (IB * IB);
      if Sum = 0 then
         return
           (False,
            Invalid_Input_Error ("a, b", "the discriminant is 0"));
      end if;
      Sum := Sum * (-16);
      Sum := Sum / (-16);
      return (True, (A => A, B => B, Sum => Sum));
   exception
      when Constraint_Error =>
         return (False, Overflow_Result);
   end New_Curve;

   function Discriminant (C : Curve) return I128
   is (C.Sum * (-16));

   function J_Invariant_Fraction (C : Curve) return Fraction_Result is
      IA  : constant I128 := I128 (C.A);
      Num : I128 := IA * IA * IA * 6912;
      Den : I128 := C.Sum;
      X   : U128 := U128 (abs Num);
      Y   : U128 := U128 (abs Den);
      T   : U128;
   begin
      while Y /= 0 loop
         T := X mod Y;
         X := Y;
         Y := T;
      end loop;
      if X /= 0 then
         Num := Num / I128 (X);
         Den := Den / I128 (X);
      end if;
      if Den < 0 then
         Num := -Num;
         Den := -Den;
      end if;
      return (True, Num, Den);
   exception
      when Constraint_Error =>
         return
           (False,
            No_Value_Error ("1728 * 4 A^3 does not fit in i128"));
   end J_Invariant_Fraction;

   function J_Invariant (C : Curve) return Real_Result is
      F : constant Fraction_Result := J_Invariant_Fraction (C);
   begin
      if not F.Success then
         return (False, F.Err);
      end if;
      return
        (True,
         Long_Float (F.Numerator) / Long_Float (F.Denominator));
   end J_Invariant;

   function Reduce (V : I64; P : U64) return U64;

   function Reduce (V : I64; P : U64) return U64 is
      M : constant I128 := I128 (P);
      R : constant I128 := I128 (V) mod M;
   begin
      return U64 (R);
   end Reduce;

   function New_Curve_Fp (A, B : I64; P : U64) return Curve_Fp_Result is
   begin
      if P < 5 or else P >= 2 ** 62 then
         return
           (False, Invalid_Input_Error ("p", "must satisfy 5 <= p < 2^62"));
      end if;
      if not Is_Prime (P) then
         return (False, Invalid_Input_Error ("p", "must be prime"));
      end if;
      declare
         RA : constant U64 := Reduce (A, P);
         RB : constant U64 := Reduce (B, P);
         A3 : constant U64 := Mul_Mod (Mul_Mod (RA, RA, P), RA, P);
         D  : constant U64 :=
           Add_Mod
             (Mul_Mod (4, A3, P), Mul_Mod (27, Mul_Mod (RB, RB, P), P), P);
      begin
         if D = 0 then
            return
              (False,
               Invalid_Input_Error
                 ("a, b", "singular modulo p (bad prime)"));
         end if;
         return (True, (A => RA, B => RB, P => P));
      end;
   end New_Curve_Fp;

   function Modulus (C : Curve_Fp) return U64
   is (C.P);

   function Rhs (C : Curve_Fp; X : U64) return U64;

   function Rhs (C : Curve_Fp; X : U64) return U64 is
      X2 : constant U64 := Mul_Mod (X, X, C.P);
      T  : constant U64 := Add_Mod (X2, C.A, C.P);
   begin
      return Add_Mod (Mul_Mod (T, X, C.P), C.B, C.P);
   end Rhs;

   function Is_On_Curve (C : Curve_Fp; Pt : Point) return Boolean
   is (Pt.Infinite
       or else (Pt.X < C.P
                and then Pt.Y < C.P
                and then Mul_Mod (Pt.Y, Pt.Y, C.P) = Rhs (C, Pt.X)));

   function Neg (C : Curve_Fp; Pt : Point) return Point
   is (if Pt.Infinite
       then Pt
       else (False, Pt.X, Sub_Mod (0, Pt.Y, C.P)));

   function Double (C : Curve_Fp; Pt : Point) return Point is
      P : constant U64 := C.P;
   begin
      if Pt.Infinite or else Pt.Y = 0 then
         return Point_At_Infinity;
      end if;
      declare
         X2  : constant U64 := Mul_Mod (Pt.X, Pt.X, P);
         Top : constant U64 := Add_Mod (Mul_Mod (3, X2, P), C.A, P);
         L   : constant U64 :=
           Mul_Mod (Top, Inv_Mod (Mul_Mod (2, Pt.Y, P), P), P);
         X3  : constant U64 :=
           Sub_Mod (Mul_Mod (L, L, P), Mul_Mod (2, Pt.X, P), P);
         Y3  : constant U64 :=
           Sub_Mod (Mul_Mod (L, Sub_Mod (Pt.X, X3, P), P), Pt.Y, P);
      begin
         return (False, X3, Y3);
      end;
   end Double;

   function Add (C : Curve_Fp; P1, P2 : Point) return Point is
      P : constant U64 := C.P;
   begin
      if P1.Infinite then
         return P2;
      elsif P2.Infinite then
         return P1;
      elsif P1.X = P2.X then
         return
           (if Add_Mod (P1.Y, P2.Y, P) = 0
            then Point_At_Infinity
            else Double (C, P1));
      end if;
      declare
         L  : constant U64 :=
           Mul_Mod
             (Sub_Mod (P2.Y, P1.Y, P),
              Inv_Mod (Sub_Mod (P2.X, P1.X, P), P),
              P);
         X3 : constant U64 :=
           Sub_Mod (Sub_Mod (Mul_Mod (L, L, P), P1.X, P), P2.X, P);
         Y3 : constant U64 :=
           Sub_Mod (Mul_Mod (L, Sub_Mod (P1.X, X3, P), P), P1.Y, P);
      begin
         return (False, X3, Y3);
      end;
   end Add;

   function Scalar_Mul (C : Curve_Fp; Pt : Point; K : U64) return Point is
      Acc  : Point := Point_At_Infinity;
      Base : Point := Pt;
      N    : U64 := K;
   begin
      while N > 0 loop
         if N mod 2 = 1 then
            Acc := Add (C, Acc, Base);
         end if;
         Base := Double (C, Base);
         N := N / 2;
      end loop;
      return Acc;
   end Scalar_Mul;

   Legendre_Max : constant := 4096;
   Seed         : constant U64 := 16#9E37_79B9_7F4A_7C15#;
   Cap          : constant := 32;
   Tries        : constant := 200;

   procedure Plan (P : U64; Width, M : out U64);

   procedure Plan (P : U64; Width, M : out U64) is
      R : constant U64 := Isqrt (P) + 1;
   begin
      Width := 4 * R + 1;
      M := Isqrt (Width) / 2 + 1;
   end Plan;

   function Point_Count_Work_Len (P : U64) return Natural is
      Width, M : U64;
   begin
      Plan (P, Width, M);
      return Natural (M);
   end Point_Count_Work_Len;

   --  splitmix64; the arithmetic wraps modulo 2**64.
   function Next (State : in out U64) return U64;

   function Next (State : in out U64) return U64 is
      Z : U64;
   begin
      State := State + Seed;
      Z := State;
      Z := (Z xor (Z / 2 ** 30)) * 16#BF58_476D_1CE4_E5B9#;
      Z := (Z xor (Z / 2 ** 27)) * 16#94D0_49BB_1331_11EB#;
      return Z xor (Z / 2 ** 31);
   end Next;

   function Random_Point (C : Curve_Fp; State : in out U64) return Point;

   function Random_Point (C : Curve_Fp; State : in out U64) return Point is
      X : U64;
      R : U64;
      S : Root;
   begin
      loop
         X := Next (State) mod C.P;
         R := Rhs (C, X);
         if Legendre (R, C.P) = 1 then
            S := Sqrt_Mod (R, C.P);
            if S.Found then
               return (False, X, S.Value);
            end if;
         end if;
      end loop;
   end Random_Point;

   function Twist (C : Curve_Fp) return Curve_Fp;

   function Twist (C : Curve_Fp) return Curve_Fp is
      D  : U64 := 2;
   begin
      while Legendre (D, C.P) /= -1 loop
         D := D + 1;
      end loop;
      declare
         D2 : constant U64 := Mul_Mod (D, D, C.P);
      begin
         return
           (A => Mul_Mod (C.A, D2, C.P),
            B => Mul_Mod (C.B, Mul_Mod (D2, D, C.P), C.P),
            P => C.P);
      end;
   end Twist;

   function Point_Count_Legendre (C : Curve_Fp) return U64 is
      Total : Long_Long_Integer := Long_Long_Integer (C.P) + 1;
      X     : U64 := 0;
   begin
      while X < C.P loop
         Total := Total + Long_Long_Integer (Legendre (Rhs (C, X), C.P));
         X := X + 1;
      end loop;
      return U64 (Total);
   end Point_Count_Legendre;

   function Point_Count
     (C : Curve_Fp; Work : in out U64_Array) return U64_Result is
   begin
      if C.P <= Legendre_Max then
         return (True, Point_Count_Legendre (C));
      end if;
      return Point_Count_BSGS (C, Work);
   end Point_Count;

   type Cand_Array is array (0 .. Cap - 1) of U64;

   procedure Sort is new
     Ada.Containers.Generic_Array_Sort (Natural, U64, U64_Array);

   function Match_Baby
     (C : Curve_Fp; Pt, R : Point; M, Base : U64; Found : out U64)
     (C : Curve_Fp; Pt, R : Point; M, Base : U64; Found : out U64)
      return Boolean;

   function Match_Baby
     (C : Curve_Fp; Pt, R : Point; M, Base : U64; Found : out U64)
      return Boolean
   is
      S : Point := Pt;
   begin
      Found := 0;
      for J in 1 .. M loop
         if S = R then
            if Base < J then
               return False;
            end if;
            Found := Base - J;
            return True;
         end if;
         if Neg (C, S) = R then
            Found := Base + J;
            return True;
         end if;
         S := Add (C, S, Pt);
      end loop;
      return False;
   end Match_Baby;

   function In_Table (Table : U64_Array; X : U64) return Boolean;

   function In_Table (Table : U64_Array; X : U64) return Boolean is
      Lo : Integer := Table'First;
      Hi : Integer := Table'Last;
      Mid : Integer;
   begin
      while Lo <= Hi loop
         Mid := Lo + (Hi - Lo) / 2;
         if Table (Mid) = X then
            return True;
         elsif Table (Mid) < X then
            Lo := Mid + 1;
         else
            Hi := Mid - 1;
         end if;
      end loop;
      return False;
   end In_Table;

   --  All N in the interval with N Pt = O; False when the point has a small
   --  order or leaves more than Cap values.
   function Candidates
     (C           : Curve_Fp;
      Pt          : Point;
      Lo, Width, M : U64;
      Table       : in out U64_Array;
      Cands       : in out Cand_Array;
      Count       : out Natural) return Boolean;

   function Candidates
     (C           : Curve_Fp;
      Pt          : Point;
      Lo, Width, M : U64;
      Table       : in out U64_Array;
      Cands       : in out Cand_Array;
      Count       : out Natural) return Boolean
   is
      S     : Point := Pt;
      Step  : constant U64 := 2 * M + 1;
      Giant : Point;
      Base  : U64;
      R     : Point;
      Found : U64;
      Hit   : Boolean;
   begin
      Count := 0;
      for I in Table'Range loop
         if S.Infinite then
            return False;
         end if;
         Table (I) := S.X;
         S := Add (C, S, Pt);
      end loop;
      Sort (Table);
      for I in Table'First + 1 .. Table'Last loop
         if Table (I - 1) = Table (I) then
            return False;
         end if;
      end loop;
      Giant := Scalar_Mul (C, Pt, Step);
      if Giant.Infinite then
         return False;
      end if;
      Base := Lo + M;
      R := Scalar_Mul (C, Pt, Base);
      for Unused in 1 .. (Width + Step - 1) / Step loop
         Hit := False;
         Found := 0;
         if R.Infinite then
            Found := Base;
            Hit := True;
         elsif In_Table (Table, R.X) then
            Hit := Match_Baby (C, Pt, R, M, Base, Found);
         end if;
         if Hit then
            if Count >= Cap then
               return False;
            end if;
            Cands (Count) := Found;
            Count := Count + 1;
         end if;
         Base := Base + Step;
         R := Add (C, R, Giant);
      end loop;
      return True;
   end Candidates;

   function Point_Count_BSGS
     (C : Curve_Fp; Work : in out U64_Array) return U64_Result
   is
      P           : constant U64 := C.P;
      Width, M    : U64;
      Span        : U64;
      Lo          : U64;
      State       : U64 := Seed xor P;
      Cands       : Cand_Array := [others => 0];
      N, Kept     : Natural := 0;
      Tw          : Curve_Fp;
      On_Twist    : Boolean;
      Pt          : Point;
      Order       : U64;
      Ok          : Boolean;
   begin
      Plan (P, Width, M);
      if Work'Length < Natural (M) then
         return
           (False,
            Invalid_Input_Error
              ("work", "shorter than the baby-step length of the prime"));
      end if;
      Span := 2 * (Isqrt (P) + 1);
      Lo := (if P + 1 > Span + 1 then P + 1 - Span else 1);
      declare
         Table : U64_Array (Work'First .. Work'First + Natural (M) - 1);
      begin
         for Unused in 1 .. Tries loop
            Pt := Random_Point (C, State);
            Ok := Candidates (C, Pt, Lo, Width, M, Table, Cands, Kept);
            if Ok then
               N := Kept;
               exit;
            end if;
         end loop;
         Work (Table'Range) := Table;
      end;
      Tw := Twist (C);
      for I in 0 .. Tries - 1 loop
         if N = 1 then
            return (True, Cands (0));
         elsif N = 0 then
            exit;
         end if;
         On_Twist := I mod 2 = 1;
         Pt := Random_Point ((if On_Twist then Tw else C), State);
         Kept := 0;
         for J in 0 .. N - 1 loop
            Order := (if On_Twist then 2 * P + 2 - Cands (J) else Cands (J));
            if Scalar_Mul ((if On_Twist then Tw else C), Pt, Order).Infinite
            then
               Cands (Kept) := Cands (J);
               Kept := Kept + 1;
            end if;
         end loop;
         N := Kept;
      end loop;
      return
        (False,
         No_Convergence_Error
           ("the candidate list did not shrink to one value"));
   end Point_Count_BSGS;

   function Hasse_Ok (A_P : I64; P : U64) return Boolean;

   function Hasse_Ok (A_P : I64; P : U64) return Boolean is
      A : constant I128 := I128 (A_P);
   begin
      return A * A <= 4 * I128 (P);
   end Hasse_Ok;

   function Hasse_Error return Error;

   function Hasse_Error return Error
   is (Invalid_Input_Error ("a_p", "must satisfy |a_p| <= 2 sqrt(p)"));

   function Frobenius_Trace (P, Count : U64) return I64_Result is
      A : I128;
   begin
      if P < 2 or else P >= 2 ** 62 then
         return
           (False, Invalid_Input_Error ("p", "must satisfy 2 <= p < 2^62"));
      end if;
      A := I128 (P) + 1 - I128 (Count);
      if A < I128 (I64'First) or else A > I128 (I64'Last)
        or else not Hasse_Ok (I64 (A), P)
      then
         return
           (False,
            Invalid_Input_Error ("count", "outside the Hasse interval"));
      end if;
      return (True, I64 (A));
   end Frobenius_Trace;

   function Sato_Tate_Angle (A_P : I64; P : U64) return Real_Result is
      X : Long_Float;
   begin
      if P < 2 then
         return (False, Invalid_Input_Error ("p", "must be at least 2"));
      elsif not Hasse_Ok (A_P, P) then
         return (False, Hasse_Error);
      end if;
      X := Long_Float (A_P) / (2.0 * Fn.Sqrt (Long_Float (P)));
      X := Long_Float'Max (-1.0, Long_Float'Min (1.0, X));
      return (True, Fn.Arccos (X));
   end Sato_Tate_Angle;

   function Is_Finite (X : Long_Float) return Boolean;

   function Is_Finite (X : Long_Float) return Boolean
   is (X = X and then abs X <= Long_Float'Last);

   function Euler_Factor
     (A_P : I64; P : U64; Good : Boolean; S : Long_Float) return Real_Result
   is
      Lp, T, Q, Den, V : Long_Float;
   begin
      if P < 2 then
         return (False, Invalid_Input_Error ("p", "must be at least 2"));
      elsif not Is_Finite (S) then
         return (False, Invalid_Input_Error ("s", "must be finite"));
      elsif Good and then not Hasse_Ok (A_P, P) then
         return (False, Hasse_Error);
      end if;
      Lp := Fn.Log (Long_Float (P));
      T := Long_Float (A_P) * Fn.Exp (-S * Lp);
      Q := (if Good then Fn.Exp ((1.0 - 2.0 * S) * Lp) else 0.0);
      Den := 1.0 - T + Q;
      if Den = 0.0 then
         return
           (False,
            No_Value_Error ("the Euler factor is not a finite number"));
      end if;
      V := 1.0 / Den;
      if not Is_Finite (V) then
         return
           (False,
            No_Value_Error ("the Euler factor is not a finite number"));
      end if;
      return (True, V);
   end Euler_Factor;

   function Least_Factor (N : Positive) return Positive;

   function Least_Factor (N : Positive) return Positive is
      Q : Positive := 2;
   begin
      while Q * Q <= N loop
         if N mod Q = 0 then
            return Q;
         end if;
         Q := Q + 1;
      end loop;
      return N;
   end Least_Factor;

   function L_Coefficients
     (Ap : I64_Array; Bad : Boolean_Array; Output : in out I64_Array)
      return Status
   is
      Len : constant Natural := Output'Length;
      Off : constant Integer := Output'First - 1;
      function At_N (N : Positive) return I64
      is (Output (Off + N));
   begin
      if Ap'Length < Len or else Bad'Length < Len then
         return
           (False,
            Invalid_Input_Error ("ap", "ap and bad must be as long as out"));
      end if;
      for N in 1 .. Len loop
         declare
            Value : I64;
         begin
            if N = 1 then
               Value := 1;
            else
               declare
                  Q    : constant Positive := Least_Factor (N);
                  Pk   : Positive := 1;
                  E    : Natural := 0;
                  Rest : Positive := N;
               begin
                  while Rest mod Q = 0 loop
                     Rest := Rest / Q;
                     Pk := Pk * Q;
                     E := E + 1;
                  end loop;
                  if Rest > 1 then
                     Value := At_N (Pk) * At_N (Rest);
                  else
                     declare
                        Aq     : constant I64 := Ap (Ap'First - 1 + Q);
                        Is_Bad : constant Boolean := Bad (Bad'First - 1 + Q);
                     begin
                        if Is_Bad and then abs Aq > 1 then
                           return
                             (False,
                              Invalid_Input_Error
                                ("ap",
                                 "a_p of a bad prime must be -1, 0 or 1"));
                        end if;
                        if not Is_Bad and then not Hasse_Ok (Aq, U64 (Q)) then
                           return (False, Hasse_Error);
                        end if;
                        if E = 1 then
                           Value := Aq;
                        else
                           Value := Aq * At_N (Pk / Q);
                           if not Is_Bad then
                              Value := Value - I64 (Q) * At_N (Pk / Q / Q);
                           end if;
                        end if;
                     end;
                  end if;
               end;
            end if;
            Output (Off + N) := Value;
         end;
      end loop;
      return (Success => True);
   exception
      when Constraint_Error =>
         return
           (False, No_Value_Error ("a coefficient does not fit in i64"));
   end L_Coefficients;

   function L_Series (Coeffs : I64_Array; S : Long_Float) return L_Result is
      Total : Long_Float := 0.0;
      K     : Long_Float := 0.0;
      Tail  : Long_Float;
   begin
      if Coeffs'Length = 0 then
         return (False, Invalid_Input_Error ("coeffs", "must not be empty"));
      elsif not Is_Finite (S) or else S <= 1.5 then
         return
           (False,
            Invalid_Input_Error ("s", "must be a real number above 3/2"));
      end if;
      for A of Coeffs loop
         K := K + 1.0;
         Total := Total + Long_Float (A) * Fn.Exp (-S * Fn.Log (K));
      end loop;
      if S > 11.0 / 6.0 then
         Tail :=
           1.54 * Fn.Exp ((11.0 / 6.0 - S) * Fn.Log (K)) / (S - 11.0 / 6.0);
      else
         Tail := Infinity;
      end if;
      return (True, (Total, Tail));
   end L_Series;

   function L_Value_At_1
     (Coeffs : I64_Array; Conductor : U64; Root_Number : Integer)
      return L_Result
   is
      C, Total, N, W, Tail : Long_Float;
   begin
      if Coeffs'Length = 0 then
         return (False, Invalid_Input_Error ("coeffs", "must not be empty"));
      elsif Conductor = 0 or else Conductor > 2 ** 53 then
         return
           (False,
            Invalid_Input_Error ("conductor", "must satisfy 1 <= N <= 2^53"));
      elsif Root_Number /= 1 and then Root_Number /= -1 then
         return
           (False, Invalid_Input_Error ("root_number", "must be 1 or -1"));
      end if;
      C := 2.0 * Ada.Numerics.Pi / Fn.Sqrt (Long_Float (Conductor));
      Total := 0.0;
      N := 0.0;
      for A of Coeffs loop
         N := N + 1.0;
         Total := Total + Long_Float (A) / N * Fn.Exp (-C * N);
      end loop;
      W := Long_Float (Root_Number);
      Tail := 2.0 * Fn.Exp (-C * (N + 1.0)) / (1.0 - Fn.Exp (-C));
      return (True, ((1.0 + W) * Total, (1.0 + W) * Tail));
   end L_Value_At_1;

end Ricemath_Elliptic_Modular.Curve;
