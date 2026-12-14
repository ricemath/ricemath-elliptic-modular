--  Ada adaptation of libm 0.2.16, src/math/generic/round.rs and scalbn.rs.
--  SPDX-License-Identifier: MIT. See ../LIBM-NOTICE.
--  SPARK_Mode is Off: these helpers require IEEE float arithmetic.

package body Ricemath_Elliptic_Modular.Floats
  with SPARK_Mode => Off
is
   function Round (X : Real) return Real is
      Offset : constant Real := 0.5 - 0.25 * Epsilon;
   begin
      return Real'Truncation (X + Real'Copy_Sign (Offset, X));
   end Round;

   function Scalbn (X : Real; Exponent : Integer) return Real is
      Emax            : constant Integer := Real'Machine_Emax - 1;
      Emin            : constant Integer := Real'Machine_Emin - 1;
      Power_Max       : constant Real := 2.0**Emax;
      Power_Min       : constant Real := 2.0**Emin;
      Subnormal_Power : constant Real := 2.0**Real'Machine_Mantissa;
      Multiplier      : constant Real := Power_Min * Subnormal_Power;
      Adjustment      : constant Integer := -Emin - Real'Machine_Mantissa;
      Value           : Real := X;
      N               : Integer := Exponent;
   begin
      if N > Emax then
         Value := Value * Power_Max;
         N := N - Emax;
         if N > Emax then
            Value := Value * Power_Max;
            N := N - Emax;
            if N > Emax then
               N := Emax;
            end if;
         end if;
      elsif N < Emin then
         Value := Value * Multiplier;
         N := N + Adjustment;
         if N < Emin then
            Value := Value * Multiplier;
            N := N + Adjustment;
            if N < Emin then
               N := Emin;
            end if;
         end if;
      end if;
      return Value * (2.0**N);
   end Scalbn;
end Ricemath_Elliptic_Modular.Floats;
