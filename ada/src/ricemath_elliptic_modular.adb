package body Ricemath_Elliptic_Modular
  with SPARK_Mode => On
is

   --  Fixed storage keeps error text within SPARK and needs no allocation.
   package body Texts is
      function To_Bounded_String (Value : String) return Bounded_String is
         Result : Bounded_String;
      begin
         Result.Last := Value'Length;
         Result.Data (1 .. Result.Last) := Value;
         return Result;
      end To_Bounded_String;

      function To_String (Value : Bounded_String) return String
      is (Value.Data (1 .. Value.Last));
   end Texts;

   function Invalid_Input_Error (Name, Reason : String) return Error
   is (Kind   => Invalid_Input,
       Reason => Texts.To_Bounded_String (Reason),
       Name   => Texts.To_Bounded_String (Name));

   function Unsupported_Error (Name, Reason : String) return Error
   is (Kind   => Unsupported,
       Reason => Texts.To_Bounded_String (Reason),
       Name   => Texts.To_Bounded_String (Name));

   function No_Value_Error (Reason : String) return Error
   is (Kind => No_Value, Reason => Texts.To_Bounded_String (Reason));

   function No_Convergence_Error (Reason : String) return Error
   is (Kind => No_Convergence, Reason => Texts.To_Bounded_String (Reason));

   function Message (E : Error) return String is
      Reason : constant String := Texts.To_String (E.Reason);
   begin
      case E.Kind is
         when Invalid_Input  =>
            return "invalid input " & Texts.To_String (E.Name) & ": " & Reason;

         when Unsupported    =>
            return
              "unsupported input " & Texts.To_String (E.Name) & ": " & Reason;

         when No_Value       =>
            return "no value: " & Reason;

         when No_Convergence =>
            return "no convergence: " & Reason;
      end case;
   end Message;

end Ricemath_Elliptic_Modular;
