with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Curve;

package body Curve_Tests is

   use AUnit.Assertions;
   use Ricemath_Elliptic_Modular;
   use Ricemath_Elliptic_Modular.Curve;

   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Curve over prime fields");
   end Name;

   function Img (V : I128) return String is
      Text : constant String := I128'Image (V);
   begin
      return
        (if Text (Text'First) = ' '
         then Text (Text'First + 1 .. Text'Last)
         else Text);
   end Img;

   function To_U64 (Field : String) return U64
   is (U64'Value (Field));

   function To_I64 (Field : String) return I64
   is (I64'Value (Field));

   --  Calls Visit for each row whose first field is Key.
   generic
      with procedure Visit (F : Fixture_Reader.String_Vectors.Vector);
   procedure Each_Row (Key : String);

   procedure Each_Row (Key : String) is
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "tests/data/curve.tsv");
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               declare
                  F : constant Fixture_Reader.String_Vectors.Vector :=
                    Fixture_Reader.Split (Line);
               begin
                  if F.First_Element = Key then
                     Visit (F);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
   end Each_Row;

   function Count_Of (A, B : I64; P : U64) return U64 is
      C    : constant Curve_Fp_Result := New_Curve_Fp (A, B, P);
      Work : U64_Array (1 .. Point_Count_Work_Len (P)) := [others => 0];
      R    : U64_Result;
   begin
      Assert (C.Success, "curve");
      R := Point_Count (C.Value, Work);
      Assert (R.Success, "count");
      return R.Value;
   end Count_Of;

   Rows : Natural := 0;

   procedure Invariant_Row (F : Fixture_Reader.String_Vectors.Vector) is
      C : constant Curve_Result := New_Curve (To_I64 (F (1)), To_I64 (F (2)));
   begin
      Assert (C.Success, "curve");
      Assert (Img (Discriminant (C.Value)) = F (3), "discriminant " & F (3));
      declare
         J : constant Fraction_Result := J_Invariant_Fraction (C.Value);
      begin
         Assert (J.Success, "j");
         Assert
           (Img (J.Numerator) = F (4) and then Img (J.Denominator) = F (5),
            "j fraction");
      end;
   end Invariant_Row;

   procedure Count_Row (F : Fixture_Reader.String_Vectors.Vector) is
      A    : constant I64 := To_I64 (F (1));
      B    : constant I64 := To_I64 (F (2));
      P    : constant U64 := To_U64 (F (3));
      Want : constant U64 := To_U64 (F (4));
      C    : constant Curve_Fp_Result := New_Curve_Fp (A, B, P);
   begin
      Assert (C.Success, "curve");
      Rows := Rows + 1;
      if P <= 2000 then
         Assert (Point_Count_Legendre (C.Value) = Want, "legendre " & F (3));
      end if;
      if P >= 101 then
         declare
            Work : U64_Array (1 .. Point_Count_Work_Len (P)) := [others => 0];
            R    : constant U64_Result := Point_Count_BSGS (C.Value, Work);
         begin
            Assert (R.Success and then R.Value = Want, "bsgs " & F (3));
         end;
      end if;
   end Count_Row;

   procedure Trace_Row (F : Fixture_Reader.String_Vectors.Vector) is
      P : constant U64 := To_U64 (F (2));
      A : constant I64 := (if F (1) = "37a1" then -16 else -13_392);
      B : constant I64 := (if F (1) = "37a1" then 16 else -1_080_432);
      T : constant I64_Result := Frobenius_Trace (P, Count_Of (A, B, P));
   begin
      Assert (T.Success and then T.Value = To_I64 (F (3)), "trace " & F (2));
   end Trace_Row;

   procedure Mul_Row (F : Fixture_Reader.String_Vectors.Vector) is
      C    : constant Curve_Fp_Result :=
        New_Curve_Fp (To_I64 (F (1)), To_I64 (F (2)), To_U64 (F (3)));
      Pt   : constant Point := (False, To_U64 (F (4)), To_U64 (F (5)));
      Want : constant Point :=
        (if F (7) = "inf"
         then Point_At_Infinity
         else (False, To_U64 (F (7)), To_U64 (F (8))));
      R    : Point;
   begin
      Assert (C.Success, "curve");
      R := Scalar_Mul (C.Value, Pt, To_U64 (F (6)));
      Assert (R = Want, "k P");
      Assert (Is_On_Curve (C.Value, R), "on curve");
      Assert (Add (C.Value, R, Neg (C.Value, R)) = Point_At_Infinity, "P - P");
      Assert (Double (C.Value, Pt) = Add (C.Value, Pt, Pt), "double");
   end Mul_Row;

   procedure Big_Row (F : Fixture_Reader.String_Vectors.Vector) is
      A : constant I64 := To_I64 (F (1));
      B : constant I64 := To_I64 (F (2));
      P : constant U64 := To_U64 (F (3));
      C : constant Curve_Fp_Result := New_Curve_Fp (A, B, P);
      N : constant U64 := Count_Of (A, B, P);
      I : Natural := 4;
   begin
      while I + 1 <= Natural (F.Last_Index) loop
         declare
            Pt : constant Point := (False, To_U64 (F (I)), To_U64 (F (I + 1)));
         begin
            Assert (Is_On_Curve (C.Value, Pt), "on curve");
            Assert (Scalar_Mul (C.Value, Pt, N).Infinite, "N P = O");
            Assert (not Scalar_Mul (C.Value, Pt, N + 1).Infinite, "(N+1) P");
         end;
         I := I + 2;
      end loop;
   end Big_Row;

   procedure Angle_Row (F : Fixture_Reader.String_Vectors.Vector) is
      R : constant Real_Result :=
        Sato_Tate_Angle (To_I64 (F (1)), To_U64 (F (2)));
   begin
      Assert
        (R.Success
         and then abs (R.Value - Fixture_Reader.Num (F (3))) <= 4.0E-16 * 3.2,
         "angle");
   end Angle_Row;

   procedure Euler_Row (F : Fixture_Reader.String_Vectors.Vector) is
      R    : constant Real_Result :=
        Euler_Factor
          (To_I64 (F (1)),
           To_U64 (F (2)),
           F (3) = "1",
           Fixture_Reader.Num (F (4)));
      Want : constant Long_Float := Fixture_Reader.Num (F (5));
   begin
      Assert
        (R.Success and then abs (R.Value - Want) <= 1.0E-14 * abs Want,
         "euler");
   end Euler_Row;

   Coef : I64_Array (1 .. 120) := [others => 0];

   procedure Coef_Row (F : Fixture_Reader.String_Vectors.Vector) is
   begin
      Coef (Positive'Value (F (1))) := To_I64 (F (2));
   end Coef_Row;

   procedure Series_Row (F : Fixture_Reader.String_Vectors.Vector) is
      S : constant Long_Float := Fixture_Reader.Num (F (1));
      W : constant Long_Float := Fixture_Reader.Num (F (3));
      R : constant L_Result := L_Series (Coef, S);
   begin
      Assert
        (R.Success
         and then abs (R.Value.Value - W)
                  <= 4.0E-15 * Long_Float'Max (abs W, 1.0),
         "series");
      Assert
        ((R.Value.Tail_Bound <= Long_Float'Last) = (S > 11.0 / 6.0), "tail");
   end Series_Row;

   procedure Value_Row (F : Fixture_Reader.String_Vectors.Vector) is
      R : constant L_Result :=
        L_Value_At_1 (Coef, To_U64 (F (1)), Integer'Value (F (2)));
   begin
      Assert
        (R.Success
         and then abs (R.Value.Value - Fixture_Reader.Num (F (4))) <= 1.0E-15
         and then R.Value.Tail_Bound < 1.0E-15,
         "L(E,1)");
   end Value_Row;

   procedure Each_Invariant is new Each_Row (Invariant_Row);
   procedure Each_Count is new Each_Row (Count_Row);
   procedure Each_Trace is new Each_Row (Trace_Row);
   procedure Each_Mul is new Each_Row (Mul_Row);
   procedure Each_Big is new Each_Row (Big_Row);
   procedure Each_Angle is new Each_Row (Angle_Row);
   procedure Each_Euler is new Each_Row (Euler_Row);
   procedure Each_Coef is new Each_Row (Coef_Row);
   procedure Each_Series is new Each_Row (Series_Row);
   procedure Each_Value is new Each_Row (Value_Row);

   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Out_Coef   : I64_Array (1 .. 120) := [others => 0];
      Bad        : Boolean_Array (1 .. 120) := [others => False];
      Short      : U64_Array (1 .. 1) := [others => 0];
      Four       : I64_Array (1 .. 4) := [others => 0];
      Fp         : Curve_Fp_Result;
      Bad_Primes : constant U64_Array := [3, 2**62, 15, 37];
      St         : Status;
   begin
      Each_Invariant ("curve");
      Each_Count ("count");
      Assert (Rows > 2000, "count rows");
      Each_Trace ("trace");
      Each_Mul ("mul");
      Each_Big ("big");
      Each_Angle ("angle");
      Each_Euler ("euler");
      Each_Coef ("coef11a1");
      Bad (11) := True;
      St := L_Coefficients (Coef, Bad, Out_Coef);
      Assert (St.Success and then Out_Coef = Coef, "coefficients");
      Each_Series ("lseries");
      Each_Value ("lvalue11a1");

      --  Invalid inputs: each gives its error and none raises.
      Assert (not New_Curve (0, 0).Success, "singular curve");
      Assert
        (New_Curve (I64'Last, 1).Err.Kind = No_Value, "overflow of a product");
      for P of Bad_Primes loop
         Fp := New_Curve_Fp (-16, 16, P);
         Assert (not Fp.Success, "bad p" & U64'Image (P));
      end loop;
      Fp := New_Curve_Fp (-16, 16, 10_007);
      Assert (not Point_Count_BSGS (Fp.Value, Short).Success, "short work");
      Assert (not Frobenius_Trace (5, 100).Success, "Hasse");
      Assert (not Sato_Tate_Angle (5, 5).Success, "angle Hasse");
      Assert (not Euler_Factor (9, 5, True, 1.0).Success, "euler Hasse");
      Assert
        (not L_Coefficients (Four (1 .. 2), Bad (1 .. 4), Four).Success,
         "short ap");
      Assert (not L_Series (Coef, 1.5).Success, "s too small");
      Assert (not L_Value_At_1 (Coef, 11, 2).Success, "root number");
      Assert (Is_Prime (4_611_686_018_427_387_847), "large prime");
      Assert (not Is_Prime (2**61), "power of two");
   end Run_Test;

end Curve_Tests;
