with Ada.Containers.Indefinite_Vectors;

--  Test support uses dynamic storage for the oracle tables.
package Fixtures with SPARK_Mode => Off is
   package Fields is new Ada.Containers.Indefinite_Vectors (Positive, String);
   type Row is record
      Values : Fields.Vector;
      Line : Positive;
   end record;
   package Rows is new Ada.Containers.Indefinite_Vectors (Positive, Row);
   type Table is record
      Columns : Fields.Vector;
      Data : Rows.Vector;
   end record;
   Format_Error : exception;
   function Read (Path : String) return Table;
   function Column (Item : Table; Name : String) return Positive;
   function Number (Field : String) return Long_Float;
end Fixtures;
