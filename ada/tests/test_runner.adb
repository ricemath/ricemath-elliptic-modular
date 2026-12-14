with Ada.Command_Line;
with Ada.Exceptions;
with Ada.Strings.Fixed;
with Ada.Unchecked_Conversion;
with Interfaces;
with Fixtures;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Floats;

procedure Test_Runner is
   use type AUnit.Status;

   package Test_Support is
      function Suite return AUnit.Test_Suites.Access_Test_Suite;
   end Test_Support;

   package body Test_Support is

      --  The tests of the constants and the error texts. Real selects the
      --  instance of the generic package.
      generic
         type Real is digits <>;
         Label : String;
      package Numeric_Tests is

         type Test_Case is new AUnit.Simple_Test_Cases.Test_Case
         with null record;

         overriding
         procedure Run_Test (T : in out Test_Case);

         overriding
         function Name (T : Test_Case) return AUnit.Message_String;

      end Numeric_Tests;

      package body Numeric_Tests is

         package Num is new Ricemath_Elliptic_Modular.Numeric (Real);
         package Ops is new Ricemath_Elliptic_Modular.Floats (Real);

         use AUnit.Assertions;
         use Ricemath_Elliptic_Modular;
         use type Fixtures.Fields.Vector;

         --  The version of Cargo.toml: the first line that starts with version.
         function Cargo_Version return String is
            File   : Ada.Text_IO.File_Type;
            Prefix : constant String := "version = """;
         begin
            Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
            loop
               declare
                  Line : constant String := Ada.Text_IO.Get_Line (File);
               begin
                  if Line'Length > Prefix'Length
                    and then Line
                               (Line'First .. Line'First + Prefix'Length - 1)
                             = Prefix
                  then
                     Ada.Text_IO.Close (File);
                     return Line (Line'First + Prefix'Length .. Line'Last - 1);
                  end if;
               end;
            end loop;
         end Cargo_Version;

         procedure Test_Version
           (T : in out AUnit.Simple_Test_Cases.Test_Case'Class)
         is
            pragma Unreferenced (T);
         begin
            Assert
              (Version = Cargo_Version, "Version differs from Cargo.toml");
         end Test_Version;

         procedure Test_Error_Texts
           (T : in out AUnit.Simple_Test_Cases.Test_Case'Class)
         is
            pragma Unreferenced (T);
            Full_Text   : constant String (1 .. Max_Text) := [others => 'x'];
            Offset_Text : constant String (5 .. 8) := "pole";
         begin
            Assert
              (Message (Invalid_Input_Error ("m", "must be at most 1"))
               = "invalid input m: must be at most 1",
               "invalid input text");
            Assert
              (Message (Unsupported_Error ("q", "above the limit"))
               = "unsupported input q: above the limit",
               "unsupported text");
            Assert
              (Message (No_Value_Error ("pole")) = "no value: pole",
               "no value text");
            Assert
              (Message (No_Convergence_Error ("agm")) = "no convergence: agm",
               "no convergence text");
            Assert
              (Message (No_Value_Error ("")) = "no value: ", "empty reason");
            Assert
              (Message (Invalid_Input_Error (Full_Text, Full_Text))
               = "invalid input " & Full_Text & ": " & Full_Text,
               "maximum name and reason");
            Assert
              (Message (No_Value_Error (Offset_Text)) = "no value: pole",
               "reason with a nondefault lower bound");
         end Test_Error_Texts;

         procedure Check_Constant (Actual, Expected : Real; Label : String) is
         begin
            Assert (Actual = Expected, Label);
         end Check_Constant;

         procedure Test_Constants
           (T : in out AUnit.Simple_Test_Cases.Test_Case'Class)
         is
            pragma Unreferenced (T);
            C64 : constant Long_Float := 0.6;
         begin
            Check_Constant
              (Real (Reduce_Max_Steps), 1000.0, "Reduce_Max_Steps");
            Check_Constant (Num.Theta_Q_Max, Real (C64), "Theta_Q_Max");
         end Test_Constants;

         --  Given the shared tables, reading gives the Go reader row counts.
         procedure Test_Fixture_Counts is
            procedure Check (Name : String; Count : Natural) is
               Item : constant Fixtures.Table :=
                 Fixtures.Read ("tests/fixtures/" & Name & ".tsv");
            begin
               Assert (Natural (Item.Data.Length) = Count, Name & " count");
               Assert (Fixtures.Column (Item, "error") > 1, "column lookup");
            end Check;
         begin
            Check ("values", 1613);
            Check ("values_f32", 1533);
            Check ("reduce", 44);
            Check ("reduce_f32", 44);
         end Test_Fixture_Counts;

         --  Given a malformed row, reading reports its physical line.
         procedure Test_Fixture_Edges is
            Path : constant String := "target/ada/reader-test.tsv";
            File : Ada.Text_IO.File_Type;
            Tab  : constant Character := Character'Val (9);
         begin
            Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
            Ada.Text_IO.Put_Line (File, "# comment");
            Ada.Text_IO.Put_Line (File, "a" & Tab & "b");
            Ada.Text_IO.Put_Line (File, "# comment");
            Ada.Text_IO.Put_Line (File, "1" & Tab);
            Ada.Text_IO.Close (File);
            declare
               Item : constant Fixtures.Table := Fixtures.Read (Path);
            begin
               Assert (Item.Data (1).Values (2) = "", "empty final field");
               Assert (Item.Data (1).Line = 4, "physical line");
            end;
            Ada.Text_IO.Open (File, Ada.Text_IO.Append_File, Path);
            Ada.Text_IO.Put_Line (File, "bad");
            Ada.Text_IO.Close (File);
            begin
               declare
                  Item : constant Fixtures.Table := Fixtures.Read (Path);
               begin
                  Assert (Item.Data.Is_Empty, "bad row accepted");
               end;
               Assert (False, "bad row accepted");
            exception
               when E : Fixtures.Format_Error =>
                  Assert
                    (Ada.Strings.Fixed.Index
                       (Ada.Exceptions.Exception_Message (E), ": 5:")
                     > 0,
                     "bad row line missing");
            end;
            Assert (Fixtures.Number ("1.25") = 1.25, "number");
            Assert (Fixtures.Number ("inf") > Long_Float'Last, "infinity");
            Assert
              (Fixtures.Number ("-inf") < Long_Float'First,
               "negative infinity");
            declare
               Value : constant Long_Float := Fixtures.Number ("nan");
            begin
               Assert (Value /= Value, "NaN");
            end;
         end Test_Fixture_Edges;

         --  Given absent headers, bad numbers, or missing columns, helpers
         --  reject the input rather than return a default value.
         procedure Test_Reader_Rejections is
            Path : constant String := "target/ada/empty-table.tsv";
            File : Ada.Text_IO.File_Type;
         begin
            Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
            Ada.Text_IO.Put_Line (File, "# no header");
            Ada.Text_IO.Close (File);
            begin
               declare
                  Item : constant Fixtures.Table := Fixtures.Read (Path);
               begin
                  Assert (Item.Data.Is_Empty, "header check");
               end;
               Assert (False, "missing header accepted");
            exception
               when Fixtures.Format_Error =>
                  null;
            end;
            for Input of
              Fixtures.Fields.Vector'
                (Fixtures.Fields.To_Vector ("", 1)
                 & Fixtures.Fields.To_Vector ("invalid", 1))
            loop
               begin
                  declare
                     Value : constant Long_Float := Fixtures.Number (Input);
                  begin
                     Assert (Value = 0.0, "invalid number");
                  end;
                  Assert (False, "invalid number accepted");
               exception
                  when Fixtures.Format_Error =>
                     null;
               end;
            end loop;
            begin
               declare
                  Item  : constant Fixtures.Table :=
                    Fixtures.Read ("tests/fixtures/values.tsv");
                  Index : constant Positive :=
                    Fixtures.Column (Item, "absent");
               begin
                  Assert (Index = 1, "column lookup");
               end;
               Assert (False, "missing column accepted");
            exception
               when Fixtures.Format_Error =>
                  null;
            end;
         end Test_Reader_Rejections;

         function Oracle (Input : Fixtures.Row) return Fixtures.Outcome is
            use Fixtures;
            Fault : constant String := Input.Values (11);
         begin
            if Fault = "NoValue" then
               return (False, No_Value_Error ("test"));
            elsif Fault /= "-" then
               return (False, Invalid_Input_Error ("m", "test"));
            end if;
            return (True, Number (Input.Values (6)), 0.0);
         end Oracle;

         function Wrong (Input : Fixtures.Row) return Fixtures.Outcome is
            pragma Unreferenced (Input);
         begin
            return (True, -1.0, 0.0);
         end Wrong;

         --  Given a fixture callback, replay checks all selected rows and
         --  rejects a callback that returns incorrect values or errors.
         procedure Test_Replay_Loop is
            Item : constant Fixtures.Table :=
              Fixtures.Read ("tests/fixtures/values.tsv");
         begin
            Fixtures.Replay (Item, "ellipk", 2.0**(-52), Oracle'Access);
            begin
               Fixtures.Replay (Item, "ellipk", 2.0**(-52), Wrong'Access);
               Assert (False, "wrong callback accepted");
            exception
               when Fixtures.Format_Error =>
                  null;
            end;
            begin
               Fixtures.Replay (Item, "absent", 2.0**(-52), Oracle'Access);
               Assert (False, "no matching rows accepted");
            exception
               when Fixtures.Format_Error =>
                  null;
            end;
         end Test_Replay_Loop;

         --  Given reference values, the replay accepts bounds and rejects
         --  corrupt results, NaN, and mismatched route X values.
         procedure Test_Replay is
            use Fixtures;
            Eps : constant Long_Float := 2.0**(-Real'Machine_Mantissa + 1);
         begin
            Assert (Within (1.0, 1.0, 1.0, 4.0, Eps), "exact replay");
            Assert
              (Within (1.0 + 4.0 * Eps, 1.0, 1.0, 4.0, Eps),
               "inclusive bound");
            Assert
              (not Within (1.0 + 8.0 * Eps, 1.0, 1.0, 4.0, Eps),
               "wrong result accepted");
            Assert
              (not Within (Number ("nan"), 1.0, 1.0, 4.0, Eps),
               "NaN accepted");
            Assert
              (not Within (Number ("inf"), 1.0, 1.0, 4.0, Eps),
               "infinity accepted");
            Assert
              (Within (1.0, 1.0, 1.0, 4.0, Eps, (True, 1.0 + Eps)),
               "route X bound");
            Assert
              (not Within (1.0, 1.0, 1.0, 4.0, Eps, (True, Number ("nan"))),
               "NaN route X");
            Assert (not Optional ("-").Present, "absent value");
            Assert (Optional ("0").Value = 0.0, "optional zero");
            Assert
              (Natural (Numbers ("1.25;-2", ';').Length) = 2, "number list");
            Assert (Numbers ("-", ';').Is_Empty, "absent list");
         end Test_Replay;

         function Same_Bits (Left, Right : Real) return Boolean is
            type Bytes is array (1 .. Real'Size / 8) of Interfaces.Unsigned_8;
            function Bits is new Ada.Unchecked_Conversion (Real, Bytes);
         begin
            return Bits (Left) = Bits (Right);
         end Same_Bits;

         --  Given exact inputs from the Rust Float tests, the port returns
         --  the same exact powers and integral values for both types.
         procedure Test_Float_Helpers is
         begin
            Assert (Same_Bits (Ops.Round (0.5), 1.0), "positive tie");
            Assert (Same_Bits (Ops.Round (-2.5), -3.0), "negative tie");
            Assert (Ops.Round (0.5 - Ops.Epsilon / 4.0) = 0.0, "below tie");
            Assert
              (Real'Copy_Sign (1.0, Ops.Round (-0.0)) = -1.0, "negative zero");
            Assert (Same_Bits (Ops.Scalbn (3.0, 4), 48.0), "scale");
            Assert
              (Ops.Scalbn (1.0, Real'Machine_Emax) > Real'Last,
               "scale overflow");
            Assert
              (Ops.Scalbn (1.0, Integer'First) = 0.0,
               "scale extreme underflow");
            Assert
              (Same_Bits (Ops.Scalbn (-0.0, Integer'Last), -0.0),
               "scale negative zero");
            Assert
              (Same_Bits
                 (Ops.Scalbn
                    (2.0**(Real'Machine_Emin - 1), -Real'Machine_Mantissa + 1),
                  2.0**(Real'Machine_Emin - Real'Machine_Mantissa)),
               "least subnormal");
            Assert (Ops.Scalbn (0.0, Integer'Last) = 0.0, "scale zero");
            Assert
              (Ops.Is_Finite (1.0)
               and then not Ops.Is_Finite (Ops.Scalbn (1.0, Integer'Last)),
               "finite check");
         end Test_Float_Helpers;

         overriding
         procedure Run_Test (T : in out Test_Case) is
         begin
            Test_Version (T);
            Test_Error_Texts (T);
            Test_Constants (T);
            Test_Float_Helpers;
            Test_Fixture_Counts;
            Test_Fixture_Edges;
            Test_Reader_Rejections;
            Test_Replay;
            Test_Replay_Loop;
         end Run_Test;

         overriding
         function Name (T : Test_Case) return AUnit.Message_String is
            pragma Unreferenced (T);
         begin
            return AUnit.Format ("Numeric " & Label);
         end Name;

      end Numeric_Tests;

      package Float_Tests is new Numeric_Tests (Float, "Float");
      package Long_Tests is new Numeric_Tests (Long_Float, "Long_Float");

      type Float_Test_Access is access all Float_Tests.Test_Case;
      type Long_Test_Access is access all Long_Tests.Test_Case;

      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Float_Case : constant Float_Test_Access := new Float_Tests.Test_Case;
         Long_Case  : constant Long_Test_Access := new Long_Tests.Test_Case;
         Result     : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test (Float_Case);
         Result.Add_Test (Long_Case);
         return Result;
      end Suite;

   end Test_Support;

   function Run is new AUnit.Run.Test_Runner_With_Status (Test_Support.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
