package body Ricemath_Elliptic_Modular
  with SPARK_Mode => On
is

   function Invalid_Input_Error (Name, Reason : String) return Error is
     (Kind   => Invalid_Input,
      Reason => Texts.To_Bounded_String (Reason),
      Name   => Texts.To_Bounded_String (Name));

   function Unsupported_Error (Name, Reason : String) return Error is
     (Kind   => Unsupported,
      Reason => Texts.To_Bounded_String (Reason),
      Name   => Texts.To_Bounded_String (Name));

   function No_Value_Error (Reason : String) return Error is
     (Kind   => No_Value,
      Reason => Texts.To_Bounded_String (Reason));

   function No_Convergence_Error (Reason : String) return Error is
     (Kind   => No_Convergence,
      Reason => Texts.To_Bounded_String (Reason));

   function Message (E : Error) return String is
      Reason : constant String := Texts.To_String (E.Reason);
   begin
      case E.Kind is
         when Invalid_Input =>
            return "invalid input " & Texts.To_String (E.Name) & ": "
              & Reason;
         when Unsupported =>
            return "unsupported input " & Texts.To_String (E.Name) & ": "
              & Reason;
         when No_Value =>
            return "no value: " & Reason;
         when No_Convergence =>
            return "no convergence: " & Reason;
      end case;
   end Message;

end Ricemath_Elliptic_Modular;
