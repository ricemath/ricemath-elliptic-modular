--  Test code: replay of weierstrass_zeta rows (tests/data) and one invalid
--  input for Zeta, Sigma and P_Prime.

with Ada.Text_IO;
with AUnit.Assertions; use AUnit.Assertions;
with Fixture_Reader;   use Fixture_Reader;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Weierstrass;

package body Weierstrass_Tests is

   package W is new Ricemath_Elliptic_Modular.Weierstrass (Real);
   use Ricemath_Elliptic_Modular;

   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Suffix : constant String := (if Real'Size = 32 then "_f32" else "");
      File   : Ada.Text_IO.File_Type;
      Count  : Natural := 0;
      Eps    : constant Long_Float := Long_Float (Real'Model_Epsilon);
   begin
      Ada.Text_IO.Open
        (File,
         Ada.Text_IO.In_File,
         "tests/data/weierstrass_zeta" & Suffix & ".tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  Row : constant String_Vectors.Vector := Split (Line);
                  function F (I : Natural) return Long_Float
                  is (Num (Row (I)));
               begin
                  if Row (5) = "ok" then
                     Count := Count + 1;
                     declare
                        R       : constant W.Result :=
                          W.Zeta
                            ((Real (F (1)), Real (F (2))),
                             (Real (F (3)), Real (F (4))));
                        Bound   : constant Long_Float := F (9) * Eps * F (8);
                        --  As tests/weierstrass_zeta.rs: each reference
                        --  value is rounded to Real, then the difference
                        --  is taken in Real, for columns 6 and 10.
                        Ref_Re1 : constant Real := Real (F (6));
                        Ref_Im1 : constant Real := Real (F (7));
                        Ref_Re2 : constant Real := Real (F (10));
                        Ref_Im2 : constant Real := Real (F (11));
                     begin
                        Assert
                          (R.Success,
                           "zeta value "
                           & (if R.Success
                              then ""
                              else Ricemath_Elliptic_Modular.Message (R.Err)));
                        Assert
                          (abs Long_Float (R.Value.Re - Ref_Re1) <= Bound,
                           "zeta bound re "
                           & Line
                           & " got "
                           & Real'Image (R.Value.Re)
                           & " ref "
                           & Real'Image (Ref_Re1));
                        Assert
                          (abs Long_Float (R.Value.Im - Ref_Im1) <= Bound,
                           "zeta bound im");
                        Assert
                          (abs Long_Float (R.Value.Re - Ref_Re2) <= Bound,
                           "zeta bound re, column 10");
                        Assert
                          (abs Long_Float (R.Value.Im - Ref_Im2) <= Bound,
                           "zeta bound im, column 10");
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Count >= 20, "zeta rows");

      --  One invalid input: tau with a zero imaginary part.
      declare
         Z_Bad : constant W.Result := W.Zeta ((0.5, 0.0), (0.0, 0.0));
         S_Bad : constant W.Result := W.Sigma ((0.5, 0.0), (0.0, 0.0));
         P_Bad : constant W.Result := W.P_Prime ((0.5, 0.0), (0.0, 0.0));
      begin
         Assert
           (not Z_Bad.Success and then Z_Bad.Err.Kind = Invalid_Input,
            "zeta invalid tau");
         Assert
           (not S_Bad.Success and then S_Bad.Err.Kind = Invalid_Input,
            "sigma invalid tau");
         Assert
           (not P_Bad.Success and then P_Bad.Err.Kind = Invalid_Input,
            "p_prime invalid tau");
      end;
   end Run_Test;

   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Weierstrass zeta replay " & Label);
   end Name;

end Weierstrass_Tests;
