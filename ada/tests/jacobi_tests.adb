with Ada.Numerics;
with Ada.Characters.Handling;
with Ada.Text_IO;
with AUnit.Assertions;          use AUnit.Assertions;
with Fixture_Reader;            use Fixture_Reader;
with Replay;
with Ricemath_Elliptic_Modular; use Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Jacobi;
with Ricemath_Elliptic_Modular.Complete;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Jacobi_Tests is
   package J is new Ricemath_Elliptic_Modular.Jacobi (Real);
   use type J.Triple_Result;
   package C is new Ricemath_Elliptic_Modular.Complete (Real);
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   Eps    : constant Real := Ops.Epsilon;
   Pi     : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
   Suffix : constant String := (if Real'Size = 32 then "_f32" else "");
   type Grid is array (Positive range <>) of Real;
   type Key is
     (Jacobi_Sn,
      Jacobi_Cn,
      Jacobi_Dn,
      Jacobi_Am,
      Jacobi_Arcsn,
      Jacobi_Arccn,
      Jacobi_Arcdn,
      Jacobi_Epsilon,
      Jacobi_Zeta);
   function Call (K : Key; A, B : Real) return J.Result
   is (case K is
         when Jacobi_Sn      => J.Jacobi_Sn (A, B),
         when Jacobi_Cn      => J.Jacobi_Cn (A, B),
         when Jacobi_Dn      => J.Jacobi_Dn (A, B),
         when Jacobi_Am      => J.Jacobi_Am (A, B),
         when Jacobi_Arcsn   => J.Jacobi_Arcsn (A, B),
         when Jacobi_Arccn   => J.Jacobi_Arccn (A, B),
         when Jacobi_Arcdn   => J.Jacobi_Arcdn (A, B),
         when Jacobi_Epsilon => J.Jacobi_Epsilon (A, B),
         when Jacobi_Zeta    => J.Jacobi_Zeta (A, B));
   procedure Close (A, B : Real; Factor : Real := 256.0) is
   begin
      Assert (abs (A - B) <= Factor * Eps * (1.0 + abs B), "identity");
   end Close;
   procedure Error_Is (R : J.Result; Want : String) is
   begin
      Assert (not R.Success, "expected " & Want);
      if Want = "NoValue" then
         Assert (R.Err.Kind = No_Value, "error kind");
      else
         Assert (R.Err.Kind = Invalid_Input, "error kind");
         Assert (Texts.To_String (R.Err.Name) = Want, "error name");
      end if;
   end Error_Is;
   procedure Fixture_Replay is
      T        : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      Selected : Key := Jacobi_Sn;
      Triple   : Boolean := False;
      procedure Adapt
        (A, B : Real; Value : out Real; Failed : out Boolean; Err : out Error)
      is
         R : J.Result := Call (Selected, A, B);
         V : J.Triple_Result;
      begin
         if Triple then
            V := J.Jacobi_Sn_Cn_Dn (A, B);
            R :=
              (if not V.Success
               then (False, V.Err)
               else
                 (True,
                  (case Selected is
                     when Jacobi_Sn => V.Sn,
                     when Jacobi_Cn => V.Cn,
                     when others    => V.Dn)));
         end if;
         Failed := not R.Success;
         Value := (if R.Success then R.Value else 0.0);
         Err := (if Failed then R.Err else No_Value_Error (""));
      end Adapt;
      function Run is new Replay.Replay_Real (Real, Adapt);
      R        : Replay.Report;
      Expected : Natural;
   begin
      --  Given all O/X rows, when scalars and triple run, then bounds hold.
      for K in Jacobi_Sn .. Jacobi_Am loop
         Selected := K;
         Expected := (if Real'Size = 32 then 113 else 128);
         if K = Jacobi_Sn or K = Jacobi_Am then
            Expected := Expected + (if Real'Size = 32 then 2 else 1);
         end if;
         Triple := False;
         R :=
           Run
             (T,
              Ada.Characters.Handling.To_Lower (Key'Image (K)),
              Long_Float (Eps));
         Assert (R.Rows = Expected and R.Error_Rows = 5, "fixture counts");
         if K /= Jacobi_Am then
            Triple := True;
            R :=
              Run
                (T,
                 Ada.Characters.Handling.To_Lower (Key'Image (K)),
                 Long_Float (Eps));
            Assert (R.Rows = Expected and R.Error_Rows = 5, "triple counts");
         end if;
      end loop;
   end Fixture_Replay;
   function Fields (Line : String) return String_Vectors.Vector is
      F     : String_Vectors.Vector;
      Start : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            F.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      F.Append (Line (Start .. Line'Last));
      return F;
   end Fields;
   procedure Data_Row (Line : String; Any_M : Boolean) is
      F     : constant String_Vectors.Vector := Fields (Line);
      function N (I : Natural) return Long_Float
      is (Num (F (I)));
      A     : constant Real := Real (N (1));
      B     : constant Real := Real (N (2));
      R     : J.Result;
      V     : J.Triple_Result;
      Parts : Grid (1 .. 3);
      Want  : constant String := F (Natural (F.Last_Index));
   begin
      if Any_M then
         V := J.Jacobi_Sn_Cn_Dn_Any_M (A, B);
         for I in 1 .. 3 loop
            R :=
              (case I is
                 when 1      => J.Jacobi_Sn_Any_M (A, B),
                 when 2      => J.Jacobi_Cn_Any_M (A, B),
                 when others => J.Jacobi_Dn_Any_M (A, B));
            if F (12) /= "-" then
               Error_Is (R, Want (Want'First + 13 .. Want'Last));
               Assert
                 (not V.Success
                  and then V.Err.Kind = R.Err.Kind
                  and then Texts.To_String (V.Err.Name)
                           = Texts.To_String (R.Err.Name),
                  "triple error");
            else
               Parts := [V.Sn, V.Cn, V.Dn];
               Assert (R.Value = Parts (I), "any m parts");
               Assert
                 (abs (Long_Float (R.Value) - N (3 * I))
                  <= N (3 * I + 2) * Long_Float (Eps) * N (3 * I + 1),
                  Line);
            end if;
         end loop;
      else
         R := Call (Key'Value (F (0)), A, B);
         if F (3) /= "ok" then
            Error_Is (R, F (3));
         else
            Assert
              (abs (Long_Float (R.Value) - N (4))
               <= N (6) * Long_Float (Eps) * N (5),
               Line);
            Assert
              (Real'Size /= 64
               or else not Ops.Is_Finite (Real (N (7)))
               or else abs (Long_Float (R.Value) - N (7)) <= 1.0E-9 * N (5),
               "route X: " & Line);
         end if;
      end if;
   end Data_Row;
   procedure Data_Replay (Base : String; Any_M : Boolean) is
      File  : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/" & Base & Suffix & ".tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length >= 7 and then Line (1 .. 7) = "jacobi_" then
               Data_Row (Line, Any_M);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count = (if Any_M then 28 else 70), "data counts");
   end Data_Replay;
   procedure Real_Properties is
      V               : J.Triple_Result;
      S, Cn, D, Am, K : Real;
   begin
      for U of Grid'[0.3, 2.0, 7.5, -4.0] loop
         for M of Grid'[0.0, 0.2, 0.7, 0.99, 1.0] loop
            V := J.Jacobi_Sn_Cn_Dn (U, M);
            S := J.Jacobi_Sn (U, M).Value;
            Cn := J.Jacobi_Cn (U, M).Value;
            D := J.Jacobi_Dn (U, M).Value;
            Assert (V.Sn = S and V.Cn = Cn and V.Dn = D, "triple parts");
            Assert (abs (S * S + Cn * Cn - 1.0) <= 8.0 * Eps, "sn cn");
            Assert (abs (D * D + M * S * S - 1.0) <= 8.0 * Eps, "dn sn");
            Am := J.Jacobi_Am (U, M).Value;
            Assert (J.Jacobi_Am (-U, M).Value = -Am, "odd amplitude");
            Assert (Ops.Sin (Am) = S, "sine amplitude");
         end loop;
      end loop;
      for M of Grid'[0.1, 0.5, 0.9] loop
         K := C.Ellipk (M).Value;
         Assert (abs (J.Jacobi_Sn (K, M).Value - 1.0) <= 16.0 * Eps, "sn K");
         for U of Grid'[0.3, 2.0] loop
            Assert
              (abs (J.Jacobi_Am (U + 2.0 * K, M).Value
                    - (J.Jacobi_Am (U, M).Value + Pi))
               <= 64.0 * Eps * (1.0 + abs U + K),
               "am advance");
         end loop;
      end loop;
   end Real_Properties;
   procedure Any_Properties is
      V, Neg, Base : J.Triple_Result;
      Tol          : Real;
   begin
      for M of
        Grid'[-1.0E6, -5.0, -0.5, 0.0, 1.0E-8, 0.5, 0.99, 1.0, 2.0, 10.0]
      loop
         for U of Grid'[0.0, 0.3, 2.0, 7.5, 40.0] loop
            V := J.Jacobi_Sn_Cn_Dn_Any_M (U, M);
            Neg := J.Jacobi_Sn_Cn_Dn_Any_M (-U, M);
            Assert
              (Neg.Sn = -V.Sn and Neg.Cn = V.Cn and Neg.Dn = V.Dn,
               "any parity");
            if M >= 0.0 and M <= 1.0 then
               Base := J.Jacobi_Sn_Cn_Dn (U, M);
               Assert (Base = V, "any restricted");
            end if;
            if M = -5.0 or M = -0.5 or M = 2.0 or M = 10.0 then
               Tol := 16.0 * Eps * (1.0 + abs M);
               Assert
                 (abs (V.Sn * V.Sn + V.Cn * V.Cn - 1.0) <= Tol, "any sn cn");
               Assert
                 (abs (V.Dn * V.Dn + M * V.Sn * V.Sn - 1.0) <= Tol,
                  "any dn sn");
            end if;
         end loop;
      end loop;
   end Any_Properties;
   procedure Inverse_Properties is
      K, E, X : Real;
   begin
      for M of Grid'[0.0, 0.3, 0.9] loop
         K := C.Ellipk (M).Value;
         E := C.Ellipe (M).Value;
         Close (J.Jacobi_Arcsn (1.0, M).Value, K);
         Close (J.Jacobi_Arcsn (-1.0, M).Value, -K);
         Close (J.Jacobi_Arccn (-1.0, M).Value, 2.0 * K);
         Close (J.Jacobi_Arccn (1.0, M).Value, 0.0);
         Close (J.Jacobi_Arcsn (0.0, M).Value, 0.0);
         if M > 0.0 then
            Close (J.Jacobi_Arcdn (Ops.Sqrt (1.0 - M), M).Value, K);
            Close (J.Jacobi_Arcdn (1.0, M).Value, 0.0);
            X := (1.0 + Ops.Sqrt (1.0 - M)) / 2.0;
            Close (J.Jacobi_Dn (J.Jacobi_Arcdn (X, M).Value, M).Value, X);
         end if;
         Close (J.Jacobi_Zeta (K, M).Value, 0.0);
         Close (J.Jacobi_Epsilon (K, M).Value, E);
         for U of Grid'[0.2, 1.1, 2.5, 7.0] loop
            Close
              (J.Jacobi_Epsilon (-U, M).Value, -J.Jacobi_Epsilon (U, M).Value);
            Close (J.Jacobi_Zeta (-U, M).Value, -J.Jacobi_Zeta (U, M).Value);
            Close
              (J.Jacobi_Zeta (U + 2.0 * K, M).Value,
               J.Jacobi_Zeta (U, M).Value);
         end loop;
         for X of Grid'[-0.7, 0.2, 0.9] loop
            Close (J.Jacobi_Sn (J.Jacobi_Arcsn (X, M).Value, M).Value, X);
            Close (J.Jacobi_Cn (J.Jacobi_Arccn (X, M).Value, M).Value, X);
         end loop;
      end loop;
   end Inverse_Properties;
   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Nan : constant Real := Real (Num ("nan"));
   begin
      Fixture_Replay;
      Data_Replay ("jacobi_any_m", True);
      Data_Replay ("jacobi_inverse", False);
      Real_Properties;
      Any_Properties;
      Inverse_Properties;
      Assert (J.Jacobi_Sn (Real'Last, 1.0).Value = 1.0, "hyperbolic limit");
      Assert (J.Jacobi_Cn (Real'Last, 1.0).Value = 0.0, "sech limit");
      Error_Is (J.Jacobi_Sn_Any_M (Real'Last, 4.0), "u");
      Error_Is (J.Jacobi_Sn (Nan, -1.0), "m");
      Error_Is (J.Jacobi_Sn (Nan, 0.5), "u");
      Error_Is (J.Jacobi_Arcsn (2.0, Nan), "x");
      Error_Is (J.Jacobi_Arccn (2.0, Nan), "x");
      Error_Is (J.Jacobi_Arcdn (Nan, -1.0), "x");
      Error_Is (J.Jacobi_Arcdn (2.0, -1.0), "m");
      Error_Is (J.Jacobi_Arcdn (1.0, 0.0), "m");
      Error_Is (J.Jacobi_Arcdn (0.0, 0.5), "x");
   end Run_Test;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Jacobi " & Label);
   end Name;
end Jacobi_Tests;
