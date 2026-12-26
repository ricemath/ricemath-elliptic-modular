with Interfaces.C;
with System;

package body Ricemath_Elliptic_Modular.Uncertain
  with SPARK_Mode => Off
is
   use type Interfaces.C.int;

   type Chars is array (Positive) of Character with Convention => C;
   type Chars_Access is access all Chars with Convention => C;

   function Note_Text (Note : Interfaces.C.int) return Chars_Access
   with Import, Convention => C, External_Name => "rm_elliptic_note_text";

   type Real_Array is array (Positive range <>) of aliased Long_Float
   with Convention => C;
   type Int_Array is array (Positive range <>) of aliased Interfaces.C.int
   with Convention => C;

   function C_Ellipk
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellipk_propagate";
   function C_Ellipe
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellipe_propagate";
   function C_Ellipf
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellipf_propagate";
   function C_Ellipe_Incomplete
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellipe_incomplete_propagate";
   function C_Ellippi
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellippi_propagate";
   function C_Ellippi_Incomplete
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_ellippi_incomplete_propagate";
   function C_Carlson_RF
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_carlson_rf_propagate";
   function C_Carlson_RD
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_carlson_rd_propagate";
   function C_Carlson_RC
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_carlson_rc_propagate";
   function C_Carlson_RJ
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_carlson_rj_propagate";
   function C_Carlson_RG
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_carlson_rg_propagate";
   function C_Nome
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with Import, Convention => C, External_Name => "rm_elliptic_nome_propagate";
   function C_Parameter_From_Nome
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_parameter_from_nome_propagate";
   function C_Jacobi_Sn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_sn_propagate";
   function C_Jacobi_Cn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_cn_propagate";
   function C_Jacobi_Dn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_dn_propagate";
   function C_Jacobi_Am
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_am_propagate";
   function C_Jacobi_Epsilon
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_epsilon_propagate";
   function C_Jacobi_Zeta
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_zeta_propagate";
   function C_Jacobi_Sn_Any_M
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_sn_any_m_propagate";
   function C_Jacobi_Cn_Any_M
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_cn_any_m_propagate";
   function C_Jacobi_Dn_Any_M
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_dn_any_m_propagate";
   function C_Jacobi_Arcsn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_arcsn_propagate";
   function C_Jacobi_Arccn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_arccn_propagate";
   function C_Jacobi_Arcdn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_arcdn_propagate";
   function C_Jacobi_Sn_Cn_Dn
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_sn_cn_dn_propagate";
   function C_Jacobi_Sn_Cn_Dn_Any_M
     (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
        System.Address) return Interfaces.C.int
   with
     Import,
     Convention    => C,
     External_Name => "rm_elliptic_jacobi_sn_cn_dn_any_m_propagate";

   type Prop_Access is
     access function
       (Vals, Sds, Corr, Out_Val, Out_Sd, Out_Note, Out_Grad, Detail :
          System.Address) return Interfaces.C.int
   with Convention => C;

   type Output_Array is array (Positive range <>) of Output;

   procedure Run
     (F    : Prop_Access;
      Vals : Real_Array;
      Sds  : Real_Array;
      Corr : Matrix;
      Outs : out Output_Array);

   procedure Run
     (F    : Prop_Access;
      Vals : Real_Array;
      Sds  : Real_Array;
      Corr : Matrix;
      Outs : out Output_Array)
   is
      N    : constant Natural := Vals'Length;
      Cm   : Real_Array (1 .. N * N) := [others => 0.0];
      Ov   : Real_Array (1 .. 3) := [others => 0.0];
      Os   : Real_Array (1 .. 3) := [others => 0.0];
      Og   : Real_Array (1 .. 12) := [others => 0.0];
      On   : Int_Array (1 .. 3) := [others => 0];
      Code : Interfaces.C.int;
      Nout : constant Natural := Outs'Length;
      Cptr : System.Address := System.Null_Address;
   begin
      if Corr'Length (1) > 0 then
         if Corr'Length (1) /= N or else Corr'Length (2) /= N then
            for K in Outs'Range loop
               Outs (K) := (Code => 9, others => <>);
            end loop;
            return;
         end if;
         for R in 1 .. N loop
            for C in 1 .. N loop
               Cm ((R - 1) * N + C) :=
                 Corr (Corr'First (1) + R - 1, Corr'First (2) + C - 1);
            end loop;
         end loop;
         Cptr := Cm'Address;
      end if;
      Code :=
        F
          (Vals'Address,
           Sds'Address,
           Cptr,
           Ov'Address,
           Os'Address,
           On'Address,
           Og'Address,
           System.Null_Address);
      for K in 1 .. Nout loop
         Outs (Outs'First + K - 1) := (Code => Integer (Code), others => <>);
         if Code = 0 then
            Outs (Outs'First + K - 1) :=
              (Code      => 0,
               Kind_Note => Integer (On (K)),
               Val       => Ov (K),
               SD        => Os (K),
               Grad      => [others => 0.0]);
            for J in 1 .. N loop
               Outs (Outs'First + K - 1).Grad (J) := Og ((K - 1) * N + J);
            end loop;
         end if;
      end loop;
   end Run;

   function Status (O : Output) return Integer
   is (O.Code);
   function Note (O : Output) return Integer
   is (O.Kind_Note);
   function Gradient (O : Output) return Gradient_Array
   is (O.Grad);

   function Available (O : Output) return Boolean
   is (O.Code = 0 and then O.Kind_Note mod 256 /= Note_Unavailable);

   function Value (O : Output) return Long_Float is
   begin
      if not Available (O) then
         raise Unavailable;
      end if;
      return O.Val;
   end Value;

   function Std_Dev (O : Output) return Long_Float is
   begin
      if not Available (O) then
         raise Unavailable;
      end if;
      return O.SD;
   end Std_Dev;

   function Image (Note : Integer) return String is
      P : constant Chars_Access := Note_Text (Interfaces.C.int (Note));
      N : Natural := 0;
   begin
      if P = null then
         return "";
      end if;
      while P (N + 1) /= Character'Val (0) loop
         N := N + 1;
      end loop;
      return String (P (1 .. N));
   end Image;

   function Image (O : Output) return String
   is (if O.Code /= 0 then "error" else Image (O.Kind_Note));

   function Triple (R : Output_Array) return Triple_Output;

   function Triple (R : Output_Array) return Triple_Output
   is ((Sn => R (1), Cn => R (2), Dn => R (3)));

   function Ellipk
     (M : Measured; Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run (C_Ellipk'Access, [M.Value], [M.Std_Dev], Corr, R);
      return R (1);
   end Ellipk;

   function Ellipe
     (M : Measured; Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run (C_Ellipe'Access, [M.Value], [M.Std_Dev], Corr, R);
      return R (1);
   end Ellipe;

   function Ellipf
     (Phi : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Ellipf'Access,
         [Phi.Value, M.Value],
         [Phi.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Ellipf;

   function Ellipe_Incomplete
     (Phi : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Ellipe_Incomplete'Access,
         [Phi.Value, M.Value],
         [Phi.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Ellipe_Incomplete;

   function Ellippi
     (N : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Ellippi'Access,
         [N.Value, M.Value],
         [N.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Ellippi;

   function Ellippi_Incomplete
     (N    : Measured;
      Phi  : Measured;
      M    : Measured;
      Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Ellippi_Incomplete'Access,
         [N.Value, Phi.Value, M.Value],
         [N.Std_Dev, Phi.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Ellippi_Incomplete;

   function Carlson_RF
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Carlson_RF'Access,
         [X.Value, Y.Value, Z.Value],
         [X.Std_Dev, Y.Std_Dev, Z.Std_Dev],
         Corr,
         R);
      return R (1);
   end Carlson_RF;

   function Carlson_RD
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Carlson_RD'Access,
         [X.Value, Y.Value, Z.Value],
         [X.Std_Dev, Y.Std_Dev, Z.Std_Dev],
         Corr,
         R);
      return R (1);
   end Carlson_RD;

   function Carlson_RC
     (X : Measured; Y : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Carlson_RC'Access,
         [X.Value, Y.Value],
         [X.Std_Dev, Y.Std_Dev],
         Corr,
         R);
      return R (1);
   end Carlson_RC;

   function Carlson_RJ
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      P    : Measured;
      Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Carlson_RJ'Access,
         [X.Value, Y.Value, Z.Value, P.Value],
         [X.Std_Dev, Y.Std_Dev, Z.Std_Dev, P.Std_Dev],
         Corr,
         R);
      return R (1);
   end Carlson_RJ;

   function Carlson_RG
     (X    : Measured;
      Y    : Measured;
      Z    : Measured;
      Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Carlson_RG'Access,
         [X.Value, Y.Value, Z.Value],
         [X.Std_Dev, Y.Std_Dev, Z.Std_Dev],
         Corr,
         R);
      return R (1);
   end Carlson_RG;

   function Nome (M : Measured; Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run (C_Nome'Access, [M.Value], [M.Std_Dev], Corr, R);
      return R (1);
   end Nome;

   function Parameter_From_Nome
     (Q : Measured; Corr : Matrix := No_Correlation) return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run (C_Parameter_From_Nome'Access, [Q.Value], [Q.Std_Dev], Corr, R);
      return R (1);
   end Parameter_From_Nome;

   function Jacobi_Sn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Sn'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Sn;

   function Jacobi_Cn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Cn'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Cn;

   function Jacobi_Dn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Dn'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Dn;

   function Jacobi_Am
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Am'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Am;

   function Jacobi_Epsilon
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Epsilon'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Epsilon;

   function Jacobi_Zeta
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Zeta'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Zeta;

   function Jacobi_Sn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Sn_Any_M'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Sn_Any_M;

   function Jacobi_Cn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Cn_Any_M'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Cn_Any_M;

   function Jacobi_Dn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Dn_Any_M'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Dn_Any_M;

   function Jacobi_Arcsn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Arcsn'Access,
         [X.Value, M.Value],
         [X.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Arcsn;

   function Jacobi_Arccn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Arccn'Access,
         [X.Value, M.Value],
         [X.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Arccn;

   function Jacobi_Arcdn
     (X : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Output
   is
      R : Output_Array (1 .. 1);
   begin
      Run
        (C_Jacobi_Arcdn'Access,
         [X.Value, M.Value],
         [X.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return R (1);
   end Jacobi_Arcdn;

   function Jacobi_Sn_Cn_Dn
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Triple_Output
   is
      R : Output_Array (1 .. 3);
   begin
      Run
        (C_Jacobi_Sn_Cn_Dn'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return Triple (R);
   end Jacobi_Sn_Cn_Dn;

   function Jacobi_Sn_Cn_Dn_Any_M
     (U : Measured; M : Measured; Corr : Matrix := No_Correlation)
      return Triple_Output
   is
      R : Output_Array (1 .. 3);
   begin
      Run
        (C_Jacobi_Sn_Cn_Dn_Any_M'Access,
         [U.Value, M.Value],
         [U.Std_Dev, M.Std_Dev],
         Corr,
         R);
      return Triple (R);
   end Jacobi_Sn_Cn_Dn_Any_M;

end Ricemath_Elliptic_Modular.Uncertain;
