--  Test code: replay of weierstrass_zeta rows (tests/data) and one invalid
--  input for Zeta, Sigma and P_Prime. Generic over the real type.

with AUnit;
with AUnit.Simple_Test_Cases;

generic
   type Real is digits <>;
   Label : String;
package Weierstrass_Tests is
   type Test_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Weierstrass_Tests;
