with Ada.Exceptions;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ada.Unchecked_Conversion;
with Interfaces;

package body Fixtures is
   function From_Bits is new
     Ada.Unchecked_Conversion (Interfaces.Unsigned_64, Long_Float);

   function Split (Text : String) return Fields.Vector is
      Result : Fields.Vector;
      Start  : Positive := Text'First;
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
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line   : Natural := 0;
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
                  elsif Natural (Values.Length)
                    /= Natural (Result.Columns.Length)
                  then
                     raise Format_Error
                       with Path & ":" & Line'Image & ": wrong field count";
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
         raise Format_Error
           with
             "bad number "
             & Field
             & ": "
             & Ada.Exceptions.Exception_Message (E);
   end Number;
   function Optional (Field : String) return Optional_Number is
   begin
      if Field = "-" then
         return (Present => False);
      end if;
      return (Present => True, Value => Number (Field));
   end Optional;

   function Numbers
     (Field : String; Separator : Character) return Values.Vector
   is
      Result : Values.Vector;
      Start  : Positive := Field'First;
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

   function Within
     (Actual, Oracle, Scale, K, Epsilon : Long_Float;
      Route_X                           : Optional_Number :=
        (Present => False)) return Boolean
   is
      Unit  : constant Long_Float := Epsilon * Scale;
      Bound : constant Long_Float := K * Unit;
   begin
      return
        abs (Actual - Oracle) <= Bound
        and then (not Route_X.Present
                  or else abs (Actual - Route_X.Value)
                          <= Bound + abs (Route_X.Value - Oracle));
   end Within;
   function Error_Matches
     (Fault : Ricemath_Elliptic_Modular.Error; Expected : String)
      return Boolean
   is
      use Ricemath_Elliptic_Modular;
   begin
      case Fault.Kind is
         when No_Value       =>
            return Expected = "NoValue";

         when Invalid_Input  =>
            return Expected = "InvalidInput:" & Texts.To_String (Fault.Name);

         when Unsupported    =>
            return Expected = "Unsupported:" & Texts.To_String (Fault.Name);

         when No_Convergence =>
            return False;
      end case;
   end Error_Matches;

   function Distance (X, Y : Long_Float) return Long_Float is
      use Ada.Numerics.Long_Elementary_Functions;
      A     : constant Long_Float := abs X;
      B     : constant Long_Float := abs Y;
      Large : constant Long_Float := Long_Float'Max (A, B);
      Small : constant Long_Float := Long_Float'Min (A, B);
   begin
      if X /= X or else Y /= Y then
         return Number ("nan");
      elsif Large = 0.0 or else Large > Long_Float'Last then
         return Large;
      end if;
      return Large * Sqrt (1.0 + (Small / Large)**2);
   end Distance;

   procedure Replay
     (Item          : Table;
      Function_Name : String;
      Epsilon       : Long_Float;
      Evaluate      : access function (Input : Row) return Outcome)
   is
      Count : Natural := 0;
      function Field (Input : Row; Name : String) return String
      is (Input.Values (Column (Item, Name)));
      function Check (Input : Row; Got : Outcome) return Boolean is
         Expected : constant String := Field (Input, "error");
      begin
         if Expected /= "-" then
            return
              not Got.Success and then Error_Matches (Got.Fault, Expected);
         elsif not Got.Success then
            return False;
         end if;
         declare
            O         : constant Long_Float := Number (Field (Input, "o"));
            O_Im      : constant Optional_Number :=
              Optional (Field (Input, "o_im"));
            X         : constant Optional_Number :=
              Optional (Field (Input, "x"));
            Unit      : constant Long_Float :=
              Epsilon * Number (Field (Input, "scale"));
            Bound     : constant Long_Float :=
              Number (Field (Input, "k")) * Unit;
            Imaginary : constant Long_Float :=
              (if O_Im.Present then O_Im.Value else 0.0);
         begin
            return
              Distance (Got.Re - O, Got.Im - Imaginary) <= Bound
              and then (not X.Present
                        or else abs (Got.Re - X.Value)
                                <= Bound + abs (X.Value - O));
         end;
      end Check;
   begin
      for Input of Item.Data loop
         if Field (Input, "function") = Function_Name then
            Count := Count + 1;
            if not Check (Input, Evaluate (Input)) then
               raise Format_Error
                 with
                   Function_Name & ":" & Input.Line'Image & ": replay failed";
            end if;
         end if;
      end loop;
      if Count = 0 then
         raise Format_Error with Function_Name & ": no matching rows";
      end if;
   end Replay;
end Fixtures;
