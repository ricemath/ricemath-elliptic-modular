--  Replays tests/data/uncertain_reference.tsv (path in the first argument)
--  through the uncertain overloads. Link the C library with the program.

with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with Ricemath_Elliptic_Modular.Uncertain;
use Ricemath_Elliptic_Modular.Uncertain;
with Ricemath_Elliptic_Modular.Complete;

procedure Uncertain_Check is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Long_Float);
   use Integrals;
   use Ada.Numerics.Long_Elementary_Functions;
   --  Both Ellipk (plain) and Ellipk (Measured) are visible below: a plain
   --  literal call needs no qualified expression.

   SD   : constant array (1 .. 4) of Long_Float := [0.002, 0.004, 0.006, 0.008];
   Rows : Natural := 0;

   procedure Fail (Msg : String) is
   begin
      Ada.Text_IO.Put_Line ("FAILED: " & Msg);
      Ada.Command_Line.Set_Exit_Status (1);
      raise Program_Error with Msg;
   end Fail;

   function Field (Line : String; N : Positive) return String is
      First : Positive := Line'First;
      Last  : Integer;
   begin
      for K in 2 .. N loop
         First := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, First) + 1;
      end loop;
      Last := Ada.Strings.Fixed.Index (Line, "" & ASCII.HT, First) - 1;
      if Last < First - 1 or else Last > Line'Last then
         Last := Line'Last;
      end if;
      return Line (First .. Last);
   end Field;

   function Same (A, B : Long_Float) return Boolean is (A = B);

   File : Ada.Text_IO.File_Type;
begin
   --  Plain calls with plain literals still compile and work.
   declare
      K : constant Result := Ellipk (0.5);
      U : constant Output := Ellipk ((Value => 0.5, Std_Dev => 0.002));
   begin
      if not K.Success or else not Same (K.Value, Value (U)) then
         Fail ("plain and uncertain Ellipk differ");
      end if;
   end;

   Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Ada.Command_Line.Argument (1));
   while not Ada.Text_IO.End_Of_File (File) loop
      declare
         Line : constant String := Ada.Text_IO.Get_Line (File);
         A    : array (1 .. 4) of Long_Float := [others => 1.0];
         G    : array (1 .. 4) of Long_Float := [others => 0.0];
         N    : Natural := 0;
         Want : Long_Float := 0.0;
         O    : Output;
         Name : constant String :=
           (if Line'Length = 0 then "" else Field (Line, 1));
      begin
         if Line'Length > 0 and then Line (Line'First) /= '#' then
            for I in 1 .. 4 loop
               if Field (Line, I + 1) /= "-" then
                  A (I) := Long_Float'Value (Field (Line, I + 1));
                  G (I) := Long_Float'Value (Field (Line, I + 5));
                  N := I;
               end if;
            end loop;
            for I in 1 .. N loop
               Want := Want + (G (I) * SD (I))**2;
            end loop;
            Want := Sqrt (Want);
            declare
               function M (I : Positive) return Measured is
                 ((Value => A (I), Std_Dev => SD (I)));
            begin
               if False then
                  null;
               elsif Name = "ellipk" then
                  O := Ellipk (M (1));
               elsif Name = "ellipe" then
                  O := Ellipe (M (1));
               elsif Name = "ellipf" then
                  O := Ellipf (M (1), M (2));
               elsif Name = "ellipe_incomplete" then
                  O := Ellipe_Incomplete (M (1), M (2));
               elsif Name = "ellippi" then
                  O := Ellippi (M (1), M (2));
               elsif Name = "ellippi_incomplete" then
                  O := Ellippi_Incomplete (M (1), M (2), M (3));
               elsif Name = "carlson_rf" then
                  O := Carlson_RF (M (1), M (2), M (3));
               elsif Name = "carlson_rd" then
                  O := Carlson_RD (M (1), M (2), M (3));
               elsif Name = "carlson_rc" then
                  O := Carlson_RC (M (1), M (2));
               elsif Name = "carlson_rj" then
                  O := Carlson_RJ (M (1), M (2), M (3), M (4));
               elsif Name = "carlson_rg" then
                  O := Carlson_RG (M (1), M (2), M (3));
               elsif Name = "nome" then
                  O := Nome (M (1));
               elsif Name = "parameter_from_nome" then
                  O := Parameter_From_Nome (M (1));
               elsif Name = "jacobi_sn" then
                  O := Jacobi_Sn (M (1), M (2));
               elsif Name = "jacobi_cn" then
                  O := Jacobi_Cn (M (1), M (2));
               elsif Name = "jacobi_dn" then
                  O := Jacobi_Dn (M (1), M (2));
               elsif Name = "jacobi_am" then
                  O := Jacobi_Am (M (1), M (2));
               elsif Name = "jacobi_epsilon" then
                  O := Jacobi_Epsilon (M (1), M (2));
               elsif Name = "jacobi_zeta" then
                  O := Jacobi_Zeta (M (1), M (2));
               elsif Name = "jacobi_sn_any_m" then
                  O := Jacobi_Sn_Any_M (M (1), M (2));
               elsif Name = "jacobi_cn_any_m" then
                  O := Jacobi_Cn_Any_M (M (1), M (2));
               elsif Name = "jacobi_dn_any_m" then
                  O := Jacobi_Dn_Any_M (M (1), M (2));
               elsif Name = "jacobi_arcsn" then
                  O := Jacobi_Arcsn (M (1), M (2));
               elsif Name = "jacobi_arccn" then
                  O := Jacobi_Arccn (M (1), M (2));
               elsif Name = "jacobi_arcdn" then
                  O := Jacobi_Arcdn (M (1), M (2));
               else
                  Fail ("unknown function " & Name);
               end if;
            end;
            if Status (O) /= 0 then
               Fail ("status: " & Line);
            end if;
            if abs (Std_Dev (O) - Want) > 1.0E-9 * Want then
               Fail ("std_dev: " & Line);
            end if;
            Rows := Rows + 1;
         end if;
      end;
   end loop;
   Ada.Text_IO.Close (File);
   if Rows < 100 then
      Fail ("too few rows");
   end if;

   --  A near_limit call gives status 0 and a note; the note has an image.
   declare
      O : constant Output :=
        Ellipf ((0.3, 0.0), (0.9995, 0.001));
   begin
      if Status (O) /= 0 or else Note (O) mod 256 /= Note_Near_Limit then
         Fail ("near_limit");
      end if;
      if Image (O)'Length = 0 then
         Fail ("note image");
      end if;
   end;
   --  A negative std_dev is an error and its value cannot be read.
   declare
      O : constant Output := Ellipk ((0.5, -1.0));
      V : Long_Float;
   begin
      if Status (O) = 0 then
         Fail ("negative std_dev");
      end if;
      V := Value (O);
      Fail ("value of a failed call was read:" & V'Image);
   exception
      when Unavailable =>
         null;
   end;
   Ada.Text_IO.Put_Line ("uncertain_check:" & Rows'Image & " rows pass");
end Uncertain_Check;
