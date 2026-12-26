--  Test code: theta_tau against theta1..theta4 at q = exp(i pi tau) for
--  Im tau >= 0.17, the theta3^4 identity for a reduced tau, and one
--  invalid tau. Generic over the real type.

with AUnit;
with AUnit.Simple_Test_Cases;

generic
   type Real is digits <>;
   Label : String;
package Theta_Tau_Tests is
   type Test_Case is new AUnit.Simple_Test_Cases.Test_Case with null record;
   overriding
   procedure Run_Test (T : in out Test_Case);
   overriding
   function Name (T : Test_Case) return AUnit.Message_String;
end Theta_Tau_Tests;
