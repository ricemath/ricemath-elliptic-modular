--  Test code: the reader of the .tsv files of tests/fixtures/. The rules are
--  those of tests/common/mod.rs: a line that starts with '#' is skipped, the
--  first other line holds the column names, and a row has one field for each
--  column. A number is nan, inf, -inf or decimal text; '-' is no value.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader is

   --  The message of Bad_Fixture names the file and the line.
   Bad_Fixture : exception;

   package String_Vectors is new
     Ada.Containers.Indefinite_Vectors (Natural, String);

   package Row_Vectors is new
     Ada.Containers.Vectors
       (Natural,
        String_Vectors.Vector,
        String_Vectors."=");

   type Table is record
      Columns : String_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
   end record;

   function Split (Line : String) return String_Vectors.Vector;

   function Read (Path : String) return Table;

   --  The index of a column (Bad_Fixture when it is missing).
   function Column (T : Table; Name : String) return Natural;

   --  The text of a number field (nan, inf and -inf as Long_Float values).
   function Num (Field : String) return Long_Float;

   function Is_None (Field : String) return Boolean
   is (Field = "-");

end Fixture_Reader;
