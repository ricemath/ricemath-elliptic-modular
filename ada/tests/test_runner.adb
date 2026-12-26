with Ada.Command_Line;
with AUnit;
with AUnit.Reporter.Text;
with AUnit.Run;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Simple_Test_Cases;
with AUnit.Test_Suites;
with Curve_Tests;
with Extra_Tests;
with Document_Tests;
with Complete_Tests;
with Jacobi_Tests;
with Modular_Tests;
with Nome_Theta_Tests;
with Weierstrass_Tests;
with Theta_Tau_Tests;
with Ricemath_Elliptic_Modular;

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

         use AUnit.Assertions;
         use Ricemath_Elliptic_Modular;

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

         overriding
         procedure Run_Test (T : in out Test_Case) is
         begin
            Test_Version (T);
            Test_Error_Texts (T);
            Test_Constants (T);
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

      package Float_Ops_Float is new Extra_Tests.Ops_Tests (Float, "Float");
      package Float_Ops_Long is new
        Extra_Tests.Ops_Tests (Long_Float, "Long_Float");

      package Complete_Float is new Complete_Tests (Float, "Float");
      package Complete_Long is new Complete_Tests (Long_Float, "Long_Float");

      package Jacobi_Float is new Jacobi_Tests (Float, "Float");
      package Jacobi_Long is new Jacobi_Tests (Long_Float, "Long_Float");
      package Modular_Float is new Modular_Tests (Float, "Float");
      package Modular_Long is new Modular_Tests (Long_Float, "Long_Float");
      package Nome_Float is new Nome_Theta_Tests (Float, "Float");
      package Nome_Long is new Nome_Theta_Tests (Long_Float, "Long_Float");
      package Theta_Tau_Float is new Theta_Tau_Tests (Float, "Float");
      package Theta_Tau_Long is new Theta_Tau_Tests (Long_Float, "Long_Float");
      type Theta_Tau_Float_Access is access all Theta_Tau_Float.Test_Case;
      type Theta_Tau_Long_Access is access all Theta_Tau_Long.Test_Case;
      package Weierstrass_Float is new Weierstrass_Tests (Float, "Float");
      package Weierstrass_Long is new
        Weierstrass_Tests (Long_Float, "Long_Float");
      type Weierstrass_Float_Access is access all Weierstrass_Float.Test_Case;
      type Weierstrass_Long_Access is access all Weierstrass_Long.Test_Case;
      type Nome_Float_Access is access all Nome_Float.Test_Case;
      type Nome_Long_Access is access all Nome_Long.Test_Case;
      type Modular_Float_Access is access all Modular_Float.Test_Case;
      type Modular_Long_Access is access all Modular_Long.Test_Case;
      type Jacobi_Float_Access is access all Jacobi_Float.Test_Case;
      type Jacobi_Long_Access is access all Jacobi_Long.Test_Case;
      type Complete_Float_Access is access all Complete_Float.Test_Case;
      type Complete_Long_Access is access all Complete_Long.Test_Case;
      type Document_Access is access all Document_Tests.Test_Case;
      type Fixture_Access is access all Extra_Tests.Fixture_Case;
      type Curve_Access is access all Curve_Tests.Test_Case;
      type Ops_Float_Access is access all Float_Ops_Float.Ops_Case;
      type Ops_Long_Access is access all Float_Ops_Long.Ops_Case;
      type Float_Test_Access is access all Float_Tests.Test_Case;
      type Long_Test_Access is access all Long_Tests.Test_Case;

      function Suite return AUnit.Test_Suites.Access_Test_Suite is
         Float_Case : constant Float_Test_Access := new Float_Tests.Test_Case;
         Long_Case  : constant Long_Test_Access := new Long_Tests.Test_Case;
         Result     : constant AUnit.Test_Suites.Access_Test_Suite :=
           new AUnit.Test_Suites.Test_Suite;
      begin
         Result.Add_Test (Document_Access'(new Document_Tests.Test_Case));
         Result.Add_Test (Float_Case);
         Result.Add_Test (Long_Case);
         Result.Add_Test (Fixture_Access'(new Extra_Tests.Fixture_Case));
         Result.Add_Test (Ops_Float_Access'(new Float_Ops_Float.Ops_Case));
         Result.Add_Test (Ops_Long_Access'(new Float_Ops_Long.Ops_Case));
         Result.Add_Test
           (Complete_Float_Access'(new Complete_Float.Test_Case));
         Result.Add_Test (Complete_Long_Access'(new Complete_Long.Test_Case));
         Result.Add_Test (Jacobi_Float_Access'(new Jacobi_Float.Test_Case));
         Result.Add_Test (Jacobi_Long_Access'(new Jacobi_Long.Test_Case));
         Result.Add_Test (Modular_Float_Access'(new Modular_Float.Test_Case));
         Result.Add_Test (Modular_Long_Access'(new Modular_Long.Test_Case));
         Result.Add_Test (Nome_Float_Access'(new Nome_Float.Test_Case));
         Result.Add_Test (Nome_Long_Access'(new Nome_Long.Test_Case));
<<<<<<< HEAD
         Result.Add_Test (Curve_Access'(new Curve_Tests.Test_Case));
=======
         Result.Add_Test
           (Weierstrass_Float_Access'(new Weierstrass_Float.Test_Case));
         Result.Add_Test
           (Weierstrass_Long_Access'(new Weierstrass_Long.Test_Case));
         Result.Add_Test
           (Theta_Tau_Float_Access'(new Theta_Tau_Float.Test_Case));
         Result.Add_Test
           (Theta_Tau_Long_Access'(new Theta_Tau_Long.Test_Case));
>>>>>>> 40c96b1c79095b406f198178a650a0fd11effa80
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
