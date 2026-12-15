with AUnit;
with AUnit.Simple_Test_Cases;

generic
   type Real is digits <>;
   Label : String;
package Complete_Tests is
   type Test_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Complete_Tests;
