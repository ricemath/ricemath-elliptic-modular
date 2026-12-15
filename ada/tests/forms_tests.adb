with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with AUnit.Assertions;          use AUnit.Assertions;
with Fixture_Reader;            use Fixture_Reader;
with Replay;
with Ricemath_Elliptic_Modular; use Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Modular;

procedure Forms_Tests is
   package M is new Ricemath_Elliptic_Modular.Modular (Real);
   use M.Cx;
   Eps    : constant Long_Float := Long_Float (Real'Epsilon);
   Suffix : constant String := (if Real'Size = 32 then "_f32" else "");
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
   --  Given all fixture rows, when evaluated, then values and named errors match.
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
                     Z   : constant M.Complex :=
                       (Real (N (Row (Column (T, "a")))),
                        Real (N (Row (Column (T, "a_im")))));
                     R   : constant M.Result := Eval (F, Z);
                     V   : M.Complex := (0.0, 0.0);
                     Err : Error := No_Value_Error ("");
                  begin
                     if R.Success then
                        V := R.Value;
                     else
                        Err := R.Err;
                     end if;
                     if R.Success and then F = J then
                        declare
                           Dx : constant Long_Float :=
                             Long_Float (V.Re) - N (Row (Column (T, "o")));
                           Dy : constant Long_Float :=
                             Long_Float (V.Im) - N (Row (Column (T, "o_im")));
                           B  : constant Long_Float :=
                             Eps
                             * N (Row (Column (T, "scale")))
                             * N (Row (Column (T, "k")));
                        begin
                           if Ada.Numerics.Long_Elementary_Functions.Sqrt
                                (Dx * Dx + Dy * Dy)
                             > B
                           then
                              Ada.Text_IO.Put_Line
                                ("j input "
                                 & Row (Column (T, "a"))
                                 & ","
                                 & Row (Column (T, "a_im"))
                                 & " bound "
                                 & B'Image
                                 & " diff "
                                 & Dx'Image
                                 & ","
                                 & Dy'Image);
                           end if;
                        end;
                     end if;
                     Replay.Check_Row
                       (Key (F)
                        & Row (Column (T, "a"))
                        & ","
                        & Row (Column (T, "a_im")),
                        T,
                        Row,
                        Eps,
                        not R.Success,
                        Err,
                        Long_Float (V.Re),
                        Long_Float (V.Im),
                        Rep,
                        Failures);
                  end;
               end if;
            end loop;
            Assert
              (Rep.Rows = Counts (F) and Rep.Error_Rows = Errors (F), Key (F));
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
   --  Given generated invariant pairs, when replayed, then both row bounds hold.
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
                        Dy := Long_Float (R.Value.Im) - N (Row (Offset + 1));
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
   function Value (F : Which; Z : M.Complex) return M.Complex is
      R : constant M.Result := Eval (F, Z);
   begin
      Assert (R.Success, "property value");
      return R.Value;
   end Value;
   procedure Close (A, B : M.Complex; K : Real := 256.0) is
   begin
      Assert
        (Abs_C (A - B) <= K * Real'Epsilon * (1.0 + Abs_C (B)), "identity");
   end Close;
   --  Given special points and transformed tau, when evaluated, then Rust identities hold.
   procedure Properties is
      Points          : constant array (1 .. 3) of M.Complex :=
        [(0.1, 0.8), (0.3, 0.2), (-0.4, 1.7)];
      Rho             : constant M.Complex :=
        (-0.5, Real (Ada.Numerics.Long_Elementary_Functions.Sqrt (3.0) / 2.0));
      Identity_Points : constant array (1 .. 2) of M.Complex :=
        [(0.1, 0.8), (0.0, 2.0)];
      A, B, D, Z2     : M.Complex;
   begin
      Close (Value (J, (0.0, 1.0)), (1728.0, 0.0), 64.0);
      Close (Value (J, Rho), (0.0, 0.0));
      Close (Value (E4, Rho), (0.0, 0.0), 64.0);
      Close (Value (E6, (0.0, 1.0)), (0.0, 0.0), 64.0);
      Close (Value (G2, Rho), (0.0, 0.0), 512.0);
      Close (Value (G3, (0.0, 1.0)), (0.0, 0.0), 512.0);
      for Z of Points loop
         A := Value (E4, Z);
         B := Value (J, Z);
         Z2 := Z * Z;
         Close (Value (E4, Z + M.Complex'(1.0, 0.0)), A, 64.0);
         Close (Value (J, Z + M.Complex'(1.0, 0.0)), B);
         Close (Value (E4, M.Complex'(-1.0, 0.0) / Z), Z2 * Z2 * A);
         Close (Value (J, M.Complex'(-1.0, 0.0) / Z), B);
      end loop;
      for Z of Identity_Points loop
         A := Value (E4, Z);
         B := Value (E6, Z);
         D := Value (Disc, Z);
         Assert
           (Abs_C (Scale (D, 1728.0) - (A * A * A - B * B))
            <= Real'Max (1.0E-12, 64.0 * Real'Epsilon)
               * (Abs_C (A)**3 + Abs_C (B)**2),
            "discriminant identity");
      end loop;
   end Properties;
begin
   Values;
   Invariants;
   Properties;
end Forms_Tests;
