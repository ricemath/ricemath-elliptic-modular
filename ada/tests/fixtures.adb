with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   function From_Bits is new Ada.Unchecked_Conversion
     (Interfaces.Unsigned_64, Long_Float);

   function Split (Text : String) return Fields.Vector is
      Result : Fields.Vector;
      Start : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Character'Val (9) then
            Result.Append (Text (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Text (Start .. Text'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File : Ada.Text_IO.File_Type;
      Result : Table;
      Line : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         Line := Line + 1;
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Values : constant Fields.Vector := Split (Text);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Values;
                  elsif Natural (Values.Length) /=
                    Natural (Result.Columns.Length)
                  then
                     raise Format_Error with Path & ":" & Line'Image &
                       ": wrong field count";
                  else
                     Result.Data.Append (Row'(Values, Line));
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Format_Error with Path & ": missing header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;

   function Column (Item : Table; Name : String) return Positive is
   begin
      for I in Item.Columns.First_Index .. Item.Columns.Last_Index loop
         if Item.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Format_Error with "missing column: " & Name;
   end Column;

   function Number (Field : String) return Long_Float is
   begin
      if Field = "nan" then
         return From_Bits (16#7ff8_0000_0000_0000#);
      elsif Field = "inf" then
         return From_Bits (16#7ff0_0000_0000_0000#);
      elsif Field = "-inf" then
         return From_Bits (16#fff0_0000_0000_0000#);
      end if;
      return Long_Float'Value (Field);
   exception
      when E : Constraint_Error =>
         raise Format_Error with "bad number " & Field & ": " &
           Ada.Exceptions.Exception_Message (E);
   end Number;
   function Optional (Field : String) return Optional_Number is
   begin
      if Field = "-" then
         return (Present => False);
      end if;
      return (Present => True, Value => Number (Field));
   end Optional;

   function Numbers (Field : String; Separator : Character)
     return Values.Vector
   is
      Result : Values.Vector;
      Start : Positive := Field'First;
   begin
      if Field = "-" then
         return Result;
      end if;
      for I in Field'Range loop
         if Field (I) = Separator then
            Result.Append (Number (Field (Start .. I - 1)));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Number (Field (Start .. Field'Last)));
      return Result;
   end Numbers;

   function Within (Actual, Oracle, Scale, K, Epsilon : Long_Float;
                    Route_X : Optional_Number := (Present => False))
     return Boolean
   is
      Unit : constant Long_Float := Epsilon * Scale;
      Bound : constant Long_Float := K * Unit;
   begin
      return abs (Actual - Oracle) <= Bound and then
        (not Route_X.Present or else
         abs (Actual - Route_X.Value) <=
           Bound + abs (Route_X.Value - Oracle));
   end Within;
end Fixtures;
