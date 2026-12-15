with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Jacobi_Complex
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   use Ops;
   use type Cx.Complex_Result;

   function Fail (E : Error) return Triple_Result
   is (False, E);

   function Part (R : Cx.Complex_Result) return Triple_Result
   is (False, R.Err);

   function Jacobi_Sn_Cn_Dn_Complex
     (Z : Complex; M : Real) return Triple_Result
   is
      One_M    : constant Real := 1.0 - M;
      Real_Sc  : Real_Jacobi.Triple_Result;
      Imag_Sc  : Real_Jacobi.Triple_Result;
      S, C, D  : Real;
      S1, C1, D1 : Real;
      Den      : Real;
      Sn, Cn, Dn : Cx.Complex_Result;
   begin
      if not Is_Finite (M) then
         return Fail (Invalid_Input_Error ("m", "must be finite"));
      elsif not (M >= 0.0 and then M <= 1.0) then
         return
           Fail
             (Invalid_Input_Error ("m", "outside the domain of the function"));
      elsif not Cx.Is_Finite (Z) then
         return
           Fail (Invalid_Input_Error ("z", "both parts must be finite"));
      end if;
      Real_Sc := Real_Jacobi.Jacobi_Sn_Cn_Dn (Z.Re, M);
      if not Real_Sc.Success then
         return Fail (Real_Sc.Err);
      end if;
      Imag_Sc := Real_Jacobi.Jacobi_Sn_Cn_Dn (Z.Im, One_M);
      if not Imag_Sc.Success then
         return Fail (Imag_Sc.Err);
      end if;
      S := Real_Sc.Sn;
      C := Real_Sc.Cn;
      D := Real_Sc.Dn;
      S1 := Imag_Sc.Sn;
      C1 := Imag_Sc.Cn;
      D1 := Imag_Sc.Dn;
      Den := C1 * C1 + M * (S * S) * (S1 * S1);
      if Den = 0.0 then
         return
           Fail (No_Value_Error ("a pole of the complex Jacobi functions"));
      end if;
      Sn := Cx.Value_C ((S * D1 / Den, C * D * S1 * C1 / Den));
      Cn := Cx.Value_C ((C * C1 / Den, -(S * D * S1 * D1) / Den));
      Dn := Cx.Value_C ((D * C1 * D1 / Den, -(M * S * C * S1) / Den));
      if not Sn.Success then
         return Part (Sn);
      elsif not Cn.Success then
         return Part (Cn);
      elsif not Dn.Success then
         return Part (Dn);
      end if;
      return (True, Sn.Value, Cn.Value, Dn.Value);
   end Jacobi_Sn_Cn_Dn_Complex;

   function Jacobi_Sn_Complex (Z : Complex; M : Real) return Result is
      T : constant Triple_Result := Jacobi_Sn_Cn_Dn_Complex (Z, M);
   begin
      return (if T.Success then (True, T.Sn) else (False, T.Err));
   end Jacobi_Sn_Complex;

   function Jacobi_Cn_Complex (Z : Complex; M : Real) return Result is
      T : constant Triple_Result := Jacobi_Sn_Cn_Dn_Complex (Z, M);
   begin
      return (if T.Success then (True, T.Cn) else (False, T.Err));
   end Jacobi_Cn_Complex;

   function Jacobi_Dn_Complex (Z : Complex; M : Real) return Result is
      T : constant Triple_Result := Jacobi_Sn_Cn_Dn_Complex (Z, M);
   begin
      return (if T.Success then (True, T.Dn) else (False, T.Err));
   end Jacobi_Dn_Complex;

end Ricemath_Elliptic_Modular.Jacobi_Complex;
