--  Test code: fixture replay and ports of the Rust tests of
--  src/jacobi_complex.rs, src/modular_group.rs and src/eta.rs.

with AUnit;
with AUnit.Simple_Test_Cases;

generic
   type Real is digits <>;
   Label : String;
package Modular_Tests is
   type Test_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Modular_Tests;
