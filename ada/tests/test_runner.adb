with Ada.Command_Line;
with Ada.Text_IO;
with AUnit;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Ricemath_Elliptic_Modular;

procedure Test_Runner is

   --  The tests of the constants and the error texts. Real selects the
   --  instance of the generic package.
   generic
      type Real is digits <>;
      Label : String;
   package Numeric_Tests is

      type Test_Case is new AUnit.Test_Cases.Test_Case with null record;

      overriding procedure Register_Tests (T : in out Test_Case);

      overriding function Name (T : Test_Case) return AUnit.Message_String;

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
                 and then Line (Line'First .. Line'First + Prefix'Length - 1)
                          = Prefix
               then
                  Ada.Text_IO.Close (File);
                  return Line (Line'First + Prefix'Length .. Line'Last - 1);
               end if;
            end;
         end loop;
      end Cargo_Version;

      procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert (Version = Cargo_Version, "Version differs from Cargo.toml");
      end Test_Version;

      procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
      begin
         Assert
           (Message (Invalid_Input_Error ("m", "must be at most 1"))
            = "invalid input m: must be at most 1", "invalid input text");
         Assert
           (Message (Unsupported_Error ("q", "above the limit"))
            = "unsupported input q: above the limit", "unsupported text");
         Assert
           (Message (No_Value_Error ("pole")) = "no value: pole",
            "no value text");
         Assert
           (Message (No_Convergence_Error ("agm"))
            = "no convergence: agm", "no convergence text");
      end Test_Error_Texts;

      procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         C64 : constant Long_Float := 0.6;
      begin
         Assert (Reduce_Max_Steps = 1000, "Reduce_Max_Steps");
         Assert (Num.Theta_Q_Max = Real (C64), "Theta_Q_Max");
      end Test_Constants;

      overriding procedure Register_Tests (T : in out Test_Case) is
         use AUnit.Test_Cases.Registration;
      begin
         Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
         Register_Routine (T, Test_Error_Texts'Access, "Error texts");
         Register_Routine (T, Test_Constants'Access, "Public constants");
      end Register_Tests;

      overriding function Name (T : Test_Case) return AUnit.Message_String is
         pragma Unreferenced (T);
      begin
         return AUnit.Format ("Numeric " & Label);
      end Name;

   end Numeric_Tests;


   package Float_Tests is new Numeric_Tests (Float, "Float");
   package Long_Tests is new Numeric_Tests (Long_Float, "Long_Float");

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
      Result : constant AUnit.Test_Suites.Access_Test_Suite :=
        new AUnit.Test_Suites.Test_Suite;
   begin
      Result.Add_Test (new Float_Tests.Test_Case);
      Result.Add_Test (new Long_Tests.Test_Case);
      return Result;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;

begin
   if Run (Reporter) /= AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
