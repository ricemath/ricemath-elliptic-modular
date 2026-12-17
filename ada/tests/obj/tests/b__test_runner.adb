pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_runner.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_runner.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E062 : Short_Integer; pragma Import (Ada, E062, "system__os_lib_E");
   E018 : Short_Integer; pragma Import (Ada, E018, "ada__exceptions_E");
   E014 : Short_Integer; pragma Import (Ada, E014, "system__soft_links_E");
   E012 : Short_Integer; pragma Import (Ada, E012, "system__exception_table_E");
   E037 : Short_Integer; pragma Import (Ada, E037, "ada__containers_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__io_exceptions_E");
   E027 : Short_Integer; pragma Import (Ada, E027, "ada__numerics_E");
   E009 : Short_Integer; pragma Import (Ada, E009, "ada__strings_E");
   E096 : Short_Integer; pragma Import (Ada, E096, "ada__strings__maps_E");
   E099 : Short_Integer; pragma Import (Ada, E099, "ada__strings__maps__constants_E");
   E042 : Short_Integer; pragma Import (Ada, E042, "interfaces__c_E");
   E021 : Short_Integer; pragma Import (Ada, E021, "system__exceptions_E");
   E073 : Short_Integer; pragma Import (Ada, E073, "system__object_reader_E");
   E049 : Short_Integer; pragma Import (Ada, E049, "system__dwarf_lines_E");
   E092 : Short_Integer; pragma Import (Ada, E092, "system__soft_links__initialize_E");
   E036 : Short_Integer; pragma Import (Ada, E036, "system__traceback__symbolic_E");
   E238 : Short_Integer; pragma Import (Ada, E238, "ada__assertions_E");
   E114 : Short_Integer; pragma Import (Ada, E114, "ada__strings__utf_encoding_E");
   E122 : Short_Integer; pragma Import (Ada, E122, "ada__tags_E");
   E112 : Short_Integer; pragma Import (Ada, E112, "ada__strings__text_buffers_E");
   E195 : Short_Integer; pragma Import (Ada, E195, "gnat_E");
   E130 : Short_Integer; pragma Import (Ada, E130, "ada__streams_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "system__file_control_block_E");
   E141 : Short_Integer; pragma Import (Ada, E141, "system__finalization_root_E");
   E139 : Short_Integer; pragma Import (Ada, E139, "ada__finalization_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "system__file_io_E");
   E190 : Short_Integer; pragma Import (Ada, E190, "system__storage_pools_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__finalization_masters_E");
   E240 : Short_Integer; pragma Import (Ada, E240, "system__storage_pools__subpools_E");
   E262 : Short_Integer; pragma Import (Ada, E262, "ada__strings__unbounded_E");
   E163 : Short_Integer; pragma Import (Ada, E163, "ada__calendar_E");
   E128 : Short_Integer; pragma Import (Ada, E128, "ada__text_io_E");
   E192 : Short_Integer; pragma Import (Ada, E192, "system__pool_global_E");
   E269 : Short_Integer; pragma Import (Ada, E269, "system__regexp_E");
   E256 : Short_Integer; pragma Import (Ada, E256, "ada__directories_E");
   E144 : Short_Integer; pragma Import (Ada, E144, "aunit_E");
   E146 : Short_Integer; pragma Import (Ada, E146, "aunit__memory_E");
   E153 : Short_Integer; pragma Import (Ada, E153, "aunit__memory__utils_E");
   E150 : Short_Integer; pragma Import (Ada, E150, "ada_containers__aunit_lists_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "aunit__tests_E");
   E157 : Short_Integer; pragma Import (Ada, E157, "aunit__time_measure_E");
   E155 : Short_Integer; pragma Import (Ada, E155, "aunit__test_results_E");
   E148 : Short_Integer; pragma Import (Ada, E148, "aunit__assertions_E");
   E201 : Short_Integer; pragma Import (Ada, E201, "aunit__test_filters_E");
   E203 : Short_Integer; pragma Import (Ada, E203, "aunit__simple_test_cases_E");
   E198 : Short_Integer; pragma Import (Ada, E198, "aunit__reporter_E");
   E214 : Short_Integer; pragma Import (Ada, E214, "aunit__reporter__text_E");
   E222 : Short_Integer; pragma Import (Ada, E222, "aunit__test_suites_E");
   E220 : Short_Integer; pragma Import (Ada, E220, "aunit__run_E");
   E226 : Short_Integer; pragma Import (Ada, E226, "fixture_reader_E");
   E248 : Short_Integer; pragma Import (Ada, E248, "ricemath_elliptic_modular_E");
   E246 : Short_Integer; pragma Import (Ada, E246, "replay_E");
   E252 : Short_Integer; pragma Import (Ada, E252, "ricemath_elliptic_modular__float_ops_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "extra_tests_E");
   E250 : Short_Integer; pragma Import (Ada, E250, "ricemath_elliptic_modular__complete_E");
   E224 : Short_Integer; pragma Import (Ada, E224, "complete_tests_E");
   E277 : Short_Integer; pragma Import (Ada, E277, "ricemath_elliptic_modular__complex_ops_E");
   E273 : Short_Integer; pragma Import (Ada, E273, "ricemath_elliptic_modular__jacobi_E");
   E271 : Short_Integer; pragma Import (Ada, E271, "jacobi_tests_E");
   E283 : Short_Integer; pragma Import (Ada, E283, "ricemath_elliptic_modular__jacobi_complex_E");
   E281 : Short_Integer; pragma Import (Ada, E281, "ricemath_elliptic_modular__modular_group_E");
   E279 : Short_Integer; pragma Import (Ada, E279, "ricemath_elliptic_modular__eta_E");
   E275 : Short_Integer; pragma Import (Ada, E275, "modular_tests_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "ricemath_elliptic_modular__nome_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_elliptic_modular__theta_E");
   E285 : Short_Integer; pragma Import (Ada, E285, "nome_theta_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E254 := E254 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "extra_tests__finalize_spec");
      begin
         F1;
      end;
      E226 := E226 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "fixture_reader__finalize_spec");
      begin
         F2;
      end;
      E222 := E222 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "aunit__test_suites__finalize_spec");
      begin
         F3;
      end;
      E214 := E214 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "aunit__reporter__text__finalize_spec");
      begin
         F4;
      end;
      E201 := E201 - 1;
      E203 := E203 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "aunit__simple_test_cases__finalize_spec");
      begin
         F5;
      end;
      declare
         procedure F6;
         pragma Import (Ada, F6, "aunit__test_filters__finalize_spec");
      begin
         F6;
      end;
      E148 := E148 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__assertions__finalize_spec");
      begin
         F7;
      end;
      E155 := E155 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_results__finalize_spec");
      begin
         F8;
      end;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__tests__finalize_spec");
      begin
         E186 := E186 - 1;
         F9;
      end;
      declare
         procedure F10;
         pragma Import (Ada, F10, "ada__directories__finalize_body");
      begin
         E256 := E256 - 1;
         F10;
      end;
      declare
         procedure F11;
         pragma Import (Ada, F11, "ada__directories__finalize_spec");
      begin
         F11;
      end;
      E269 := E269 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "system__regexp__finalize_spec");
      begin
         F12;
      end;
      E192 := E192 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "system__pool_global__finalize_spec");
      begin
         F13;
      end;
      E128 := E128 - 1;
      declare
         procedure F14;
         pragma Import (Ada, F14, "ada__text_io__finalize_spec");
      begin
         F14;
      end;
      E262 := E262 - 1;
      declare
         procedure F15;
         pragma Import (Ada, F15, "ada__strings__unbounded__finalize_spec");
      begin
         F15;
      end;
      E240 := E240 - 1;
      declare
         procedure F16;
         pragma Import (Ada, F16, "system__storage_pools__subpools__finalize_spec");
      begin
         F16;
      end;
      E188 := E188 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "system__finalization_masters__finalize_spec");
      begin
         F17;
      end;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__file_io__finalize_body");
      begin
         E138 := E138 - 1;
         F18;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E012 := E012 + 1;
      Ada.Containers'Elab_Spec;
      E037 := E037 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E057 := E057 + 1;
      Ada.Numerics'Elab_Spec;
      E027 := E027 + 1;
      Ada.Strings'Elab_Spec;
      E009 := E009 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E096 := E096 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E099 := E099 + 1;
      Interfaces.C'Elab_Spec;
      E042 := E042 + 1;
      System.Exceptions'Elab_Spec;
      E021 := E021 + 1;
      System.Object_Reader'Elab_Spec;
      E073 := E073 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E049 := E049 + 1;
      System.Os_Lib'Elab_Body;
      E062 := E062 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E092 := E092 + 1;
      E014 := E014 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E036 := E036 + 1;
      E018 := E018 + 1;
      Ada.Assertions'Elab_Spec;
      E238 := E238 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E114 := E114 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E122 := E122 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E112 := E112 + 1;
      Gnat'Elab_Spec;
      E195 := E195 + 1;
      Ada.Streams'Elab_Spec;
      E130 := E130 + 1;
      System.File_Control_Block'Elab_Spec;
      E142 := E142 + 1;
      System.Finalization_Root'Elab_Spec;
      E141 := E141 + 1;
      Ada.Finalization'Elab_Spec;
      E139 := E139 + 1;
      System.File_Io'Elab_Body;
      E138 := E138 + 1;
      System.Storage_Pools'Elab_Spec;
      E190 := E190 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E188 := E188 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E240 := E240 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E262 := E262 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E163 := E163 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E128 := E128 + 1;
      System.Pool_Global'Elab_Spec;
      E192 := E192 + 1;
      System.Regexp'Elab_Spec;
      E269 := E269 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E256 := E256 + 1;
      E146 := E146 + 1;
      E144 := E144 + 1;
      E153 := E153 + 1;
      E150 := E150 + 1;
      Aunit.Tests'Elab_Spec;
      E186 := E186 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E157 := E157 + 1;
      Aunit.Test_Results'Elab_Spec;
      E155 := E155 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E148 := E148 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E203 := E203 + 1;
      E201 := E201 + 1;
      Aunit.Reporter'Elab_Spec;
      E198 := E198 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E214 := E214 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E222 := E222 + 1;
      E220 := E220 + 1;
      Fixture_Reader'Elab_Spec;
      E226 := E226 + 1;
      E248 := E248 + 1;
      Replay'Elab_Spec;
      E246 := E246 + 1;
      E252 := E252 + 1;
      Extra_Tests'Elab_Spec;
      Extra_Tests'Elab_Body;
      E254 := E254 + 1;
      E250 := E250 + 1;
      E224 := E224 + 1;
      E277 := E277 + 1;
      E273 := E273 + 1;
      E271 := E271 + 1;
      E283 := E283 + 1;
      E281 := E281 + 1;
      E279 := E279 + 1;
      E275 := E275 + 1;
      E287 := E287 + 1;
      E289 := E289 + 1;
      E285 := E285 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_runner");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-float_ops.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/extra_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-complete.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/complete_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-complex_ops.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-jacobi.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/jacobi_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-jacobi_complex.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-modular_group.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-eta.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/modular_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-nome.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/ricemath_elliptic_modular-theta.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/nome_theta_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/test_runner.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-129538-2cff9de6d01843f0831343cf90c5baac/demand-9c31b8dc93aa4a7c9c8085578411f455-20261215-012349/work/ada/obj/lib/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
