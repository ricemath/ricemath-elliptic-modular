with Ada.Numerics;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Jacobi
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Ops;
   function Finite (Name : String; X : Real) return Result
   is (if Is_Finite (X)
       then (True, 0.0)
       else (False, Invalid_Input_Error (Name, "must be finite")));
   function Checked (Name : String; X, Lo, Hi : Real) return Result
   is (if not Is_Finite (X)
       then Finite (Name, X)
       elsif X >= Lo and then X <= Hi
       then (True, 0.0)
       else
         (False,
          Invalid_Input_Error (Name, "outside the domain of the function")));
   type Values (Success : Boolean := False) is record
      case Success is
         when True =>
            Sn, Cn, Dn, Am : Real;

         when False =>
            Err : Error;
      end case;
   end record;
   function Hyperbolic (U : Real) return Values;
   function Hyperbolic (U : Real) return Values is
      Phi         : constant Real := Atan (Sinh (U));
      Cn          : constant Real := 1.0 / Cosh (U);
      C64_Half_Pi : constant Long_Float := Ada.Numerics.Pi / 2.0;
   begin
      Phi := Atan (Sinh (U));
      Cn := 1.0 / Cosh (U);
      return (True, Sin (Phi), Cn, Cn, Phi);
   exception
      when Constraint_Error =>
         --  Ada hyperbolic overflow replaces Rust's infinities. The Jacobi
         --  values have already rounded to their finite limits here.
         return
           (True,
            (if U < 0.0 then -1.0 else 1.0),
            0.0,
            0.0,
            (if U < 0.0 then -Real (C64_Half_Pi) else Real (C64_Half_Pi)));
   end Hyperbolic;
   function Landen (U, M : Real) return Values;
   function Landen (U, M : Real) return Values is
      R              : Result := Checked ("m", M, 0.0, 1.0);
      type Vector is array (0 .. 29) of Real;
      A, C           : Vector := [others => 0.0];
      B, An, Phi, Cn : Real;
      N              : Natural := 0;
   begin
      if not R.Success then
         return (False, R.Err);
      end if;
      R := Finite ("u", U);
      if not R.Success then
         return (False, R.Err);
      end if;
      if M = 1.0 then
         return Hyperbolic (U);
      end if;
      A (0) := 1.0;
      C (0) := Sqrt (M);
      B := Sqrt (1.0 - M);
      while abs C (N) > Epsilon * A (N) loop
         N := N + 1;
         if N = A'Length then
            return
              (False,
               No_Convergence_Error ("the descending Landen transformation"));
         end if;
         An := (A (N - 1) + B) * 0.5;
         C (N) := (C (N - 1) * C (N - 1)) / (4.0 * An);
         B := Sqrt (A (N - 1) * B);
         A (N) := An;
      end loop;
      Phi := Scalbn (U * A (N), N);
      for I in reverse 1 .. N loop
         Phi := (Phi + Asin (C (I) / A (I) * Sin (Phi))) * 0.5;
      end loop;
      Cn := Cos (Phi);
      return (True, Sin (Phi), Cn, Sqrt ((1.0 - M) + M * Cn * Cn), Phi);
   end Landen;
   function Jacobi_Sn_Cn_Dn (U, M : Real) return Triple_Result is
      V : constant Values := Landen (U, M);
   begin
      return (if V.Success then (True, V.Sn, V.Cn, V.Dn) else (False, V.Err));
   end Jacobi_Sn_Cn_Dn;
   type Part is (Sine, Cosine, Delta_Value, Amplitude);
   function Select_Value (V : Values; P : Part) return Result
   is (if not V.Success
       then (False, V.Err)
       else
         (True,
          (case P is
             when Sine        => V.Sn,
             when Cosine      => V.Cn,
             when Delta_Value => V.Dn,
             when Amplitude   => V.Am)));
   function Jacobi_Sn (U, M : Real) return Result
   is (Select_Value (Landen (U, M), Sine));
   function Jacobi_Cn (U, M : Real) return Result
   is (Select_Value (Landen (U, M), Cosine));
   function Jacobi_Dn (U, M : Real) return Result
   is (Select_Value (Landen (U, M), Delta_Value));
   function Jacobi_Am (U, M : Real) return Result
   is (Select_Value (Landen (U, M), Amplitude));
   function Jacobi_Sn_Cn_Dn_Any_M (U, M : Real) return Triple_Result is
      Check : Result := Finite ("m", M);
      V     : Triple_Result;
      N, R  : Real;
   begin
      if not Check.Success then
         return (False, Check.Err);
      end if;
      Check := Finite ("u", U);
      if not Check.Success then
         return (False, Check.Err);
      end if;
      if M > 1.0 then
         R := Sqrt (M);
         V := Jacobi_Sn_Cn_Dn (U * R, 1.0 / M);
         return (if V.Success then (True, V.Sn / R, V.Dn, V.Cn) else V);
      elsif M < 0.0 then
         N := 1.0 - M;
         R := Sqrt (N);
         V := Jacobi_Sn_Cn_Dn (U * R, -M / N);
         return
           (if V.Success
            then (True, V.Sn / (V.Dn * R), V.Cn / V.Dn, 1.0 / V.Dn)
            else V);
      end if;
      return Jacobi_Sn_Cn_Dn (U, M);
   end Jacobi_Sn_Cn_Dn_Any_M;
   function Any_Part (U, M : Real; P : Part) return Result;
   function Any_Part (U, M : Real; P : Part) return Result is
      V : constant Triple_Result := Jacobi_Sn_Cn_Dn_Any_M (U, M);
   begin
      return
        (if not V.Success
         then (False, V.Err)
         else
           (True,
            (case P is
               when Sine   => V.Sn,
               when Cosine => V.Cn,
               when others => V.Dn)));
   end Any_Part;
   function Jacobi_Sn_Any_M (U, M : Real) return Result
   is (Any_Part (U, M, Sine));
   function Jacobi_Cn_Any_M (U, M : Real) return Result
   is (Any_Part (U, M, Cosine));
   function Jacobi_Dn_Any_M (U, M : Real) return Result
   is (Any_Part (U, M, Delta_Value));
   function Check_Inverse (X, M : Real) return Result;
   function Check_Inverse (X, M : Real) return Result is
      R : Result := Finite ("x", X);
   begin
      if not R.Success then
         return R;
      end if;
      R := Checked ("m", M, 0.0, 1.0);
      return R;
   end Check_Inverse;
   function Jacobi_Arcsn (X, M : Real) return Result is
      R : Result := Checked ("x", X, -1.0, 1.0);
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_Inverse (X, M);
      return (if R.Success then Integrals.Ellipf (Asin (X), M) else R);
   end Jacobi_Arcsn;
   function Jacobi_Arccn (X, M : Real) return Result is
      R : Result := Checked ("x", X, -1.0, 1.0);
   begin
      if not R.Success then
         return R;
      end if;
      R := Check_Inverse (X, M);
      if not R.Success then
         return R;
      end if;
      return Integrals.Ellipf (Atan2 (Sqrt ((1.0 - X) * (1.0 + X)), X), M);
   end Jacobi_Arccn;
   function Jacobi_Arcdn (X, M : Real) return Result is
      R : Result := Check_Inverse (X, M);
      S : Real;
   begin
      if not R.Success then
         return R;
      end if;
      if M <= 0.0 then
         return (False, Invalid_Input_Error ("m", "m must be greater than 0"));
      end if;
      R := Checked ("x", X, Sqrt (1.0 - M), 1.0);
      if not R.Success then
         return R;
      end if;
      S := Min (Sqrt ((1.0 - X) * (1.0 + X) / M), 1.0);
      return Integrals.Ellipf (Asin (S), M);
   end Jacobi_Arcdn;
   function Jacobi_Epsilon (U, M : Real) return Result is
      R : constant Result := Jacobi_Am (U, M);
   begin
      return
        (if R.Success then Integrals.Ellipe_Incomplete (R.Value, M) else R);
   end Jacobi_Epsilon;
   function Jacobi_Zeta (U, M : Real) return Result is
      Ep    : constant Result := Jacobi_Epsilon (U, M);
      E, K  : Result;
      Ratio : Real;
   begin
      if not Ep.Success or else M = 1.0 then
         return Ep;
      end if;
      E := Integrals.Ellipe (M);
      if not E.Success then
         return E;
      end if;
      K := Integrals.Ellipk (M);
      if not K.Success then
         return K;
      end if;
      Ratio := E.Value / K.Value;
      return (True, Ep.Value - U * Ratio);
   end Jacobi_Zeta;
end Ricemath_Elliptic_Modular.Jacobi;
