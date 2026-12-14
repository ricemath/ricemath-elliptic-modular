with Ada.Strings.Bounded;

--  Errors are values, not exceptions. The texts equal the Display text of
--  the Rust Error in src/error.rs.
package Ricemath_Elliptic_Modular
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";

   --  The largest number of steps of the reduction rule.
   Reduce_Max_Steps : constant := 1000;

   Max_Text : constant := 120;

   package Texts is new Ada.Strings.Bounded.Generic_Bounded_Length
     (Max => Max_Text);

   type Error_Kind is
     (Invalid_Input, Unsupported, No_Value, No_Convergence);

   type Error (Kind : Error_Kind := Invalid_Input) is record
      Reason : Texts.Bounded_String;
      case Kind is
         when Invalid_Input | Unsupported =>
            Name : Texts.Bounded_String;
         when No_Value | No_Convergence =>
            null;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and Reason'Length <= Max_Text;

   function Unsupported_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and Reason'Length <= Max_Text;

   function No_Value_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   function No_Convergence_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

end Ricemath_Elliptic_Modular;
