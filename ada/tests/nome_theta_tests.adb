with AUnit.Assertions;          use AUnit.Assertions;
with Fixture_Reader;            use Fixture_Reader;
with Replay;
with Ricemath_Elliptic_Modular; use Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Nome;
with Ricemath_Elliptic_Modular.Theta;

package body Nome_Theta_Tests is
   package N is new Ricemath_Elliptic_Modular.Nome (Real);
   package Th is new Ricemath_Elliptic_Modular.Theta (Real);
   Eps    : constant Long_Float := Long_Float (Real'Epsilon);
   Suffix : constant String := (if Real'Size = 32 then "_f32" else "");

   type Which is (T1, T2, T3, T4);

   --  Given the fixture rows of a theta function, when each row is
   --  evaluated, then route O holds, and error rows match kind and name.
   function Replay_Theta
     (T : Table; Fn : Which; Name : String) return Replay.Report
   is
      Rep      : Replay.Report;
      Failures : String_Vectors.Vector;
      C_Fn     : constant Natural := Column (T, "function");
   begin
      for I in T.Rows.First_Index .. T.Rows.Last_Index loop
         declare
            Row    : constant String_Vectors.Vector := T.Rows (I);
            Z, Q   : Th.Complex;
            Failed : Boolean;
            Err    : Error := No_Value_Error ("");
            V      : Th.Complex := (0.0, 0.0);
         begin
            if Row (C_Fn) = Name then
               Z :=
                 (Real (Num (Row (Column (T, "a")))),
                  Real (Num (Row (Column (T, "a_im")))));
               Q :=
                 (Real (Num (Row (Column (T, "b")))),
                  Real (Num (Row (Column (T, "b_im")))));
               declare
                  R : constant Th.Result :=
                    (case Fn is
                       when T1     => Th.Theta1 (Z, Q),
                       when T2     => Th.Theta2 (Z, Q),
                       when T3     => Th.Theta3 (Z, Q),
                       when others => Th.Theta4 (Z, Q));
               begin
                  Failed := not R.Success;
                  if Failed then
                     Err := R.Err;
                  else
                     V := R.Value;
                  end if;
               end;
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
   end Replay_Theta;

   --  Adapter of the scalar nome functions for the replay helper.
   procedure Adapt_Nome
     (A, B   : Real;
      Value  : out Real;
      Failed : out Boolean;
      Err    : out Error)
   is
      pragma Unreferenced (B);
      R : constant N.Result := N.Nome (A);
   begin
      Failed := not R.Success;
      Value := (if R.Success then R.Value else 0.0);
      Err := (if Failed then R.Err else No_Value_Error (""));
   end Adapt_Nome;

   procedure Adapt_Parameter
     (A, B   : Real;
      Value  : out Real;
      Failed : out Boolean;
      Err    : out Error)
   is
      pragma Unreferenced (B);
      R : constant N.Result := N.Parameter_From_Nome (A);
   begin
      Failed := not R.Success;
      Value := (if R.Success then R.Value else 0.0);
      Err := (if Failed then R.Err else No_Value_Error (""));
   end Adapt_Parameter;

   function Run_Nome is new Replay.Replay_Real (Real, Adapt_Nome);
   function Run_Param is new Replay.Replay_Real (Real, Adapt_Parameter);

   --  Given m in (0,1), then nome and parameter_from_nome invert each other
   --  and the endpoints and input rules of the Rust tests hold.
   procedure Port_Nome_Tests is
      Ms : constant array (1 .. 4) of Real := [0.05, 0.3, 0.5, 0.7];
      Q  : N.Result;
      M  : N.Result;
   begin
      for X of Ms loop
         Q := N.Nome (X);
         M := N.Parameter_From_Nome (Q.Value);
         Assert (Q.Success and then M.Success, "pair");
         Assert (abs (M.Value - X) <= 64.0 * Real'Epsilon * X, "round trip");
      end loop;
      Assert (N.Nome (0.0).Value = 0.0 and N.Nome (1.0).Value = 1.0, "ends");
      Assert (N.Parameter_From_Nome (0.0).Value = 0.0, "q = 0");
      Assert (N.Parameter_From_Nome (0.95).Value = 1.0, "q >= 0.9");
      Q := N.Nome (1.5);
      Assert
        (not Q.Success
         and then Q.Err.Kind = Invalid_Input
         and then Texts.To_String (Q.Err.Name) = "m",
         "m range");
      Q := N.Parameter_From_Nome (-0.1);
      Assert
        (not Q.Success
         and then Q.Err.Kind = Invalid_Input
         and then Texts.To_String (Q.Err.Name) = "q",
         "q range");
   end Port_Nome_Tests;

   --  Given the theta functions, then the order of the checks, the zero
   --  nome and the identity theta3(0,q) = 1 + 2 q at small q hold.
   procedure Port_Theta_Tests is
      Zero : constant Th.Complex := (0.0, 0.0);
      R    : Th.Result;
   begin
      R := Th.Theta3 (Zero, (0.0, 0.0));
      Assert (R.Success and then R.Value.Re = 1.0, "q = 0");
      R := Th.Theta1 (Zero, (0.0, 0.0));
      Assert (R.Success and then R.Value.Re = 0.0, "theta1 q = 0");
      R := Th.Theta3 ((1.0E30, 0.0), (1.0, 0.0));
      Assert
        (not R.Success
         and then Texts.To_String (R.Err.Name) = "q"
         and then R.Err.Kind = Invalid_Input,
         "q before z");
      R := Th.Theta3 (Zero, (0.7, 0.0));
      Assert (not R.Success and then R.Err.Kind = Unsupported, "q too big");
      R := Th.Theta3 (Zero, (0.001, 0.0));
      Assert
        (R.Success and then abs (R.Value.Re - 1.002) <= 1.0E-5,
         "small nome");
   end Port_Theta_Tests;

   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      V : constant Table := Read ("tests/fixtures/values" & Suffix & ".tsv");
      R : Replay.Report;
   begin
      R := Run_Nome (V, "nome", Eps);
      Assert
        (R.Rows = (if Real'Size = 32 then 17 else 22) and R.Error_Rows = 4,
         "nome rows");
      R := Run_Param (V, "parameter_from_nome", Eps);
      Assert
        (R.Rows = (if Real'Size = 32 then 22 else 23) and R.Error_Rows = 3,
         "parameter rows");
      R := Replay_Theta (V, T1, "theta1");
      Assert (R.Rows = 119 and R.Error_Rows > 0, "theta1 rows");
      R := Replay_Theta (V, T2, "theta2");
      Assert (R.Rows = 119 and R.Error_Rows > 0, "theta2 rows");
      R := Replay_Theta (V, T3, "theta3");
      Assert (R.Rows = 119 and R.Error_Rows > 0, "theta3 rows");
      R := Replay_Theta (V, T4, "theta4");
      Assert (R.Rows = 119 and R.Error_Rows > 0, "theta4 rows");
      Port_Nome_Tests;
      Port_Theta_Tests;
   end Run_Test;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Nome and theta " & Label);
   end Name;
end Nome_Theta_Tests;
