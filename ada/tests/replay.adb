with Ada.Numerics.Long_Elementary_Functions;
with Ada.Strings.Fixed;
with Fixture_Reader; use Fixture_Reader;

package body Replay is

   use Ricemath_Elliptic_Modular;

   --  err <= bound, false for a NaN.
   function Within (Err, Bound : Long_Float) return Boolean
   is (Err <= Bound);

   function Hypot (X, Y : Long_Float) return Long_Float is
      Big   : constant Long_Float := Long_Float'Max (abs X, abs Y);
      Small : constant Long_Float := Long_Float'Min (abs X, abs Y);
   begin
      if X /= X or else Y /= Y then
         return X + Y;
      elsif Big = 0.0 then
         return 0.0;
      end if;
      return
        Big
        * Ada.Numerics.Long_Elementary_Functions.Sqrt (1.0 + (Small / Big)**2);
   end Hypot;

   --  The error of an error field: the kind and the input name must agree.
   function Same_Error (Got : Error; Want : String) return Boolean is
      Colon : constant Natural := Ada.Strings.Fixed.Index (Want, ":");
   begin
      if Colon = 0 then
         return Want = "NoValue" and then Got.Kind = No_Value;
      end if;
      declare
         Kind : constant String := Want (Want'First .. Colon - 1);
         Name : constant String := Want (Colon + 1 .. Want'Last);
      begin
         if Kind = "InvalidInput" and then Got.Kind = Invalid_Input then
            return Texts.To_String (Got.Name) = Name;
         elsif Kind = "Unsupported" and then Got.Kind = Unsupported then
            return Texts.To_String (Got.Name) = Name;
         end if;
         return False;
      end;
   end Same_Error;

   procedure Check_Row
     (Where    : String;
      T        : Fixture_Reader.Table;
      Row      : Fixture_Reader.String_Vectors.Vector;
      Eps      : Long_Float;
      Failed   : Boolean;
      Err      : Ricemath_Elliptic_Modular.Error;
      Re, Im   : Long_Float;
      Rep      : in out Report;
      Failures : in out Fixture_Reader.String_Vectors.Vector)
   is
      function Field (Name : String) return String
      is (Row (Column (T, Name)));

      Want_Error : constant String := Field ("error");
   begin
      Rep.Rows := Rep.Rows + 1;
      if Want_Error /= "-" then
         Rep.Error_Rows := Rep.Error_Rows + 1;
         if not (Failed and then Same_Error (Err, Want_Error)) then
            Failures.Append (Where & ": expected " & Want_Error);
         end if;
         return;
      end if;
      if Failed then
         Failures.Append (Where & ": got the error " & Message (Err));
         return;
      end if;
      declare
         O     : constant Long_Float := Num (Field ("o"));
         O_Im  : constant Long_Float :=
           (if Is_None (Field ("o_im")) then 0.0 else Num (Field ("o_im")));
         Unit  : constant Long_Float := Eps * Num (Field ("scale"));
         Bound : constant Long_Float := Num (Field ("k")) * Unit;
         Diff  : constant Long_Float := Hypot (Re - O, Im - O_Im);
      begin
         if Unit > 0.0 and then Diff / Unit > Rep.Worst then
            Rep.Worst := Diff / Unit;
         end if;
         if not Within (Diff, Bound) then
            Failures.Append (Where & ": route O");
         end if;
         if not Is_None (Field ("x")) then
            declare
               X : constant Long_Float := Num (Field ("x"));
            begin
               Rep.X_Rows := Rep.X_Rows + 1;
               if not Within (abs (Re - X), Bound + abs (X - O)) then
                  Failures.Append (Where & ": route X");
               end if;
            end;
         end if;
      end;
   end Check_Row;

   function Replay_Real
     (T : Fixture_Reader.Table; Name : String; Eps : Long_Float) return Report
   is
      Result   : Report;
      Failures : String_Vectors.Vector;
      C_Func   : constant Natural := Column (T, "function");
      C_A      : constant Natural := Column (T, "a");
      C_B      : constant Natural := Column (T, "b");
   begin
      for I in T.Rows.First_Index .. T.Rows.Last_Index loop
         declare
            Row : constant String_Vectors.Vector := T.Rows (I);
         begin
            if Row (C_Func) = Name then
               declare
                  A      : constant Real := Real (Num (Row (C_A)));
                  B      : constant Real :=
                    (if Is_None (Row (C_B))
                     then 0.0
                     else Real (Num (Row (C_B))));
                  V      : Real := 0.0;
                  Failed : Boolean;
                  E      : Error;
               begin
                  F (A, B, V, Failed, E);
                  Check_Row
                    (Name & " row " & Natural'Image (I),
                     T,
                     Row,
                     Eps,
                     Failed,
                     E,
                     Long_Float (V),
                     0.0,
                     Result,
                     Failures);
               end;
            end if;
         end;
      end loop;
      if not Failures.Is_Empty then
         raise Replay_Failed
           with
             "failed rows: "
             & Natural'Image (Natural (Failures.Length))
             & " "
             & Failures.First_Element;
      end if;
      return Result;
   end Replay_Real;

end Replay;
