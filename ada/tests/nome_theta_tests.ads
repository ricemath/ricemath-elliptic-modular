--  Test code: fixture replay and ports of the Rust tests of
--  src/nome.rs and src/theta.rs.

with AUnit;
with AUnit.Simple_Test_Cases;

generic
   type Real is digits <>;
   Label : String;
package Nome_Theta_Tests is
   type Test_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Nome_Theta_Tests;
