with Ada.Containers;
with Ada.Directories;
with Ada.Exceptions;
with Ada.Numerics;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Replay;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Float_Ops;

package body Extra_Tests is

   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   use type String_Vectors.Vector;

   Files : constant array (1 .. 4) of access constant String :=
     [new String'("values.tsv"),
      new String'("values_f32.tsv"),
      new String'("reduce.tsv"),
      new String'("reduce_f32.tsv")];

   --  The test that fails first: both readers see the same rows. The Go
   --  fixtures are in go/testdata/fixtures; the same files are in tests/fixtures.
   procedure Test_Row_Counts is
   begin
      for F of Files loop
         declare
            Rust : constant Table := Read ("tests/fixtures/" & F.all);
            Go   : constant Table := Read ("go/testdata/fixtures/" & F.all);
         begin
            Assert (Natural (Rust.Rows.Length) > 0, F.all & ": no rows");
            Assert (Rust.Rows.Length = Go.Rows.Length, F.all & ": row counts");
            Assert (Rust.Columns = Go.Columns, F.all & ": columns");
         end;
      end loop;
   end Test_Row_Counts;

   procedure Test_Bad_Row is
      Path : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
   begin
      Ada.Directories.Create_Path ("target/ada");
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "1");
      Ada.Text_IO.Close (File);
      begin
         declare
            T : constant Table := Read (Path);
         begin
            Assert (Natural (T.Rows.Length) = 0, "bad row was read");
         end;
      exception
         when E : Bad_Fixture =>
            Seen := True;
            Assert
              (Ada.Strings.Fixed.Index
                 (Ada.Exceptions.Exception_Message (E), ":4: bad row")
               > 0,
               "the error names line 4");
      end;
      Assert (Seen, "no error for a bad row");
   end Test_Bad_Row;

   procedure Test_Numbers is
      Inf : constant Long_Float := Num ("inf");
      NaN : constant Long_Float := Num ("nan");
   begin
      Assert (Inf > Long_Float'Last, "inf");
      Assert (Num ("-inf") < -Long_Float'Last, "-inf");
      Assert (not (NaN >= 0.0 or else NaN <= 0.0), "nan");
      Assert (Num ("1e-05") = 1.0E-5, "exponent without a point");
      Assert (Num ("0.5") = 0.5, "plain decimal");
      Assert (Is_None ("-"), "dash is no value");
   end Test_Numbers;

   --  A synthetic row: o = 1, scale = 1, k = 4, x = '-'.
   procedure Test_Replay_Rules is
      T             : Table;
      Row, Failures : String_Vectors.Vector;
      Rep           : Replay.Report;
      None          : Ricemath_Elliptic_Modular.Error;
      Eps           : constant Long_Float := 2.0**(-52);
      Zero          : constant Long_Float := 0.0;
   begin
      for C of
        String_Vectors.Vector'
          ["function",
           "a",
           "a_im",
           "b",
           "b_im",
           "o",
           "o_im",
           "scale",
           "k",
           "x",
           "error"]
      loop
         T.Columns.Append (C);
      end loop;
      for V of
        String_Vectors.Vector'
          ["f", "1", "-", "-", "-", "1.0", "-", "1.0", "4", "-", "-"]
      loop
         Row.Append (V);
      end loop;
      Replay.Check_Row
        ("in", T, Row, Eps, False, None, 1.0 + 2.0 * Eps, Zero, Rep, Failures);
      Assert (Failures.Is_Empty, "inside the bound");
      Replay.Check_Row
        ("out",
         T,
         Row,
         Eps,
         False,
         None,
         1.0 + 8.0 * Eps,
         Zero,
         Rep,
         Failures);
      Assert (Natural (Failures.Length) = 1, "outside the bound");
      Replay.Check_Row
        ("nan", T, Row, Eps, False, None, Num ("nan"), Zero, Rep, Failures);
      Assert (Natural (Failures.Length) = 2, "NaN fails");
      Assert (Rep.Rows = 3, "row count");
   end Test_Replay_Rules;

   overriding
   procedure Run_Test (T : in out Fixture_Case) is
      pragma Unreferenced (T);
   begin
      Test_Row_Counts;
      Test_Bad_Row;
      Test_Numbers;
      Test_Replay_Rules;
   end Run_Test;

   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader and replay");
   end Name;

   package body Ops_Tests is

      package Ops is new Ricemath_Elliptic_Modular.Float_Ops (Real);

      procedure Near (Actual, Expected : Real; Text : String) is
         Tolerance : constant Real :=
           8.0 * Ops.Epsilon * Real'Max (1.0, abs Expected);
      begin
         Assert (abs (Actual - Expected) <= Tolerance, Text);
      end Near;

      overriding
      procedure Run_Test (T : in out Ops_Case) is
         pragma Unreferenced (T);
         One  : constant Real := 1.0;
         Half : constant Real := 0.5;
         Pi   : constant Real := Real (Ada.Numerics.Pi);
      begin
         Near (Ops.Sin (Pi / 6.0), Half, "sin");
         Near (Ops.Cos (Pi / 3.0), Half, "cos");
         Near (Ops.Exp (Ops.Ln (3.0)), 3.0, "exp ln");
         Near (Ops.Sqrt (2.0) * Ops.Sqrt (2.0), 2.0, "sqrt");
         Near (Ops.Atan (One), Pi / 4.0, "atan");
         Near (Ops.Asin (One), Pi / 2.0, "asin");
         Near (Ops.Atan2 (One, -One), 3.0 * Pi / 4.0, "atan2");
         Near (Ops.Hypot (3.0, -4.0), 5.0, "hypot");
         Near (Ops.Cosh (0.7)**2 - Ops.Sinh (0.7)**2, One, "cosh sinh");
         Near (Ops.Tanh (0.7), Ops.Sinh (0.7) / Ops.Cosh (0.7), "tanh");
         Assert (Ops.Floor (-1.5) = -2.0, "floor");
         Assert (Ops.Round (2.5) = 3.0, "round half up");
         Assert (Ops.Round (-2.5) = -3.0, "round half away");
         Assert (Ops.Mul_Add (2.0, 3.0, 1.0) = 7.0, "mul_add");
         Assert (Ops.Scalbn (3.0, 4) = 48.0, "scalbn");
         Assert
           (Ops.Min (1.0, 2.0) = 1.0 and Ops.Max (1.0, 2.0) = 2.0, "min max");
         Assert (Ops.Is_Finite (One), "finite");
         Assert (not Ops.Is_NaN (One), "not nan");
         Assert (Ops.From_F64 (0.6) = Real (Long_Float'(0.6)), "from_f64");
      end Run_Test;

      overriding
      function Name (T : Ops_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Float_Ops " & Label);
      end Name;

   end Ops_Tests;

end Extra_Tests;
