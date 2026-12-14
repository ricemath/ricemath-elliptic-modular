with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
with Ricemath_Elliptic_Modular;

--  Test support uses dynamic storage for the oracle tables.

package Fixtures
  with SPARK_Mode => Off
is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Values : Fields.Vector;
      Line   : Positive;
   end record;
   package Rows is new Ada.Containers.Indefinite_Vectors (Positive, Row);
   type Table is record
      Columns : Fields.Vector;
      Data    : Rows.Vector;
   end record;
   Format_Error : exception;
   function Read (Path : String) return Table;
   function Column (Item : Table; Name : String) return Positive;
   function Number (Field : String) return Long_Float;
   type Optional_Number (Present : Boolean := False) is record
      case Present is
         when True =>
            Value : Long_Float;

         when False =>
            null;
      end case;
   end record;
   function Optional (Field : String) return Optional_Number;
   package Values is new Ada.Containers.Vectors (Positive, Long_Float);
   function Numbers
     (Field : String; Separator : Character) return Values.Vector;
   --  Route O and route X bounds, computed in the Rust replay order.
   function Within
     (Actual, Oracle, Scale, K, Epsilon : Long_Float;
      Route_X                           : Optional_Number :=
        (Present => False)) return Boolean;
   type Outcome (Success : Boolean := True) is record
      case Success is
         when True =>
            Re, Im : Long_Float := 0.0;

         when False =>
            Fault : Ricemath_Elliptic_Modular.Error;
      end case;
   end record;
   procedure Replay
     (Item          : Table;
      Function_Name : String;
      Epsilon       : Long_Float;
      Evaluate      : access function (Input : Row) return Outcome);
end Fixtures;
