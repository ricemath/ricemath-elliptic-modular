with Ada.Numerics;
with Ada.Text_IO;
with AUnit.Assertions;          use AUnit.Assertions;
with Fixture_Reader;            use Fixture_Reader;
with Replay;
with Ricemath_Elliptic_Modular; use Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Complete;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Complete_Tests is
   package C is new Ricemath_Elliptic_Modular.Complete (Real);
   package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);
   Pi  : constant Real := Real (Long_Float'(Ada.Numerics.Pi));
   Eps : constant Real := Ops.Epsilon;
   function V (R : C.Result) return Real
   is (R.Value);
   procedure Close (A, B : Real) is
   begin
      Assert (abs (A - B) <= 128.0 * Eps * (1.0 + abs B), "identity");
   end Close;
   generic
      with function Integral (M : Real) return C.Result;
   procedure Adapt
     (A, B : Real; Value : out Real; Failed : out Boolean; Err : out Error);
   procedure Adapt
     (A, B : Real; Value : out Real; Failed : out Boolean; Err : out Error)
   is
      pragma Unreferenced (B);
      R : constant C.Result := Integral (A);
   begin
      Failed := not R.Success;
      Value := (if R.Success then R.Value else 0.0);
      if Failed then
         Err := R.Err;
      end if;
   end Adapt;
   procedure K_Call is new Adapt (C.Ellipk);
   procedure E_Call is new Adapt (C.Ellipe);
   function K_Replay is new Replay.Replay_Real (Real, K_Call);
   function E_Replay is new Replay.Replay_Real (Real, E_Call);
   --  Given every generated K/E row, replay both precisions and error names.
   procedure Complete_Replay is
      Suffix : constant String := (if Real'Size = 32 then "_f32" else "");
      T      : constant Table :=
        Read ("tests/fixtures/values" & Suffix & ".tsv");
      K      : constant Replay.Report :=
        K_Replay (T, "ellipk", Long_Float (Eps));
      E      : constant Replay.Report :=
        E_Replay (T, "ellipe", Long_Float (Eps));
   begin
      Assert (K.Rows = (if Real'Size = 32 then 28 else 34), "K rows");
      Assert (E.Rows = K.Rows, "E rows");
      Assert (K.Error_Rows = 6 and E.Error_Rows = 5, "error rows");
   end Complete_Replay;
   type Function_Key is
     (Carlson_RF,
      Carlson_RD,
      Carlson_RC,
      Ellipf,
      Ellipe_Incomplete,
      Carlson_RJ,
      Carlson_RG,
      Ellippi,
      Ellippi_Incomplete);
   function Call (Key : String; A, B, D, P : Real) return C.Result
   is (case Function_Key'Value (Key) is
         when Carlson_RF         => C.Carlson_RF (A, B, D),
         when Carlson_RD         => C.Carlson_RD (A, B, D),
         when Carlson_RC         => C.Carlson_RC (A, B),
         when Ellipf             => C.Ellipf (A, B),
         when Ellipe_Incomplete  => C.Ellipe_Incomplete (A, B),
         when Carlson_RJ         => C.Carlson_RJ (A, B, D, P),
         when Carlson_RG         => C.Carlson_RG (A, B, D),
         when Ellippi            => C.Ellippi (A, B),
         when Ellippi_Incomplete => C.Ellippi_Incomplete (A, B, D));
   --  These two tables have no header and error rows have fewer columns.
   procedure Data_Row (Line : String; Third : Boolean) is
      F      : String_Vectors.Vector;
      Start  : Positive := Line'First;
      Status : constant Natural := (if Third then 5 else 4);
      function N (I : Natural) return Long_Float
      is (Num (F (I)));
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            F.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      F.Append (Line (Start .. Line'Last));
      declare
         R    : constant C.Result :=
           Call
             (F (0),
              Real (N (1)),
              Real (N (2)),
              Real (N (3)),
              (if Third then Real (N (4)) else 0.0));
         Want : constant String := F (Status);
      begin
         if Want /= "ok" then
            Assert (not R.Success, Line & ": missing error");
            if Want = "NoValue" then
               Assert (R.Err.Kind = No_Value, Line & ": kind");
            else
               Assert (R.Err.Kind = Invalid_Input, Line & ": kind");
               Assert (Texts.To_String (R.Err.Name) = Want, Line & ": name");
            end if;
         else
            declare
               Got   : constant Long_Float := Long_Float (V (R));
               Scale : constant Long_Float := N (Status + 2);
               Bound : constant Long_Float :=
                 Scale * N (Status + 3) * Long_Float (Eps);
               X     : constant Long_Float := N (Status + 4);
            begin
               Assert
                 (abs (Got - N (Status + 1)) <= Bound,
                  Line & ": route O got " & Got'Image);
               Assert
                 (Real'Size /= 64
                  or else not Ops.Is_Finite (Real (X))
                  or else abs (Got - X) <= 1.0E-9 * Scale,
                  Line & ": X");
            end;
         end if;
      end;
   end Data_Row;
   procedure Data_Replay (Base : String; Third : Boolean) is
      File   : Ada.Text_IO.File_Type;
      Suffix : constant String := (if Real'Size = 32 then "_f32" else "");
      Count  : Natural := 0;
   begin
      Ada.Text_IO.Open
        (File, Ada.Text_IO.In_File, "tests/data/" & Base & Suffix & ".tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               Data_Row (Line, Third);
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count >= 48, "all data rows");
   end Data_Replay;
   --  Given complementary parameters, the Legendre relation holds.
   procedure Complete_Properties is
      Previous_K      : Real := 0.0;
      Previous_E      : Real := Real'Last;
      M, K, E, K1, E1 : Real;
   begin
      Close (V (C.Ellipk (0.0)), Pi * 0.5);
      Close (V (C.Ellipe (0.0)), Pi * 0.5);
      for I in 1 .. 199 loop
         M := Real (I) / 200.0;
         K := V (C.Ellipk (M));
         E := V (C.Ellipe (M));
         K1 := V (C.Ellipk (1.0 - M));
         E1 := V (C.Ellipe (1.0 - M));
         Assert
           (abs (E * K1 + E1 * K - K * K1 - Pi * 0.5) <= 32.0 * Eps * K * K1,
            "Legendre relation");
      end loop;
      for I in 0 .. 105 loop
         M :=
           (if I < 100
            then -100.0 + Real (Long_Float'(1.01)) * Real (I)
            elsif I = 100
            then 0.0
            elsif I = 101
            then 0.5
            elsif I = 102
            then Real (Long_Float'(0.9))
            elsif I = 103
            then 1.0 - 1.0E-4
            elsif I = 104
            then 1.0 - 16.0 * Eps
            else 1.0 - Eps);
         K := V (C.Ellipk (M));
         E := V (C.Ellipe (M));
         Assert (K > Previous_K and E < Previous_E, "monotonic");
         if M >= 0.0 then
            Assert (E <= Pi * 0.5 + Eps and K >= Pi * 0.5 - Eps, "bounds");
         end if;
         Previous_K := K;
         Previous_E := E;
      end loop;
      Assert (C.Ellipe (1.0).Value = 1.0, "E endpoint");
      Assert (C.Ellipk (1.0).Err.Kind = No_Value, "K endpoint");
      Close (V (C.AGM (3.0, 3.0)), 3.0);
      Assert (C.AGM (1.0, 0.0).Err.Kind = No_Convergence, "AGM limit");
      Assert
        (Message (C.Ellippi_Incomplete (1.0, Real (Num ("nan")), 2.0).Err)
         = "invalid input n: outside the domain of the function",
         "n first");
      Assert
        (Message (C.Ellipf (Real (Num ("inf")), 2.0).Err)
         = "invalid input phi: must be finite",
         "phi first");
   end Complete_Properties;
   procedure Integral_Properties is
      type Grid is array (Positive range <>) of Real;
      MS   : constant Grid := [-1.0E6, -2.0, 0.0, 0.5, 0.99];
      Phis : constant Grid := [0.2, 1.2, 3.0, 20.0];
      XS   : constant Grid := [0.001, 1.0, 1.0E6];
      YS   : constant Grid := [0.01, 1.0, 100.0];
   begin
      for M of MS loop
         Close (V (C.Ellipf (Pi * 0.5, M)), V (C.Ellipk (M)));
         Close (V (C.Ellipe_Incomplete (Pi * 0.5, M)), V (C.Ellipe (M)));
         for P of Phis loop
            Close (V (C.Ellipf (-P, M)), -V (C.Ellipf (P, M)));
            Close
              (V (C.Ellipe_Incomplete (-P, M)),
               -V (C.Ellipe_Incomplete (P, M)));
         end loop;
      end loop;
      for X of XS loop
         Close (V (C.Carlson_RF (X, X, X)), 1.0 / Ops.Sqrt (X));
         Close (V (C.Carlson_RG (X, X, X)), Ops.Sqrt (X));
         for Y of YS loop
            Close (V (C.Carlson_RC (X, Y)), V (C.Carlson_RF (X, Y, Y)));
         end loop;
         for Y of Grid'[0.0, 0.1, 100.0] loop
            Close
              (V (C.Carlson_RJ (X, Y, 1.0, 1.0)),
               V (C.Carlson_RD (X, Y, 1.0)));
         end loop;
      end loop;
   end Integral_Properties;
   procedure Third_Properties is
      type Grid is array (Positive range <>) of Real;
      NS : constant Grid := [-2.0, 0.0, 0.5, 0.99];
   begin
      Assert (C.Ellippi (1.0 - Eps * 0.5, 0.0).Success, "n below one");
      Assert
        (C.Ellippi_Incomplete (1.0 - Eps * 0.5, 0.2, 0.0).Success,
         "incomplete n below one");
      for N of NS loop
         Close (V (C.Ellippi (N, 0.0)), Pi * 0.5 / Ops.Sqrt (1.0 - N));
         for M of NS loop
            Close
              (V (C.Ellippi_Incomplete (N, Pi * 0.5, M)),
               V (C.Ellippi (N, M)));
            for P of Grid'[0.0, 0.2, 1.2, 3.0, 10.0] loop
               Close
                 (V (C.Ellippi_Incomplete (0.0, P, M)), V (C.Ellipf (P, M)));
               Close
                 (V (C.Ellippi_Incomplete (N, -P, M)),
                  -V (C.Ellippi_Incomplete (N, P, M)));
            end loop;
         end loop;
      end loop;
   end Third_Properties;
   procedure Cross_Precision is
      package Wide is new Ricemath_Elliptic_Modular.Complete (Long_Float);
      type Grid is array (Positive range <>) of Real;
      MS   : constant Grid :=
        [-50.0, -1.0, 0.0, 0.3, 0.9, 0.999, 1.0 - 1.0E-6];
      K, E : Long_Float;
   begin
      for M of MS loop
         K := Wide.Ellipk (Long_Float (M)).Value;
         E := Wide.Ellipe (Long_Float (M)).Value;
         Assert
           (abs (Long_Float (V (C.Ellipk (M))) - K)
            <= 8.0 * Long_Float (Eps) * K,
            "K precision");
         Assert
           (abs (Long_Float (V (C.Ellipe (M))) - E)
            <= 64.0 * Long_Float (Eps) * E,
            "E precision");
      end loop;
   end Cross_Precision;
   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
   begin
      Complete_Replay;
      Data_Replay ("incomplete", False);
      Data_Replay ("third_kind", True);
      Complete_Properties;
      Integral_Properties;
      Third_Properties;
      Cross_Precision;
   end Run_Test;
   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Complete integrals " & Label);
   end Name;
end Complete_Tests;
