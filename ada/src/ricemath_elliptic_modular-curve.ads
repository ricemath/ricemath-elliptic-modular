--  Elliptic curves y**2 = x**3 + A*x + B: exact invariants over the
--  rationals, the group law over a prime field, point counts, Frobenius
--  traces and L-series sums. The code is not constant time: do not use it for
--  cryptography. The real values are Long_Float (the Rust f64).

package Ricemath_Elliptic_Modular.Curve
  with SPARK_Mode => Off  --  128-bit overflow checks and float functions.
is

   type U64 is mod 2 ** 64;
   type I64 is range -2 ** 63 .. 2 ** 63 - 1;
   type I128 is range -2 ** 127 .. 2 ** 127 - 1;

   type U64_Array is array (Natural range <>) of U64;
   type I64_Array is array (Natural range <>) of I64;
   type Boolean_Array is array (Natural range <>) of Boolean;

   --  The result of a call: a value, or an Error.
   type Status (Success : Boolean := False) is record
      case Success is
         when True =>
            null;

         when False =>
            Err : Error;
      end case;
   end record;

   type U64_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : U64;

         when False =>
            Err : Error;
      end case;
   end record;

   type I64_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : I64;

         when False =>
            Err : Error;
      end case;
   end record;

   type Real_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Long_Float;

         when False =>
            Err : Error;
      end case;
   end record;

   --  A reduced fraction with a positive denominator.
   type Fraction_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Numerator, Denominator : I128;

         when False =>
            Err : Error;
      end case;
   end record;

   --  The partial sum, and a bound of the rest (infinite when none is known).
   type L_Value is record
      Value      : Long_Float;
      Tail_Bound : Long_Float;
   end record;

   type L_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : L_Value;

         when False =>
            Err : Error;
      end case;
   end record;

   --  The curve over the rationals with integer A and B. Sum = 4 A^3 + 27 B^2.
   type Curve is record
      A, B : I64;
      Sum  : I128;
   end record;

   type Curve_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Curve;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Errors: Invalid_Input "a, b" when 4 A^3 + 27 B^2 = 0; No_Value when a
   --  product does not fit in 128 bits.
   function New_Curve (A, B : I64) return Curve_Result;

   --  -16 (4 A^3 + 27 B^2), exact.
   function Discriminant (C : Curve) return I128;

   --  1728 * 4 A^3 / (4 A^3 + 27 B^2), reduced. No_Value when 6912 A^3 does
   --  not fit in 128 bits.
   function J_Invariant_Fraction (C : Curve) return Fraction_Result;

   function J_Invariant (C : Curve) return Real_Result;

   --  A point of a curve over F_p; at infinity X = Y = 0.
   type Point is record
      Infinite : Boolean := True;
      X, Y     : U64 := 0;
   end record;

   Point_At_Infinity : constant Point := (True, 0, 0);

   --  The curve over F_p for a prime 5 <= P < 2**62.
   type Curve_Fp is record
      A, B, P : U64;
   end record;

   type Curve_Fp_Result (Success : Boolean := False) is record
      case Success is
         when True =>
            Value : Curve_Fp;

         when False =>
            Err : Error;
      end case;
   end record;

   --  Miller and Rabin with 12 fixed bases; exact for every U64.
   function Is_Prime (N : U64) return Boolean;

   --  Errors: Invalid_Input when P is outside 5 .. 2**62-1, P is not prime, or
   --  4 A^3 + 27 B^2 is 0 modulo P.
   function New_Curve_Fp (A, B : I64; P : U64) return Curve_Fp_Result;

   function Modulus (C : Curve_Fp) return U64;

   --  Coordinates must be below P.
   function Is_On_Curve (C : Curve_Fp; Pt : Point) return Boolean;

   function Neg (C : Curve_Fp; Pt : Point) return Point;

   --  Chord and tangent. The points must be on the curve (not checked).
   function Add (C : Curve_Fp; P1, P2 : Point) return Point;

   function Double (C : Curve_Fp; Pt : Point) return Point;

   --  K * Pt by double and add; K = 0 gives infinity.
   function Scalar_Mul (C : Curve_Fp; Pt : Point; K : U64) return Point;

   --  The length of the work array that Point_Count_BSGS needs.
   function Point_Count_Work_Len (P : U64) return Natural;

   --  P + 1 plus the sum of the Legendre symbols; about P log P steps.
   function Point_Count_Legendre (C : Curve_Fp) return U64;

   --  Point_Count_Legendre for P <= 4096, else Point_Count_BSGS.
   function Point_Count
     (C : Curve_Fp; Work : in out U64_Array) return U64_Result;

   --  Baby steps and giant steps with a fixed seed; P >= 101. Errors:
   --  Invalid_Input "work" when Work is too short; No_Convergence when 200
   --  points leave more than one candidate.
   function Point_Count_BSGS
     (C : Curve_Fp; Work : in out U64_Array) return U64_Result;

   --  a_p = P + 1 - Count. Invalid_Input when P < 2 or P >= 2**62 or
   --  |a_p| > 2 sqrt P.
   function Frobenius_Trace (P, Count : U64) return I64_Result;

   --  arccos (A_P / (2 sqrt P)) in radians. Invalid_Input when P < 2 or
   --  |A_P| > 2 sqrt P.
   function Sato_Tate_Angle (A_P : I64; P : U64) return Real_Result;

   --  1 / (1 - A_P P**-S + P**(1-2S)); the last term is left out when Good is
   --  False. Invalid_Input: P < 2, S not finite, Hasse fails at a good prime.
   --  No_Value when the result is not finite.
   function Euler_Factor
     (A_P : I64; P : U64; Good : Boolean; S : Long_Float) return Real_Result;

   --  Index I of each array is the integer N = I + 1 (the arrays start at 1).
   --  Out has the length of Ap and Bad. Invalid_Input when the lengths differ
   --  or an a_p is out of range; No_Value on overflow.
   function L_Coefficients
     (Ap : I64_Array; Bad : Boolean_Array; Output : in out I64_Array)
      return Status;

   --  Sum of a_n n**-S for real S > 3/2 with a bound of the rest.
   function L_Series (Coeffs : I64_Array; S : Long_Float) return L_Result;

   --  L(E,1) = (1 + W) sum a_n / n exp (-2 pi n / sqrt N). Root_Number is 1
   --  or -1; 1 <= Conductor <= 2**53.
   function L_Value_At_1
     (Coeffs : I64_Array; Conductor : U64; Root_Number : Integer)
      return L_Result;

end Ricemath_Elliptic_Modular.Curve;
