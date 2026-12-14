--  Errors are values, not exceptions. The texts equal the Display text of
--  the Rust Error in src/error.rs.

package Ricemath_Elliptic_Modular
  with SPARK_Mode => On
is

   Version : constant String := "0.1.1";

   --  The largest number of steps of the reduction rule.
   Reduce_Max_Steps : constant := 1000;

   Max_Text : constant := 120;

   package Texts is
      type Bounded_String is private;

      function To_Bounded_String (Value : String) return Bounded_String
      with Pre => Value'Length <= Max_Text;

      function To_String (Value : Bounded_String) return String
      with
        Post =>
          To_String'Result'First = 1 and To_String'Result'Length <= Max_Text;

   private
      type Bounded_String is record
         Data : String (1 .. Max_Text) := [others => ' '];
         Last : Natural range 0 .. Max_Text := 0;
      end record;
   end Texts;

   type Error_Kind is (Invalid_Input, Unsupported, No_Value, No_Convergence);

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

   --  SPARK_Mode is Off: this unit holds float constants and float records.
   generic
      type Real is digits <>;
   package Numeric with SPARK_Mode => Off is

      --  A constant that Rust builds from an f64 is built from a Long_Float.
      C64_Theta_Q_Max : constant Long_Float := 0.6;

      --  The largest |q| of the theta functions (design point C9).
      Theta_Q_Max : constant Real := Real (C64_Theta_Q_Max);

      type Complex is record
         Re : Real;
         Im : Real;
      end record;

      --  The result of the reduction of tau: the point and the matrix.
      type Reduced is record
         Tau      : Complex;
         A, B     : Long_Long_Integer;
         C, D     : Long_Long_Integer;
         Eta_Root : Natural range 0 .. 23;
      end record;

   end Numeric;

end Ricemath_Elliptic_Modular;
