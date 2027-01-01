with Ada.Numerics;

package body Ricemath_Elliptic_Modular.Weierstrass
  with SPARK_Mode => Off
is
   use Th.Cx;

   C64_Pi : constant Long_Float := Ada.Numerics.Pi;
   Pi     : constant Real := Real (C64_Pi);

   function To_Eta (Z : Complex) return Et.Complex
   is (Z.Re, Z.Im);

   function To_Th (Z : Et.Complex) return Complex
   is (Z.Re, Z.Im);

   function Zeta_Sigma (Z, Tau : Complex; Sig : Boolean) return Result is
      Reduced : constant Et.Group.Reduce_Result :=
        Et.Group.Reduce_Tau (To_Eta (Tau));
      Zc      : constant Th.Cx.Complex_Result := Th.Cx.Check_Finite_C ("z", Z);
   begin
      if not Reduced.Success then
         return (False, Reduced.Err);
      end if;
      if not Zc.Success then
         return (False, Zc.Err);
      end if;

      declare
         N  : constant Real := Real'Rounding (Z.Im / Tau.Im);
         X  : constant Real := Z.Re - N * Tau.Re;
         Y  : constant Real := Z.Im - N * Tau.Im;
         R  : constant Et.Group.Reduced := Reduced.Value;
         Tr : constant Complex := To_Th (R.Tau);
         S  : constant Complex :=
           To_Th (Et.Group.Automorphy_Factor (R, To_Eta (Tau)));
         W  : constant Th.Cx.Complex_Result := Th.Cx.Value_C (Z / S);
         Q  : constant Complex := Th.Cx.Exp ((-Pi * Tr.Im, Pi * Tr.Re));
         E2 : constant Et.Result := Et.Eisenstein_E2 (R.Tau);
      begin
         if Y = 0.0 and then X = Real'Rounding (X) then
            if Sig then
               return (True, (0.0, 0.0));
            end if;
            return
              (False,
               No_Value_Error ("a pole of the Weierstrass zeta function"));
         end if;

         if not W.Success then
            return (False, W.Err);
         end if;
         if not E2.Success then
            return (False, E2.Err);
         end if;

         declare
            E : constant Complex :=
              Th.Cx.Scale (To_Th (E2.Value), Pi * Pi / 3.0);
            V : constant Complex := Th.Cx.Scale (W.Value, Pi);
            A : constant Th.Result := Th.Theta (1, V, Q);
         begin
            if not A.Success then
               return A;
            end if;

            if Sig then
               declare
                  D : constant Th.Result :=
                    Th.Theta (1, (0.0, 0.0), Q, Derivative => True);
               begin
                  if not D.Success then
                     return D;
                  end if;
                  declare
                     Dd : constant Complex := Th.Cx.Scale (D.Value, Pi);
                     Ex : constant Complex :=
                       Th.Cx.Exp (Th.Cx.Scale (E * W.Value * W.Value, 0.5));
                  begin
                     return Th.Cx.Value_C (S * Ex * A.Value / Dd);
                  end;
               end;
            end if;

            declare
               D : constant Th.Result :=
                 Th.Theta (1, V, Q, Derivative => True);
            begin
               if not D.Success then
                  return D;
               end if;
               return
                 Th.Cx.Value_C
                   ((E * W.Value + Th.Cx.Scale (D.Value / A.Value, Pi)) / S);
            end;
         end;
      end;
   end Zeta_Sigma;

   function Zeta (Z, Tau : Complex) return Result
   is (Zeta_Sigma (Z, Tau, False));

   function Sigma (Z, Tau : Complex) return Result
   is (Zeta_Sigma (Z, Tau, True));

   function P_Or_Prime
     (Z, Tau : Complex; Derivative : Boolean) return Result
   is
      Reduced : constant Et.Group.Reduce_Result :=
        Et.Group.Reduce_Tau (To_Eta (Tau));
      Zc      : constant Th.Cx.Complex_Result := Th.Cx.Check_Finite_C ("z", Z);
   begin
      if not Reduced.Success then
         return (False, Reduced.Err);
      end if;
      if not Zc.Success then
         return (False, Zc.Err);
      end if;

      declare
         N  : constant Real := Real'Rounding (Z.Im / Tau.Im);
         X  : constant Real := Z.Re - N * Tau.Re;
         Y  : constant Real := Z.Im - N * Tau.Im;
         R  : constant Et.Group.Reduced := Reduced.Value;
         Tr : constant Complex := To_Th (R.Tau);
         S  : constant Complex :=
           To_Th (Et.Group.Automorphy_Factor (R, To_Eta (Tau)));
         W0 : constant Th.Cx.Complex_Result := Th.Cx.Value_C (Z / S);
      begin
         if not W0.Success then
            return (False, W0.Err);
         end if;

         declare
            --  Both lattice periods are removed before the theta quotients.
            W1 : constant Complex :=
              W0.Value - Th.Cx.Scale (Tr, Real'Rounding (W0.Value.Im / Tr.Im));
            W  : constant Complex := (W1.Re - Real'Rounding (W1.Re), W1.Im);
            Q  : constant Complex := Th.Cx.Exp ((-Pi * Tr.Im, Pi * Tr.Re));
            V  : constant Complex := Th.Cx.Scale (W, Pi);
            A  : constant Th.Result := Th.Theta (1, V, Q);
         begin
            if not A.Success then
               return A;
            end if;
            if (A.Value.Re = 0.0 and then A.Value.Im = 0.0)
              or else (Y = 0.0 and then X = Real'Rounding (X))
            then
               return
                 (False,
                  No_Value_Error ("a pole of the Weierstrass function"));
            end if;

            declare
               T2  : constant Th.Result := Th.Theta (2, (0.0, 0.0), Q);
               T3  : constant Th.Result := Th.Theta (3, (0.0, 0.0), Q);
               T4z : constant Th.Result := Th.Theta (4, (0.0, 0.0), Q);
               T2v : constant Th.Result := Th.Theta (2, V, Q);
               T3v : constant Th.Result := Th.Theta (3, V, Q);
               D   : constant Th.Result := Th.Theta (4, V, Q);
            begin
               if not T2.Success then
                  return T2;
               elsif not T3.Success then
                  return T3;
               elsif not T4z.Success then
                  return T4z;
               elsif not T2v.Success then
                  return T2v;
               elsif not T3v.Success then
                  return T3v;
               elsif not D.Success then
                  return D;
               end if;

               if not Derivative then
                  declare
                     Ratio : constant Complex :=
                       T2.Value * T3.Value * D.Value / A.Value;
                     T22   : constant Complex := T2.Value * T2.Value;
                     T32   : constant Complex := T3.Value * T3.Value;
                  begin
                     return
                       Th.Cx.Value_C
                         (Th.Cx.Scale
                            (Ratio * Ratio
                             - Th.Cx.Scale
                                 (T22 * T22 + T32 * T32, 1.0 / 3.0),
                             Pi * Pi)
                          / (S * S));
                  end;
               end if;

               declare
                  Product : constant Complex :=
                    T2.Value * T3.Value * T4z.Value;
                  Num     : constant Complex :=
                    Product
                    * Product
                    * T2v.Value
                    * T3v.Value
                    * D.Value
                    / (A.Value * A.Value * A.Value);
               begin
                  return
                    Th.Cx.Value_C
                      (Th.Cx.Scale (Num, -2.0 * Pi * Pi * Pi) / (S * S * S));
               end;
            end;
         end;
      end;
   end P_Or_Prime;

   function P (Z, Tau : Complex) return Result
   is (P_Or_Prime (Z, Tau, False));

   function P_Prime (Z, Tau : Complex) return Result
   is (P_Or_Prime (Z, Tau, True));

end Ricemath_Elliptic_Modular.Weierstrass;
