with Ada.Text_IO;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Complete;
with Ricemath_Elliptic_Modular.Nome;
with Ricemath_Elliptic_Modular.Jacobi;
with Ricemath_Elliptic_Modular.Theta;
with Ricemath_Elliptic_Modular.Eta;
with Ricemath_Elliptic_Modular.Modular;

procedure Quick_Start is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Long_Float);
   package Nomes is new Ricemath_Elliptic_Modular.Nome (Long_Float);
   package Jacobi is new Ricemath_Elliptic_Modular.Jacobi (Long_Float);
   package Theta is new Ricemath_Elliptic_Modular.Theta (Long_Float);
   package Eta is new Ricemath_Elliptic_Modular.Eta (Long_Float);
   package Modular is new Ricemath_Elliptic_Modular.Modular (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);

   procedure Show (Label : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Label & " = ");
      Numbers.Put (Value, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;

   K   : constant Integrals.Result := Integrals.Ellipk (0.5);
   E   : constant Integrals.Result := Integrals.Ellipe (0.5);
   Q   : constant Nomes.Result := Nomes.Nome (0.5);
   J   : constant Jacobi.Triple_Result := Jacobi.Jacobi_Sn_Cn_Dn (0.3, 0.5);
   T   : constant Theta.Result := Theta.Theta3 ((0.0, 0.0), (0.1, 0.0));
   H   : constant Eta.Result := Eta.Dedekind_Eta ((0.0, 1.0));
   V   : constant Modular.Result := Modular.Klein_J ((0.0, 1.0));
   Bad : constant Integrals.Result := Integrals.Ellipk (1.0);
begin
   if K.Success
     and E.Success
     and Q.Success
     and J.Success
     and T.Success
     and H.Success
     and V.Success
   then
      Show ("K", K.Value);
      Show ("E", E.Value);
      Show ("nome", Q.Value);
      Show ("sn", J.Sn);
      Show ("theta3", T.Value.Re);
      Show ("eta(i)", H.Value.Re);
      Show ("j(i)", V.Value.Re);
   else
      raise Program_Error with "example calculation failed";
   end if;
   if not Bad.Success then
      Ada.Text_IO.Put_Line (Ricemath_Elliptic_Modular.Message (Bad.Err));
   else
      raise Program_Error with "K(1) must fail";
   end if;
end Quick_Start;
