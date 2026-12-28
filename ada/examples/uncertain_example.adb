--  Uncertain call of K(m) with m = 0.5 +/- 0.002. The page docs/ada.md
--  (section "Numbers with an uncertainty") builds this file as main.adb.

with Ada.Text_IO;
with Ricemath_Elliptic_Modular.Uncertain;
with Ricemath_Elliptic_Modular.Complete;

procedure Uncertain_Example is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Long_Float);
   package Uncertain renames Ricemath_Elliptic_Modular.Uncertain;
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);

   Plain : constant Integrals.Result := Integrals.Ellipk (0.5);
   Meas  : constant Uncertain.Output :=
     Uncertain.Ellipk ((Value => 0.5, Std_Dev => 0.002));
begin
   if not Plain.Success then
      raise Program_Error with "plain K(0.5) failed";
   end if;
   Ada.Text_IO.Put ("K = ");
   Numbers.Put (Uncertain.Value (Meas), Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.Put (" +/- ");
   Numbers.Put (Uncertain.Std_Dev (Meas), Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.New_Line;
end Uncertain_Example;
