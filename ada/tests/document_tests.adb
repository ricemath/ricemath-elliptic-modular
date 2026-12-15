with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;

package body Document_Tests is
   use Ada.Text_IO;
   use Ada.Strings.Unbounded;
   use AUnit.Assertions;

   function Read_All (Path : String) return String is
      File : File_Type;
      Text : Unbounded_String;
   begin
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Append (Text, Get_Line (File) & ASCII.LF);
      end loop;
      Close (File);
      return To_String (Text);
   end Read_All;

   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Page : constant String := Read_All ("docs/ada.md");
   begin
      Assert (Page'Length > 0, "Ada user page is empty");
   end Run_Test;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada documentation and example");
   end Name;
end Document_Tests;
