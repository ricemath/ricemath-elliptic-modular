with Ada.Directories;
with Ada.Characters.Handling;
with Ada.Strings.Fixed;
with Ada.Strings.Unbounded;
with Ada.Text_IO;
with AUnit.Assertions;
with Quick_Start;

package body Document_Tests is
   use Ada.Text_IO;
   use Ada.Strings.Fixed;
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

   --  Given the page, when the example runs, then code and output match.
   procedure Check_Block (Page, Marker, Path : String) is
      First                  : constant Natural :=
        Index (Page, Marker & ASCII.LF);
      File                   : File_Type;
      Pos, Stop, Line_Number : Natural := 1;
   begin
      Assert (First > 0, "docs/ada.md: missing " & Marker);
      Pos := First + Marker'Length + 1;
      for I in Page'First .. Pos - 1 loop
         if Page (I) = ASCII.LF then
            Line_Number := Line_Number + 1;
         end if;
      end loop;
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         Stop := Index (Page, String'(1 => ASCII.LF), Pos);
         Assert (Stop > 0, "docs/ada.md: truncated block");
         Assert
           (Get_Line (File) = Page (Pos .. Stop - 1),
            "docs/ada.md:"
            & Natural'Image (Line_Number)
            & ": differs from "
            & Path);
         Pos := Stop + 1;
         Line_Number := Line_Number + 1;
      end loop;
      Close (File);
      Assert (Page (Pos .. Pos + 2) = "```", "docs/ada.md: extra block line");
   end Check_Block;

   procedure Check_Spec (Path, Page : String) is
      File       : File_Type;
      Base       : constant String := Ada.Directories.Simple_Name (Path);
      Prefix     : String := Base (Base'First .. Base'Last - 4);
      Dash       : constant Natural := Index (Prefix, "-");
      Lower_Page : constant String := Ada.Characters.Handling.To_Lower (Page);
   begin
      if Dash > 0 then
         Prefix (Dash) := '.';
      end if;
      Open (File, In_File, Path);
      while not End_Of_File (File) loop
         declare
            Line             : constant String := Get_Line (File);
            Start            : constant Natural := Index (Line, "function ");
            Last, Head, Stop : Natural;
         begin
            exit when Line = "private";
            if Start > 0 and then Index (Line, "--") = 0 then
               Last := Start + 9;
               while Last <= Line'Last
                 and then Line (Last) /= ' '
                 and then Line (Last) /= '('
               loop
                  Last := Last + 1;
               end loop;
               declare
                  Ident : constant String := Line (Start + 9 .. Last - 1);
               begin
                  Head :=
                    Index
                      (Lower_Page,
                       "### "
                       & Prefix
                       & "."
                       & (if Ident = "To_String" or Ident = "To_Bounded_String"
                          then "texts."
                          else "")
                       & Ada.Characters.Handling.To_Lower (Ident)
                       & ASCII.LF);
                  Assert (Head > 0, Path & ": undocumented " & Ident);
                  Stop := Index (Page, "### ", Head + 1);
                  if Stop = 0 then
                     Stop := Page'Last + 1;
                  end if;
                  declare
                     Section : constant String := Page (Head .. Stop - 1);
                  begin
                     Assert
                       (Index (Section, "**Call:**") > 0
                        and then Index (Section, "**Example:**") > 0
                        and then (Index (Section, "**Inputs:**") > 0
                                  or else Index
                                            (Section,
                                             "**Units, limits, result and errors:**")
                                          > 0)
                        and then Index (Section, "errors")
                                 + Index (Section, "**Errors:**")
                                 > 0,
                        Path & ": incomplete section for " & Ident);
                  end;
               end;
            end if;
         end;
      end loop;
      Close (File);
   end Check_Spec;

   --  Given the public specs, when checked, then each function has a section.
   procedure Check_API (Page : String) is
      Search     : Ada.Directories.Search_Type;
      Entry_Item : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, "ada/src", "*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Item);
         --  The Uncertain package has its own page section; its overloads
         --  share the names of the plain functions.
         if Ada.Directories.Simple_Name (Entry_Item)
           /= "ricemath_elliptic_modular-uncertain.ads"
         then
            Check_Spec (Ada.Directories.Full_Name (Entry_Item), Page);
         end if;
      end loop;
      Ada.Directories.End_Search (Search);
   end Check_API;

   --  Given Alire metadata, when checked, then all index fields are present.
   procedure Check_Alire is
      Text  : constant String := Read_All ("ada/alire.toml");
      procedure Has (Value : String) is
      begin
         Assert (Index (Text, Value) > 0, "ada/alire.toml: missing " & Value);
      end Has;
      First : constant Natural := Index (Text, "description = """);
      Last  : Natural;
   begin
      Assert (First > 0, "ada/alire.toml: missing description");
      Last := Index (Text, """", First + 15);
      Assert
        (Last > First + 15 and then Last - First - 15 <= 72,
         "ada/alire.toml: description must have 1..72 characters");
      Assert
        (Index (Text (First .. Last), String'(1 => ASCII.LF)) = 0,
         "ada/alire.toml: description must be one line");
      Has ("long-description = """"""");
      Has ("website = ""https://ricemath.com/elliptic""");
      Has ("authors = [""Kevin J. Rice""]");
      Has ("maintainers = [""Kevin J. Rice <info@ricemath.com>""]");
      Has ("maintainers-logins = [""justanyone""]");
      Has ("licenses = ""MIT OR Apache-2.0""");
      Has ("tags = [""math""");
   end Check_Alire;

   overriding
   procedure Run_Test (T : in out Test_Case) is
      pragma Unreferenced (T);
      Page   : constant String := Read_All ("docs/ada.md");
      Output : File_Type;
   begin
      Check_API (Page);
      Check_Alire;
      Check_Block (Page, "```ada", "ada/examples/quick_start.adb");
      Create (Output, Out_File, "target/ada/example-output.txt");
      Set_Output (Output);
      begin
         Quick_Start;
      exception
         when others =>
            Set_Output (Standard_Output);
            Close (Output);
            raise;
      end;
      Set_Output (Standard_Output);
      Close (Output);
      Check_Block (Page, "```text", "target/ada/example-output.txt");
   end Run_Test;

   overriding
   function Name (T : Test_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ada documentation and example");
   end Name;
end Document_Tests;
