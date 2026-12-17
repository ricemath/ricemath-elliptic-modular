--  Tests of the fixture reader, the replay helper and the float helpers.

with AUnit;
with AUnit.Simple_Test_Cases;

package Extra_Tests is

   type Fixture_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;

   overriding
   procedure Run_Test (T : in out Fixture_Case);

   overriding
   function Name (T : Fixture_Case) return AUnit.Message_String;

   generic
      type Real is digits <>;
      Label : String;
   package Ops_Tests is

      type Ops_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;

      overriding
      procedure Run_Test (T : in out Ops_Case);

      overriding
      function Name (T : Ops_Case) return AUnit.Message_String;

   end Ops_Tests;

end Extra_Tests;
