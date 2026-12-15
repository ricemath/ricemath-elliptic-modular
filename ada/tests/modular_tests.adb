with Ada.Numerics;
with Ada.Numerics.Long_Elementary_Functions;
with AUnit.Assertions;          use AUnit.Assertions;
with Fixture_Reader;            use Fixture_Reader;
with Replay;
with Ada.Text_IO;
with Ricemath_Elliptic_Modular.Modular;
with Ricemath_Elliptic_Modular; use Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Eta;
with Ricemath_Elliptic_Modular.Jacobi_Complex;

package body Modular_Tests is
   package JC is new Ricemath_Elliptic_Modular.Jacobi_Complex (Real);
   package E is new Ricemath_Elliptic_Modular.Eta (Real);
   package G renames E.Group;
   use type G.Complex;
   use type JC.Complex;
   Eps    : constant Long_Float := Long_Float (Real'Epsilon);
   Suffix : constant String := (if Real'Size = 32 then "_f32" else "");

   package Forms is
      procedure Run;
   end Forms;
   package body Forms is
      package M is new Ricemath_Elliptic_Modular.Modular (Real);
      use M.Cx;
      function N (S : String) return Long_Float
      is (Fixture_Reader.Num ((if S = "NaN" then "nan" else S)));
      type Which is (E4, E6, Disc, J, G2, G3);
      function Eval (F : Which; Z : M.Complex) return M.Result
      is (case F is
            when E4   => M.Eisenstein_E4 (Z),
            when E6   => M.Eisenstein_E6 (Z),
            when Disc => M.Modular_Discriminant (Z),
            when J    => M.Klein_J (Z),
            when G2   => M.Weierstrass_G2 (Z),
            when G3   => M.Weierstrass_G3 (Z));
      procedure Values is
         T        : constant Table :=
           Read ("tests/fixtures/values" & Suffix & ".tsv");
         Failures : String_Vectors.Vector;
         Counts   : constant array (E4 .. J) of Natural :=
           [24,
            (if Real'Size = 32 then 22 else 24),
            (if Real'Size = 32 then 20 else 22),
            24];
         Errors   : constant array (E4 .. J) of Natural :=
           [5, 5, 5, (if Real'Size = 32 then 9 else 7)];
         function Key (F : Which) return String
         is (case F is
               when E4     => "eisenstein_e4",
               when E6     => "eisenstein_e6",
               when Disc   => "modular_discriminant",
               when others => "klein_j");
      begin
         for F in E4 .. J loop
            declare
               Rep : Replay.Report;
            begin
               for Row of T.Rows loop
                  if Row (Column (T, "function")) = Key (F) then
                     declare
                        Z : constant M.Complex :=
                          (Real (N (Row (Column (T, "a")))),
                           Real (N (Row (Column (T, "a_im")))));
                        R : constant M.Result := Eval (F, Z);
                     begin
                        Replay.Check_Row
                          (Key (F),
                           T,
                           Row,
                           Eps,
                           not R.Success,
                           (if R.Success then No_Value_Error ("") else R.Err),
                           (if R.Success
                            then Long_Float (R.Value.Re)
                            else 0.0),
                           (if R.Success
                            then Long_Float (R.Value.Im)
                            else 0.0),
                           Rep,
                           Failures);
                     end;
                  end if;
               end loop;
               Assert
                 (Rep.Rows = Counts (F) and Rep.Error_Rows = Errors (F),
                  Key (F));
            end;
         end loop;
         Assert
           (Failures.Is_Empty,
            (if Failures.Is_Empty then "" else Failures.First_Element));
      end Values;
      function Split (Line : String) return String_Vectors.Vector is
         Fields : String_Vectors.Vector;
         Start  : Positive := Line'First;
      begin
         for I in Line'Range loop
            if Line (I) = ASCII.HT then
               Fields.Append (Line (Start .. I - 1));
               Start := I + 1;
            end if;
         end loop;
         Fields.Append (Line (Start .. Line'Last));
         return Fields;
      end Split;
      procedure Invariants is
         File  : Ada.Text_IO.File_Type;
         Count : Natural := 0;
      begin
         Ada.Text_IO.Open
           (File,
            Ada.Text_IO.In_File,
            "tests/data/weierstrass" & Suffix & ".tsv");
         while not Ada.Text_IO.End_Of_File (File) loop
            declare
               Row : constant String_Vectors.Vector :=
                 Split (Ada.Text_IO.Get_Line (File));
            begin
               if Row (0) = "weierstrass_g2" then
                  Count := Count + 1;
                  for F in G2 .. G3 loop
                     declare
                        Offset        : constant Natural :=
                          (if F = G2 then 6 else 10);
                        R             : constant M.Result :=
                          Eval (F, (Real (N (Row (3))), Real (N (Row (4)))));
                        Dx, Dy, Bound : Long_Float;
                     begin
                        if Row (5) /= "ok" then
                           Assert
                             (not R.Success
                              and then R.Err.Kind = Invalid_Input
                              and then Texts.To_String (R.Err.Name) = Row (5),
                              "invariant error");
                        else
                           Assert (R.Success, "invariant value");
                           Dx := Long_Float (R.Value.Re) - N (Row (Offset));
                           Dy :=
                             Long_Float (R.Value.Im) - N (Row (Offset + 1));
                           Bound :=
                             N (Row (Offset + 2)) * N (Row (Offset + 3)) * Eps;
                           Assert
                             (Ada.Numerics.Long_Elementary_Functions.Sqrt
                                (Dx * Dx + Dy * Dy)
                              <= Bound,
                              "invariant bound");
                        end if;
                     end;
                  end loop;
               end if;
            end;
         end loop;
         Ada.Text_IO.Close (File);
         Assert (Count = 8, "all invariant pairs");
      end Invariants;
      procedure Close (A, B : M.Complex; K : Real := 256.0) is
      begin
         Assert
           (Abs_C (A - B) <= K * Real'Epsilon * (1.0 + Abs_C (B)), "identity");
      end Close;
      procedure Run is
         Points      : constant array (1 .. 4) of M.Complex :=
           [(0.1, 0.8), (0.3, 0.2), (-0.4, 1.7), (0.0, 2.0)];
         Rho         : constant M.Complex :=
           (-0.5,
            Real (Ada.Numerics.Long_Elementary_Functions.Sqrt (3.0) / 2.0));
         A, B, D, Z2 : M.Complex;
      begin
         Values;
         Invariants;
         Close (Eval (J, (0.0, 1.0)).Value, (1728.0, 0.0), 64.0);
         Close (Eval (J, Rho).Value, (0.0, 0.0));
         Close (Eval (E4, Rho).Value, (0.0, 0.0), 64.0);
         Close (Eval (E6, (0.0, 1.0)).Value, (0.0, 0.0), 64.0);
         for Z of Points loop
            A := Eval (E4, Z).Value;
            B := Eval (J, Z).Value;
            Z2 := Z * Z;
            Close (Eval (E4, Z + M.Complex'(1.0, 0.0)).Value, A, 64.0);
            Close (Eval (J, Z + M.Complex'(1.0, 0.0)).Value, B);
            Close (Eval (E4, M.Complex'(-1.0, 0.0) / Z).Value, Z2 * Z2 * A);
            Close (Eval (J, M.Complex'(-1.0, 0.0) / Z).Value, B);
            B := Eval (E6, Z).Value;
            D := Eval (Disc, Z).Value;
            Assert
              (Abs_C (Scale (D, 1728.0) - (A * A * A - B * B))
               <= Real'Max (1.0E-12, 64.0 * Real'Epsilon)
                  * (Abs_C (A)**3 + Abs_C (B)**2),
               "discriminant identity");
         end loop;
      end Run;
   end Forms;

   type Which is (Sn, Cn, Dn, Eta);

   --  Given the fixture rows of a complex function, when each row is
   --  evaluated, then route O holds, and error rows match kind and name.
   function Replay_Rows
     (T : Table; Fn : Which; Name : String) return Replay.Report
   is
      Rep      : Replay.Report;
      Failures : String_Vectors.Vector;
      C_Fn     : constant Natural := Column (T, "function");
   begin
      for I in T.Rows.First_Index .. T.Rows.Last_Index loop
         declare
            Row    : constant String_Vectors.Vector := T.Rows (I);
            Z      : JC.Complex;
            M      : Real := 0.0;
            Failed : Boolean;
            Err    : Error := No_Value_Error ("");
            V      : JC.Complex := (0.0, 0.0);
         begin
            if Row (C_Fn) = Name then
               Z :=
                 (Real (Num (Row (Column (T, "a")))),
                  Real (Num (Row (Column (T, "a_im")))));
               if Fn /= Eta then
                  M := Real (Num (Row (Column (T, "b"))));
                  declare
                     R : constant JC.Result :=
                       (case Fn is
                          when Sn     => JC.Jacobi_Sn_Complex (Z, M),
                          when Cn     => JC.Jacobi_Cn_Complex (Z, M),
                          when others => JC.Jacobi_Dn_Complex (Z, M));
                  begin
                     Failed := not R.Success;
                     if Failed then
                        Err := R.Err;
                     else
                        V := R.Value;
                     end if;
                  end;
               else
                  declare
                     R : constant E.Result := E.Dedekind_Eta ((Z.Re, Z.Im));
                  begin
                     Failed := not R.Success;
                     if Failed then
                        Err := R.Err;
                     else
                        V := (R.Value.Re, R.Value.Im);
                     end if;
                  end;
               end if;
               Replay.Check_Row
                 (Name & Natural'Image (I),
                  T,
                  Row,
                  Eps,
                  Failed,
                  Err,
                  Long_Float (V.Re),
                  Long_Float (V.Im),
                  Rep,
                  Failures);
            end if;
         end;
      end loop;
      Assert
        (Failures.Is_Empty,
         (if Failures.Is_Empty then "" else Failures.First_Element));
      return Rep;
   end Replay_Rows;

   --  Given reduce.tsv, when each tau is reduced, then the point and the
   --  matrix satisfy the fixture; exact rows also give a, b, c, d and r.
   procedure Reduce_Replay is
      T      : constant Table :=
        Read ("tests/fixtures/reduce" & Suffix & ".tsv");
      Errors : Natural := 0;
      function F (Row : String_Vectors.Vector; N : String) return String
      is (Row (Column (T, N)));
   begin
      Assert (Natural (T.Rows.Length) = 44, "reduce rows");
      for Row of T.Rows loop
         declare
            Tau : constant G.Complex :=
              (Real (Num (F (Row, "tau"))), Real (Num (F (Row, "tau_im"))));
            R   : constant G.Reduce_Result := G.Reduce_Tau (Tau);
            Err : constant String := F (Row, "error");
         begin
            if Err /= "-" then
               Errors := Errors + 1;
               Assert (not R.Success, "expected error " & Err);
               Assert
                 ((Err = "InvalidInput:tau"
                   and then R.Err.Kind = Invalid_Input
                   and then Texts.To_String (R.Err.Name) = "tau"),
                  "error kind " & Err);
            else
               Assert (R.Success, "reduce failed");
               declare
                  Unit : constant Long_Float :=
                    Eps * Num (F (Row, "scale")) * Num (F (Row, "k"));
                  Diff : constant Long_Float :=
                    Ada.Numerics.Long_Elementary_Functions.Sqrt
                      ((Long_Float (R.Value.Tau.Re) - Num (F (Row, "t")))
                       **2
                       + (Long_Float (R.Value.Tau.Im) - Num (F (Row, "t_im")))
                         **2);
                  Det  : constant Long_Long_Integer :=
                    R.Value.A * R.Value.D - R.Value.B * R.Value.C;
               begin
                  Assert (Det = 1, "determinant");
                  if F (Row, "exact") = "1" then
                     Assert (Diff <= Unit, "reduced point");
                     Assert
                       (Long_Float (R.Value.A) = Num (F (Row, "a"))
                        and then Long_Float (R.Value.B) = Num (F (Row, "b"))
                        and then Long_Float (R.Value.C) = Num (F (Row, "c"))
                        and then Long_Float (R.Value.D) = Num (F (Row, "d"))
                        and then Long_Float (R.Value.Eta_Root)
                                 = Num (F (Row, "r")),
                        "matrix and root");
                  end if;
               end;
            end if;
         end;
      end loop;
      Assert (Errors = 5, "reduce error rows");
   end Reduce_Replay;

   --  Given signed matrix entries, conversion keeps exact values.
   procedure Matrix_Conversion is
      Bound   : constant Long_Float := 2.0**63;
      Entries : constant array (1 .. 5) of Long_Long_Integer :=
        [0, 1, -1, 2**31 - 1, -(2**31)];
   begin
      for V of Entries loop
         Assert (G.Matrix_Integer (G.Matrix_Float (V)) = V, "round trip");
      end loop;
      Assert (G.Matrix_Float (Long_Long_Integer'Last) = Bound, "max");
      Assert (G.Matrix_Float (Long_Long_Integer'First) = -Bound, "min");
      Assert (G.Matrix_Integer (Bound) = Long_Long_Integer'Last, "sat max");
      Assert (G.Matrix_Integer (-Bound) = Long_Long_Integer'First, "sat min");
      Assert
        (G.Matrix_Integer (0.9) = 0 and G.Matrix_Integer (-0.0) = 0,
         "below one");
      Assert
        (G.Matrix_Integer (1.9) = 1 and G.Matrix_Integer (-1.9) = -1,
         "truncation");
      Assert (G.Matrix_Integer (2.0**53 + 2.0) = 2**53 + 2, "shift 1");
      Assert (G.Matrix_Integer (-(2.0**55)) = -(2**55), "shift 2");
      Assert (G.Matrix_Integer (2.0**62 + 2.0**61) = 3 * 2**61, "shift 3");
      Assert (G.Matrix_Float (2**53 + 1) = 2.0**53, "ties to even");
   end Matrix_Conversion;

   --  Given points of the domain and tau+1, the Rust known values hold.
   procedure Known_Points is
      R : G.Reduce_Result := G.Reduce_Tau (G.Complex'(0.0, 1.0));
   begin
      Assert
        (R.Success
         and then R.Value.Tau = (0.0, 1.0)
         and then R.Value.A = 1
         and then R.Value.B = 0
         and then R.Value.C = 0
         and then R.Value.D = 1
         and then R.Value.Eta_Root = 0,
         "tau = i");
      R := G.Reduce_Tau (G.Complex'(1.0, 1.0));
      Assert
        (R.Success
         and then R.Value.A = 1
         and then R.Value.B = -1
         and then R.Value.C = 0
         and then R.Value.D = 1
         and then R.Value.Eta_Root = 23,
         "tau = 1 + i");
      R := G.Reduce_Tau (G.Complex'(7.25, 0.5));
      Assert
        (R.Success and then R.Value.A * R.Value.D - R.Value.B * R.Value.C = 1,
         "determinant");
   end Known_Points;

   --  Given bad tau, when reduced, then Invalid_Input or Unsupported.
   procedure Input_Rules is
      Inf : constant Real := Real (Num ("inf"));
      Nan : constant Real := Real (Num ("nan"));
      Bad : constant array (1 .. 4) of G.Complex :=
        [(0.3, 0.0), (0.3, -1.0), (Nan, 1.0), (0.1, Inf)];
      R   : G.Reduce_Result;
   begin
      for Z of Bad loop
         R := G.Reduce_Tau (Z);
         Assert
           (not R.Success
            and then R.Err.Kind = Invalid_Input
            and then Texts.To_String (R.Err.Name) = "tau",
            "tau");
      end loop;
      R := G.Reduce_Tau (G.Complex'(1.0E20, 1.0));
      Assert (not R.Success and then R.Err.Kind = Unsupported, "not exact");
   end Input_Rules;

   --  Given bad m and z, m is checked first; a real axis point has a zero
   --  imaginary part for sn at z = 0.
   procedure Order_And_Zero is
      Inf : constant Real := Real (Num ("inf"));
      R   : JC.Result := JC.Jacobi_Sn_Complex ((Inf, 0.0), 1.5);
      V   : JC.Triple_Result;
   begin
      Assert
        (not R.Success and then Texts.To_String (R.Err.Name) = "m", "m first");
      R := JC.Jacobi_Sn_Complex ((Inf, 0.0), 0.5);
      Assert (not R.Success and then Texts.To_String (R.Err.Name) = "z", "z");
      V := JC.Jacobi_Sn_Cn_Dn_Complex ((0.0, 0.0), 0.3);
      Assert
        (V.Success
         and then V.Sn = (0.0, 0.0)
         and then V.Cn = (1.0, 0.0)
         and then V.Dn = (1.0, 0.0),
         "zero argument");
   end Order_And_Zero;

   --  Given eta, then eta(tau + 1) = exp(i pi / 12) eta(tau).
   procedure Translation is
      A      : constant E.Result := E.Dedekind_Eta ((0.1, 1.2));
      B      : constant E.Result := E.Dedekind_Eta ((1.1, 1.2));
      W      : constant Long_Float := Ada.Numerics.Pi / 12.0;
      Re, Im : Long_Float;
   begin
      Assert (A.Success and then B.Success, "values");
      Re :=
        Ada.Numerics.Long_Elementary_Functions.Cos (W)
        * Long_Float (A.Value.Re)
        - Ada.Numerics.Long_Elementary_Functions.Sin (W)
          * Long_Float (A.Value.Im);
      Im :=
        Ada.Numerics.Long_Elementary_Functions.Sin (W)
        * Long_Float (A.Value.Re)
        + Ada.Numerics.Long_Elementary_Functions.Cos (W)
          * Long_Float (A.Value.Im);
      Assert
        (abs (Long_Float (B.Value.Re) - Re) <= 64.0 * Eps
         and then abs (Long_Float (B.Value.Im) - Im) <= 64.0 * Eps,
         "translation");
   end Translation;

   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      V : constant Table := Read ("tests/fixtures/values" & Suffix & ".tsv");
      R : Replay.Report;
   begin
      R := Replay_Rows (V, Sn, "jacobi_sn_complex");
      Assert (R.Rows = 131 and R.Error_Rows = 4, "sn rows");
      R := Replay_Rows (V, Cn, "jacobi_cn_complex");
      Assert (R.Rows = 131 and R.Error_Rows = 4, "cn rows");
      R := Replay_Rows (V, Dn, "jacobi_dn_complex");
      Assert (R.Rows = 131 and R.Error_Rows = 4, "dn rows");
      R := Replay_Rows (V, Eta, "dedekind_eta");
      Assert (R.Rows = 23, "eta rows");
      Reduce_Replay;
      Matrix_Conversion;
      Known_Points;
      Input_Rules;
      Order_And_Zero;
      Translation;
      Forms.Run;
   end Run_Test;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Modular group, eta, complex Jacobi " & Label);
   end Name;
end Modular_Tests;
