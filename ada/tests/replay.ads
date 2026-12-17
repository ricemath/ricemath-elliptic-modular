--  Test code: the replay helper. The comparison rules are those of
--  tests/common/mod.rs. An error row needs the error of its kind and input
--  name. Route O: |y - o| <= k * eps * scale, with the modulus for a complex
--  value. Route X (when x is not '-'): |y - x| <= bound + |x - o|. A NaN
--  fails every bound.

with Fixture_Reader;
with Ricemath_Elliptic_Modular;

package Replay is

   Replay_Failed : exception;

   type Report is record
      Rows       : Natural := 0;
      Error_Rows : Natural := 0;
      X_Rows     : Natural := 0;
      Worst      : Long_Float := 0.0;
   end record;

   --  The checks of one row. Failures gets a text for each failed check.
   procedure Check_Row
     (Where    : String;
      T        : Fixture_Reader.Table;
      Row      : Fixture_Reader.String_Vectors.Vector;
      Eps      : Long_Float;
      Failed   : Boolean;
      Err      : Ricemath_Elliptic_Modular.Error;
      Re, Im   : Long_Float;
      Rep      : in out Report;
      Failures : in out Fixture_Reader.String_Vectors.Vector);

   --  Replays each row of the function Name of a values file.
   generic
      type Real is digits <>;
      with
        procedure F
          (A, B  : Real;
           Value : out Real;
           Failed : out Boolean;
           Err    : out Ricemath_Elliptic_Modular.Error);
   function Replay_Real
     (T : Fixture_Reader.Table; Name : String; Eps : Long_Float)
      return Report;

end Replay;
