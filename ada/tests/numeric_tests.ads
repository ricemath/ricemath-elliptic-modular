with AUnit.Test_Cases;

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
