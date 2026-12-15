with Ricemath_Elliptic_Modular.Float_Ops;

package body Ricemath_Elliptic_Modular.Complex_Ops
  with SPARK_Mode => Off  --  Float arithmetic uses Ada elementary functions.
is
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);

   function Is_Finite (Z : Complex) return Boolean
   is (Ops.Is_Finite (Z.Re) and then Ops.Is_Finite (Z.Im));

   function Check_Finite_C (Name : String; Z : Complex) return Complex_Result
   is (if Is_Finite (Z)
       then (True, Z)
       else
         (False, Invalid_Input_Error (Name, "both parts must be finite")));

   function Value_C (Z : Complex) return Complex_Result
   is (if Is_Finite (Z)
       then (True, Z)
       else
         (False,
          No_Value_Error ("the result is not a finite value of the type")));

   function "+" (L, R : Complex) return Complex
   is (L.Re + R.Re, L.Im + R.Im);

   function "-" (L, R : Complex) return Complex
   is (L.Re - R.Re, L.Im - R.Im);

   function "-" (Z : Complex) return Complex
   is (-Z.Re, -Z.Im);

   function "*" (L, R : Complex) return Complex
   is (L.Re * R.Re - L.Im * R.Im, L.Re * R.Im + L.Im * R.Re);

   function "/" (L, R : Complex) return Complex is
      Q, D : Real;
   begin
      if abs R.Re >= abs R.Im then
         Q := R.Im / R.Re;
         D := R.Re + R.Im * Q;
         return ((L.Re + L.Im * Q) / D, (L.Im - L.Re * Q) / D);
      else
         Q := R.Re / R.Im;
         D := R.Re * Q + R.Im;
         return ((L.Re * Q + L.Im) / D, (L.Im * Q - L.Re) / D);
      end if;
   end "/";

   function Scale (Z : Complex; K : Real) return Complex
   is (Z.Re * K, Z.Im * K);

   function Abs_C (Z : Complex) return Real
   is (Ops.Hypot (Z.Re, Z.Im));

   function Arg (Z : Complex) return Real
   is (Ops.Atan2 (Z.Im, Z.Re));

   function Exp (Z : Complex) return Complex is
      E : constant Real := Ops.Exp (Z.Re);
   begin
      return (E * Ops.Cos (Z.Im), E * Ops.Sin (Z.Im));
   end Exp;

   function Sqrt (Z : Complex) return Complex is
      R, T : Real;
   begin
      if Z.Re = 0.0 and then Z.Im = 0.0 then
         return (0.0, Z.Im);
      end if;
      R := Abs_C (Z);
      if Z.Re >= 0.0 then
         T := Ops.Sqrt ((R + Z.Re) * 0.5);
         return (T, Z.Im / (T + T));
      end if;
      T := Ops.Sqrt ((R - Z.Re) * 0.5);
      if Z.Im < 0.0
        or else (Z.Im = 0.0 and then Real'Copy_Sign (1.0, Z.Im) < 0.0)
      then
         return (abs Z.Im / (T + T), -T);
      end if;
      return (abs Z.Im / (T + T), T);
   end Sqrt;

end Ricemath_Elliptic_Modular.Complex_Ops;
