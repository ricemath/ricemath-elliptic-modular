with Ada.Containers;
with Ada.Strings.Fixed;
with Ada.Text_IO;

package body Fixture_Reader is

   use type Ada.Containers.Count_Type;

   function Split (Line : String) return String_Vectors.Vector is
      Result : String_Vectors.Vector;
      Start  : Positive := Line'First;
   begin
      for I in Line'Range loop
         if Line (I) = ASCII.HT then
            Result.Append (Line (Start .. I - 1));
            Start := I + 1;
         end if;
      end loop;
      Result.Append (Line (Start .. Line'Last));
      return Result;
   end Split;

   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Number : Natural := 0;
      Have   : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Number := Number + 1;
            if Line'Length > 0 and then Line (Line'First) = '#' then
               null;
            elsif not Have then
               Result.Columns := Split (Line);
               Have := True;
            else
               declare
                  Fields : constant String_Vectors.Vector := Split (Line);
               begin
                  if Fields.Length /= Result.Columns.Length then
                     Ada.Text_IO.Close (File);
                     raise Bad_Fixture
                       with
                         Path
                         & ":"
                         & Ada.Strings.Fixed.Trim
                             (Number'Image, Ada.Strings.Both)
                         & ": bad row";
                  end if;
                  Result.Rows.Append (Fields);
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if not Have then
         raise Bad_Fixture with Path & ": no column line";
      end if;
      return Result;
   end Read;

   function Column (T : Table; Name : String) return Natural is
   begin
      for I in T.Columns.First_Index .. T.Columns.Last_Index loop
         if T.Columns (I) = Name then
            return I;
         end if;
      end loop;
      raise Bad_Fixture with "missing column " & Name;
   end Column;

   function Num (Field : String) return Long_Float is
      Big  : Long_Float := Long_Float'Last;
      Text : constant String := Field;
   begin
      if Field = "inf" then
         return Big * 2.0;
      elsif Field = "-inf" then
         return -(Big * 2.0);
      elsif Field = "nan" then
         Big := Big * 2.0;
         return Big - Big;
      end if;
      --  Rust writes 1e-05; Ada needs a point before the exponent.
      if Ada.Strings.Fixed.Index (Text, ".") = 0 then
         declare
            E : constant Natural := Ada.Strings.Fixed.Index (Text, "e");
         begin
            if E > 0 then
               return
                 Long_Float'Value (Text (Text'First .. E - 1) & ".0"
                                   & Text (E .. Text'Last));
            end if;
         end;
      end if;
      return Long_Float'Value (Text);
   exception
      when Constraint_Error =>
         raise Bad_Fixture with "bad number " & Field;
   end Num;

end Fixture_Reader;
