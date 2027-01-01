# Ada library

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)
This native Ada 2022 library calculates elliptic integrals and functions, theta functions and modular functions. Use them for ellipse lengths, large pendulum swings and lattice calculations. It uses Ada elementary functions.

## Install
Use GNAT with Ada 2022 support and GPRbuild. Make a copy of this repository first. The crate is not in the Alire index yet. In an Alire application, point Alire at the copy:
```sh
alr with ricemath_elliptic_modular --use=<path of the copy>/ada
alr build
```
Or build with the project file, from the root of the copy:
```sh
gprbuild -p -j2 -P ada/ricemath_elliptic_modular.gpr
```

Add `with "ada/ricemath_elliptic_modular.gpr";` to your application's GPR file. Adjust that path to the clone. Add the needed Ada child packages with `with`. To build and run the example from the clone (AUnit must be installed), use:
```sh
gprbuild -p -j2 -P ada/tests/tests.gpr
ada/tests/obj/tests/quick_start
```

## Types, units and errors
Each child package is generic over `type Real is digits <>`. Instantiate it with `Float`, `Long_Float` or your own floating type. For example: `package C is new Ricemath_Elliptic_Modular.Complete (Long_Float);`. The sections below use `C`, `N`, `J`, `JC`, `T`, `H`, `M` and `G` for instances of
`Complete`, `Nome`, `Jacobi`, `Jacobi_Complex`, `Theta`, `Eta`, `Modular` and
`Modular_Group`. Each child name starts with `Ricemath_Elliptic_Modular.`. `Complex` has `Re` and `Im` fields of type `Real`. Use the type from the
package instance you call. Separate instances have distinct complex types. `Result` has a `Success` discriminant. Read `Value` only when it is True. On failure, read `Err`. Triple results have `Sn`, `Cn` and `Dn` on success. `Reduce_Result.Value` has `Tau`, integer matrix entries `A`, `B`, `C`, `D` and `Eta_Root` (0 through 23). Its matrix has determinant 1. `Invalid_Input` means an input is outside its domain or is not finite. `Unsupported` means a valid input is beyond the implemented range. `No_Value` means a pole or a result that is not finite. `No_Convergence` means an iteration reached its limit. Use `Ricemath_Elliptic_Modular.Message (R.Err)` for the error text. Errors are values. Check `Success` before selecting a variant field. The parameter is `m = k²`. Parameters, nomes and tau have no unit. Jacobi arguments have no unit. Angles and theta arguments are in radians. Theta nomes use `q = exp(i pi tau)` with the principal fourth root. Modular series use `q = exp(2 pi i tau)`. Lattice periods are 1 and tau. Lattice units in the result refer to these periods. Real arithmetic uses Ada elementary functions. Last bits can depend on the compiler.

## Checked example
The program in [quick_start.adb](../ada/examples/quick_start.adb) prints six decimal places.
It checks each result and shows the error at K(1).
```ada
with Ada.Text_IO;
with Ricemath_Elliptic_Modular;
with Ricemath_Elliptic_Modular.Complete;
with Ricemath_Elliptic_Modular.Nome;
with Ricemath_Elliptic_Modular.Jacobi;
with Ricemath_Elliptic_Modular.Theta;
with Ricemath_Elliptic_Modular.Eta;
with Ricemath_Elliptic_Modular.Modular;

procedure Quick_Start is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Long_Float);
   package Nomes is new Ricemath_Elliptic_Modular.Nome (Long_Float);
   package Jacobi is new Ricemath_Elliptic_Modular.Jacobi (Long_Float);
   package Theta is new Ricemath_Elliptic_Modular.Theta (Long_Float);
   package Eta is new Ricemath_Elliptic_Modular.Eta (Long_Float);
   package Modular is new Ricemath_Elliptic_Modular.Modular (Long_Float);
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);

   procedure Show (Label : String; Value : Long_Float) is
   begin
      Ada.Text_IO.Put (Label & " = ");
      Numbers.Put (Value, Fore => 1, Aft => 6, Exp => 0);
      Ada.Text_IO.New_Line;
   end Show;

   K   : constant Integrals.Result := Integrals.Ellipk (0.5);
   E   : constant Integrals.Result := Integrals.Ellipe (0.5);
   Q   : constant Nomes.Result := Nomes.Nome (0.5);
   J   : constant Jacobi.Triple_Result := Jacobi.Jacobi_Sn_Cn_Dn (0.3, 0.5);
   T   : constant Theta.Result := Theta.Theta3 ((0.0, 0.0), (0.1, 0.0));
   H   : constant Eta.Result := Eta.Dedekind_Eta ((0.0, 1.0));
   V   : constant Modular.Result := Modular.Klein_J ((0.0, 1.0));
   Bad : constant Integrals.Result := Integrals.Ellipk (1.0);
begin
   if K.Success
     and E.Success
     and Q.Success
     and J.Success
     and T.Success
     and H.Success
     and V.Success
   then
      Show ("K", K.Value);
      Show ("E", E.Value);
      Show ("nome", Q.Value);
      Show ("sn", J.Sn);
      Show ("theta3", T.Value.Re);
      Show ("eta(i)", H.Value.Re);
      Show ("j(i)", V.Value.Re);
   else
      raise Program_Error with "example calculation failed";
   end if;
   if not Bad.Success then
      Ada.Text_IO.Put_Line (Ricemath_Elliptic_Modular.Message (Bad.Err));
   else
      raise Program_Error with "K(1) must fail";
   end if;
end Quick_Start;
```
```text
K = 1.854075
E = 1.350644
nome = 0.043214
sn = 0.293413
theta3 = 1.200200
eta(i) = 0.768225
j(i) = 1728.000000
no value: K(1) is infinite
```

## Functions

For each example, declare `R` with the return type of the call.
Check `R.Success` before reading its value. The call gives the parameter types;
the input line gives the units and limits. Results have no unit unless stated.

### Ricemath_Elliptic_Modular.Complete.Ellipk
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:** `C.Ellipk (M : Real) return C.Result`. **Inputs:** `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1. **Result:** A real number greater than 0. It is pi/2 when `m` is 0. **Errors:** `m` is not finite or is more than 1. It also fails at `m` = 1, where the value is infinite. It can fail when the iteration does not settle. **Example:** `R := C.Ellipk (0.5);`

### Ricemath_Elliptic_Modular.Complete.Ellipe
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:** `C.Ellipe (M : Real) return C.Result`. **Inputs:** `m` (the parameter, no unit): a real number. It must be a finite number and not more than 1. **Result:** A real number. It is pi/2 when `m` is 0 and 1 when `m` is 1. **Errors:** `m` is not finite or is more than 1. It can fail when the iteration does not settle. **Example:** `R := C.Ellipe (0.5);`

### Ricemath_Elliptic_Modular.Complete.Carlson_RF
**In plain words:** Gives the Carlson first-kind RF integral. You can use it to build elliptic integrals from a common set of functions.

**Call:** `C.Carlson_RF (X, Y, Z : Real) return C.Result`. **Inputs:** `x` (Real, none): Finite and at least 0; at most one of x, y and z may be 0; `y` (Real, none): Finite and at least 0; `z` (Real, none): Finite and at least 0. **Result:** The value of the integral. Units: argument^(-1/2). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Carlson_RF (1.0, 2.0, 3.0);`

### Ricemath_Elliptic_Modular.Complete.Carlson_RD
**In plain words:** Gives the Carlson second-kind RD integral. You can use it to build elliptic integrals from a common set of functions.

**Call:** `C.Carlson_RD (X, Y, Z : Real) return C.Result`. **Inputs:** `x` (Real, none): Finite and at least 0; `y` (Real, none): Finite and at least 0; `z` (Real, none): Finite and above 0; x and y cannot both be 0. **Result:** The value of the integral. Units: argument^(-3/2). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Carlson_RD (1.0, 2.0, 3.0);`

### Ricemath_Elliptic_Modular.Complete.Carlson_RC
**In plain words:** Gives the Carlson degenerate RC integral. You can use it to build elliptic integrals from a common set of functions.

**Call:** `C.Carlson_RC (X, Y : Real) return C.Result`. **Inputs:** `x` (Real, none): Finite and at least 0; `y` (Real, none): Finite and not 0; negative y selects the Cauchy principal value. **Result:** The value of the integral. Units: argument^(-1/2). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Carlson_RC (1.0, 2.0);`

### Ricemath_Elliptic_Modular.Complete.Ellipf
**In plain words:** Gives the first-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Call:** `C.Ellipf (Phi, M : Real) return C.Result`. **Inputs:** `phi` (Real, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2; `m` (Real, none): Finite and at most 1. **Result:** The value of the integral. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Ellipf (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Complete.Ellipe_Incomplete
**In plain words:** Gives the second-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Call:** `C.Ellipe_Incomplete (Phi, M : Real) return C.Result`. **Inputs:** `phi` (Real, radians): Finite.; `m` (Real, none): Finite and at most 1. **Result:** The value of the integral. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Ellipe_Incomplete (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Complete.Carlson_RJ
**In plain words:** Gives the Carlson third-kind RJ integral. You can use it to build elliptic integrals from a common set of functions.

**Call:** `C.Carlson_RJ (X, Y, Z, P : Real) return C.Result`. **Inputs:** `x` (Real, none): Finite and at least 0; at most one of x, y and z may be 0; `y` (Real, none): Finite and at least 0; `z` (Real, none): Finite and at least 0; `p` (Real, none): Finite and above 0. **Result:** The value of the integral. Units: argument^(-3/2). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Carlson_RJ (1.0, 2.0, 3.0, 4.0);`

### Ricemath_Elliptic_Modular.Complete.Carlson_RG
**In plain words:** Gives the Carlson second-kind RG integral. You can use it to build elliptic integrals from a common set of functions.

**Call:** `C.Carlson_RG (X, Y, Z : Real) return C.Result`. **Inputs:** `x` (Real, none): Finite and at least 0; `y` (Real, none): Finite and at least 0; `z` (Real, none): Finite and at least 0. **Result:** The value of the integral. Units: argument^(1/2). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Carlson_RG (1.0, 2.0, 3.0);`

### Ricemath_Elliptic_Modular.Complete.Ellippi
**In plain words:** Gives the third-kind elliptic integral over a complete quarter period.

**Call:** `C.Ellippi (N, M : Real) return C.Result`. **Inputs:** `n` (Real, none): Finite and below 1; `m` (Real, none): Finite and below 1. **Result:** The value of the integral. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Ellippi (0.2, 0.5);`

### Ricemath_Elliptic_Modular.Complete.Ellippi_Incomplete
**In plain words:** Gives the third-kind elliptic integral up to the angle `phi`. You can use it when you need only part of the complete integral.

**Call:** `C.Ellippi_Incomplete (N, Phi, M : Real) return C.Result`. **Inputs:** `n` (Real, none): Finite and below 1; `phi` (Real, radians): Finite; at m = 1, first- and third-kind integrals need |phi| below pi/2; `m` (Real, none): Finite and at most 1. **Result:** The value of the integral. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := C.Ellippi_Incomplete (0.2, 0.3, 0.5);`

### Ricemath_Elliptic_Modular.Nome.Nome
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:** `N.Nome (M : Real) return N.Result`. **Inputs:** `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A real number `q` from 0 to 1. The ends 0 and 1 give 0 and 1. **Errors:** `m` is not a number from 0 to 1. **Example:** `R := N.Nome (0.5);`

### Ricemath_Elliptic_Modular.Nome.Parameter_From_Nome
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:** `N.Parameter_From_Nome (Q : Real) return N.Result`. **Inputs:** `q` (the nome, no unit): a real number from 0 to 1, including both. **Result:** A real number `m` from 0 to 1. **Errors:** `q` is not a number from 0 to 1. It can fail when the iteration does not settle. **Example:** `R := N.Parameter_From_Nome (0.1);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Sn_Cn_Dn
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:** `J.Jacobi_Sn_Cn_Dn (U, M : Real) return J.Triple_Result`. **Inputs:** `u` (the argument, no unit): any finite real number.; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** Three real numbers: sn, cn and dn. **Errors:** `u` is not finite. `m` is not a number from 0 to 1. It can fail when the iteration does not settle. **Example:** `R := J.Jacobi_Sn_Cn_Dn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Sn
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:** `J.Jacobi_Sn (U, M : Real) return J.Result`. **Inputs:** `u` (the argument, no unit): any finite real number.; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A real number from -1 to 1. **Errors:** `u` is not finite. `m` is not a number from 0 to 1. **Example:** `R := J.Jacobi_Sn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Cn
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:** `J.Jacobi_Cn (U, M : Real) return J.Result`. **Inputs:** `u` (the argument, no unit): any finite real number.; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A real number from -1 to 1. **Errors:** `u` is not finite. `m` is not a number from 0 to 1. **Example:** `R := J.Jacobi_Cn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Dn
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:** `J.Jacobi_Dn (U, M : Real) return J.Result`. **Inputs:** `u` (the argument, no unit): any finite real number.; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A real number. It is never less than the square root of 1 - `m`. **Errors:** `u` is not finite. `m` is not a number from 0 to 1. **Example:** `R := J.Jacobi_Dn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Am
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:** `J.Jacobi_Am (U, M : Real) return J.Result`. **Inputs:** `u` (the argument, no unit): any finite real number.; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A real number, in radians. **Errors:** `u` is not finite. `m` is not a number from 0 to 1. **Example:** `R := J.Jacobi_Am (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Sn_Cn_Dn_Any_M
**In plain words:** Gives the three Jacobi values sn, cn and dn for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Call:** `J.Jacobi_Sn_Cn_Dn_Any_M (U, M : Real) return J.Triple_Result`. **Inputs:** `u` (Real, none): Finite; its scaled value must also be finite; `m` (Real, none): Any finite number. **Result:** Fields `Sn`, `Cn` and `Dn` are the three real Jacobi values, each a real number. No unit. **Errors:** An input violates these limits, or the Landen iteration reaches its limit. **Example:** `R := J.Jacobi_Sn_Cn_Dn_Any_M (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Sn_Any_M
**In plain words:** Gives the Jacobi sn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Call:** `J.Jacobi_Sn_Any_M (U, M : Real) return J.Result`. **Inputs:** `u` (Real, none): Finite; its scaled value must also be finite; `m` (Real, none): Any finite number. **Result:** The real Jacobi sn value. No unit. **Errors:** An input violates these limits, or the Landen iteration reaches its limit. **Example:** `R := J.Jacobi_Sn_Any_M (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Cn_Any_M
**In plain words:** Gives the Jacobi cn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Call:** `J.Jacobi_Cn_Any_M (U, M : Real) return J.Result`. **Inputs:** `u` (Real, none): Finite; its scaled value must also be finite; `m` (Real, none): Any finite number. **Result:** The real Jacobi cn value. No unit. **Errors:** An input violates these limits, or the Landen iteration reaches its limit. **Example:** `R := J.Jacobi_Cn_Any_M (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Dn_Any_M
**In plain words:** Gives the Jacobi dn value for any finite parameter `m`. Use it when `m` can lie outside 0 to 1.

**Call:** `J.Jacobi_Dn_Any_M (U, M : Real) return J.Result`. **Inputs:** `u` (Real, none): Finite; its scaled value must also be finite; `m` (Real, none): Any finite number. **Result:** The real Jacobi dn value. No unit. **Errors:** An input violates these limits, or the Landen iteration reaches its limit. **Example:** `R := J.Jacobi_Dn_Any_M (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Arcsn
**In plain words:** Finds the real argument whose Jacobi sn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Call:** `J.Jacobi_Arcsn (X, M : Real) return J.Result`. **Inputs:** `x` (Real, none): Finite, from -1 to 1; `m` (Real, none): Finite, from 0 to 1. **Result:** The argument u, in [-K, K]. At m = 1, a singular endpoint has no finite result. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := J.Jacobi_Arcsn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Arccn
**In plain words:** Finds the real argument whose Jacobi cn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Call:** `J.Jacobi_Arccn (X, M : Real) return J.Result`. **Inputs:** `x` (Real, none): Finite, from -1 to 1; `m` (Real, none): Finite, from 0 to 1. **Result:** The argument u, in [0, 2K]. At m = 1, a singular endpoint has no finite result. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := J.Jacobi_Arccn (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Arcdn
**In plain words:** Finds the real argument whose Jacobi dn value is `x`. It gives the principal inverse, which selects one answer when many answers are possible.

**Call:** `J.Jacobi_Arcdn (X, M : Real) return J.Result`. **Inputs:** `x` (Real, none): Finite, from sqrt(1 - m) to 1; `m` (Real, none): Finite, above 0 and at most 1. **Result:** The argument u, in [0, K]. At m = 1, a singular endpoint has no finite result. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := J.Jacobi_Arcdn (0.9, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Epsilon
**In plain words:** Gives the second-kind integral at the Jacobi amplitude. Use it to integrate the square of dn.

**Call:** `J.Jacobi_Epsilon (U, M : Real) return J.Result`. **Inputs:** `u` (Real, none): Finite.; `m` (Real, none): Finite, from 0 to 1. **Result:** The real Jacobi epsilon value. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := J.Jacobi_Epsilon (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi.Jacobi_Zeta
**In plain words:** Gives the part of Jacobi epsilon left after its linear term is removed. Use it in formulas for elliptic waves.

**Call:** `J.Jacobi_Zeta (U, M : Real) return J.Result`. **Inputs:** `u` (Real, none): Finite.; `m` (Real, none): Finite, from 0 to 1. **Result:** The real Jacobi zeta value. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := J.Jacobi_Zeta (0.3, 0.5);`

### Ricemath_Elliptic_Modular.Jacobi_Complex.Jacobi_Sn_Cn_Dn_Complex
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:** `JC.Jacobi_Sn_Cn_Dn_Complex (Z : Complex; M : Real) return JC.Triple_Result`. **Inputs:** `z` (a complex number, no unit): both parts must be finite; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** Three complex numbers: sn, cn and dn. **Errors:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole (a point where the value is infinite). It also fails when the result is not a finite number of the type. **Example:** `R := JC.Jacobi_Sn_Cn_Dn_Complex ((0.3, 0.1), 0.5);`

### Ricemath_Elliptic_Modular.Jacobi_Complex.Jacobi_Sn_Complex
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:** `JC.Jacobi_Sn_Complex (Z : Complex; M : Real) return JC.Result`. **Inputs:** `z` (a complex number, no unit): both parts must be finite; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A complex number. **Errors:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. **Example:** `R := JC.Jacobi_Sn_Complex ((0.3, 0.1), 0.5);`

### Ricemath_Elliptic_Modular.Jacobi_Complex.Jacobi_Cn_Complex
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:** `JC.Jacobi_Cn_Complex (Z : Complex; M : Real) return JC.Result`. **Inputs:** `z` (a complex number, no unit): both parts must be finite; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A complex number. **Errors:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. **Example:** `R := JC.Jacobi_Cn_Complex ((0.3, 0.1), 0.5);`

### Ricemath_Elliptic_Modular.Jacobi_Complex.Jacobi_Dn_Complex
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:** `JC.Jacobi_Dn_Complex (Z : Complex; M : Real) return JC.Result`. **Inputs:** `z` (a complex number, no unit): both parts must be finite; `m` (the parameter, no unit): a real number from 0 to 1, including both. **Result:** A complex number. **Errors:** A part of `z` is not finite. `m` is not a number from 0 to 1. It also fails at a pole. It also fails when the result is not a finite number of the type. **Example:** `R := JC.Jacobi_Dn_Complex ((0.3, 0.1), 0.5);`

### Ricemath_Elliptic_Modular.Theta.Theta1
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:** `T.Theta1 (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): both parts must be finite; `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`T.Cx.Num.Theta_Q_Max`). **Result:** A complex number. **Errors:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). **Example:** `R := T.Theta1 ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta2
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:** `T.Theta2 (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): both parts must be finite; `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`T.Cx.Num.Theta_Q_Max`). **Result:** A complex number. **Errors:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). **Example:** `R := T.Theta2 ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta3
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:** `T.Theta3 (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): both parts must be finite; `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`T.Cx.Num.Theta_Q_Max`). **Result:** A complex number. **Errors:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). **Example:** `R := T.Theta3 ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta4
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:** `T.Theta4 (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): both parts must be finite; `q` (the nome, no unit): a complex number. Its size must be 0.6 or less (`T.Cx.Num.Theta_Q_Max`). **Result:** A complex number. **Errors:** `q` has a size of 1 or more, or a part is not finite (invalid input). It also fails when the size of `q` is more than 0.6 (not supported in this release). **Example:** `R := T.Theta4 ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta1_Prime
**In plain words:** Gives the rate of change of theta 1 with `z`. Use it when you need a derivative in a theta formula.

**Call:** `T.Theta1_Prime (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): Both parts finite; `q` (Complex, none): Both parts finite; size at most 0.6. **Result:** Fields `Re` and `Im` are the real and imaginary parts of the derivative, each a real number. Units: per radian. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := T.Theta1_Prime ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta2_Prime
**In plain words:** Gives the rate of change of theta 2 with `z`. Use it when you need a derivative in a theta formula.

**Call:** `T.Theta2_Prime (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): Both parts finite; `q` (Complex, none): Both parts finite; size at most 0.6. **Result:** Fields `Re` and `Im` are the real and imaginary parts of the derivative, each a real number. Units: per radian. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := T.Theta2_Prime ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta3_Prime
**In plain words:** Gives the rate of change of theta 3 with `z`. Use it when you need a derivative in a theta formula.

**Call:** `T.Theta3_Prime (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): Both parts finite; `q` (Complex, none): Both parts finite; size at most 0.6. **Result:** Fields `Re` and `Im` are the real and imaginary parts of the derivative, each a real number. Units: per radian. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := T.Theta3_Prime ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Theta.Theta4_Prime
**In plain words:** Gives the rate of change of theta 4 with `z`. Use it when you need a derivative in a theta formula.

**Call:** `T.Theta4_Prime (Z, Q : Complex) return T.Result`. **Inputs:** `z` (Complex, radians): Both parts finite; `q` (Complex, none): Both parts finite; size at most 0.6. **Result:** Fields `Re` and `Im` are the real and imaginary parts of the derivative, each a real number. Units: per radian. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := T.Theta4_Prime ((0.2, 0.0), (0.1, 0.0));`

### Ricemath_Elliptic_Modular.Eta.Dedekind_Eta
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:** `H.Dedekind_Eta (Tau : Complex) return H.Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A complex number. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := H.Dedekind_Eta ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Eta.Eisenstein_E2
**In plain words:** Gives the Eisenstein series E2 at `tau`. You need it for formulas that include a correction under a modular step.

**Call:** `H.Eisenstein_E2 (Tau : Complex) return H.Result`. **Inputs:** `tau` (Complex, none): Both parts finite; imaginary part above 0. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. No unit. **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := H.Eisenstein_E2 ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Eisenstein_E4
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:** `M.Eisenstein_E4 (Tau : Complex) return M.Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A complex number. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := M.Eisenstein_E4 ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Eisenstein_E6
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:** `M.Eisenstein_E6 (Tau : Complex) return M.Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A complex number. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := M.Eisenstein_E6 ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Modular_Discriminant
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:** `M.Modular_Discriminant (Tau : Complex) return M.Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A complex number. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := M.Modular_Discriminant ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Klein_J
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:** `M.Klein_J (Tau : Complex) return M.Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A complex number. It is 1728 at `tau` = i. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when a series does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := M.Klein_J ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Weierstrass_G2
**In plain words:** Gives the lattice value g2 for periods 1 and `tau`. Use it as a coefficient in the equation for the Weierstrass function.

**Call:** `M.Weierstrass_G2 (Tau : Complex) return M.Result`. **Inputs:** `tau` (Complex, none): Both parts finite; imaginary part above 0. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. Units: lattice unit^(-4). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := M.Weierstrass_G2 ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular.Weierstrass_G3
**In plain words:** Gives the lattice value g3 for periods 1 and `tau`. Use it with g2 in the equation for the Weierstrass function.

**Call:** `M.Weierstrass_G3 (Tau : Complex) return M.Result`. **Inputs:** `tau` (Complex, none): Both parts finite; imaginary part above 0. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. Units: lattice unit^(-6). **Errors:** An input violates these limits; reduction or a series fails, or the result is not finite. **Example:** `R := M.Weierstrass_G3 ((0.0, 1.0));`

### Ricemath_Elliptic_Modular.Theta.Theta_Tau
**In plain words:** Gives the four theta functions at `z` and `tau` in one call. Use it when you need theta 1 to theta 4 for the same lattice.

**Call:** `T.Theta_Tau (Z, Tau : Complex) return T.Tau_Result`. The package `T` is an instance of `Ricemath_Elliptic_Modular.Theta` for your real type. **Inputs:** `z` (Complex, radians): Both parts finite; `tau` (Complex, none): Imaginary part above 0. **Result:** When `Success` is True, `Values (K)` is theta K for K from 1 to 4, each a complex number. **Errors:** `Err` holds an Invalid_Input error for `tau` or `z`; an Unsupported error for `tau` when the reduction takes more than 64 steps; or a No_Value error on an overflow of the reduction. **Example:** `R := T.Theta_Tau ((0.2, 0.0), (0.0, 1.0));`

### Ricemath_Elliptic_Modular.Weierstrass.Zeta
**In plain words:** Gives the Weierstrass zeta function for the lattice of periods 1 and `tau`. Use it for the zeta term in a Weierstrass formula.

**Call:** `W.Zeta (Z, Tau : Complex) return W.Result`. The package `W` is an instance of `Ricemath_Elliptic_Modular.Weierstrass` for your real type. **Inputs:** `z` (Complex, lattice units): Both parts finite; `tau` (Complex, none): Imaginary part above 0. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. **Errors:** Invalid_Input for `tau` or `z`; No_Value at a lattice pole or when the result is not finite. **Example:** `R := W.Zeta ((0.5, 0.0), (0.0, 1.0));`

### Ricemath_Elliptic_Modular.Weierstrass.Sigma
**In plain words:** Gives the Weierstrass sigma function for the lattice of periods 1 and `tau`. It is 0 at lattice points.

**Call:** `W.Sigma (Z, Tau : Complex) return W.Result`. The package `W` is an instance of `Ricemath_Elliptic_Modular.Weierstrass` for your real type. **Inputs:** as `W.Zeta`. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. **Errors:** as `W.Zeta`, without the pole error. **Example:** `R := W.Sigma ((0.5, 0.0), (0.0, 1.0));`

### Ricemath_Elliptic_Modular.Weierstrass.P
**In plain words:** Gives the Weierstrass p function for the lattice of periods 1 and `tau`. Use it to evaluate an elliptic function given by a lattice.

**Call:** `W.P (Z, Tau : Complex) return W.Result`. The package `W` is an instance of `Ricemath_Elliptic_Modular.Weierstrass` for your real type. **Inputs:** as `W.Zeta`. **Result:** Fields `Re` and `Im` are the real and imaginary parts, each a real number. **Errors:** as `W.Zeta`; a pole (a lattice point) gives No_Value. **Example:** `R := W.P ((0.3, 0.2), (0.0, 1.0));`

### Ricemath_Elliptic_Modular.Weierstrass.P_Prime
**In plain words:** Gives the derivative of the Weierstrass p function with `z`. Use it when you need the slope of p.

**Call:** `W.P_Prime (Z, Tau : Complex) return W.Result`. The package `W` is an instance of `Ricemath_Elliptic_Modular.Weierstrass` for your real type. **Inputs:** as `W.Zeta`. **Result:** Fields `Re` and `Im` are the real and imaginary parts of the derivative, each a real number. **Errors:** as `W.Zeta`; a pole (a lattice point) gives No_Value. **Example:** `R := W.P_Prime ((0.5, 0.0), (0.0, 1.0));`

### Ricemath_Elliptic_Modular.Modular_Group.Reduce_Tau
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:** `G.Reduce_Tau (Tau : Complex) return G.Reduce_Result`. **Inputs:** `tau` (a complex number, no unit): a finite number. Its imaginary part must be greater than 0. **Result:** A `Reduced` value. It holds the new `Tau`, the whole numbers `A`, `B`, `C` and `D` of the matrix, and `Eta_Root`, a whole number from 0 to 23. **Errors:** `tau` is not finite, or its imaginary part is 0 or less. It also fails when the point is so far from the origin that the exact whole-number steps do not fit in the number type, or when reduction does not settle. It also fails when the result is not a finite number of the type. **Example:** `R := G.Reduce_Tau ((0.0, 1.0));`

## Public support functions
These helpers are for callers who need the lower level operations.
Use finite inputs and keep intermediate values in the range of `Real`.
For unchecked arithmetic, an invalid input can raise an Ada arithmetic exception.
The fallible wrappers return error records. String preconditions must hold.

### Ricemath_Elliptic_Modular.Complete.AGM
**Call:** `C.AGM (A, B : Real) return C.Result`. **Units, limits, result and errors:** Arithmetic-geometric mean; A > 0 and B >= 0. Same units as A and B. No_Convergence at 40 steps. **Example:** `C.AGM (1.0, 0.5)`.
### Ricemath_Elliptic_Modular.Theta.Theta
**Call:** `T.Theta (N : Positive; Z, Q : T.Complex; Derivative, Has_Log : Boolean := False; Log_Factor : T.Complex := (0.0, 0.0)) return T.Result`. **Units, limits, result and errors:** Theta N, for N in 1..4. Units and errors follow Theta1. Derivative selects the derivative. Leave Has_Log False for checked inputs; True replaces ln(q) with Log_Factor and skips checks. **Example:** `T.Theta (3, (0.0, 0.0), (0.1, 0.0))`.
### Ricemath_Elliptic_Modular.Modular_Group.Matrix_Float
**Call:** `G.Matrix_Float (V : Long_Long_Integer) return Long_Float`. **Units, limits, result and errors:** Nearest real matrix entry; no unit, no error. **Example:** `G.Matrix_Float (1)`.
### Ricemath_Elliptic_Modular.Modular_Group.Matrix_Integer
**Call:** `G.Matrix_Integer (V : Long_Float) return Long_Long_Integer`. **Units, limits, result and errors:** Truncate a matrix entry; no unit. NaN maps to zero. Out of range saturates. **Example:** `G.Matrix_Integer (1.5)`.
### Ricemath_Elliptic_Modular.Modular_Group.Automorphy_Factor
**Call:** `G.Automorphy_Factor (R : G.Reduced; Tau : G.Complex) return G.Complex`. **Units, limits, result and errors:** Returns c*tau+d; no unit. No checked error. **Example:** `G.Automorphy_Factor (R.Value, (0.0, 1.0))`.
Use `F` for an instance of `Ricemath_Elliptic_Modular.Float_Ops`.

### Ricemath_Elliptic_Modular.Float_Ops.Epsilon
**Call:** `F.Epsilon return Real`. **Units, limits, result and errors:** No input or unit. Returns the machine epsilon of Real (Real'Model_Epsilon). **Example:** `F.Epsilon`.
### Ricemath_Elliptic_Modular.Float_Ops.From_F64
**Call:** `F.From_F64 (V : Long_Float) return Real`. **Units, limits, result and errors:** Converts Long_Float to Real in one rounding. Units stay the same. Range errors can occur. **Example:** `F.From_F64 (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.To_F64
**Call:** `F.To_F64 (X : Real) return Long_Float`. **Units, limits, result and errors:** Converts Real to Long_Float. Units stay the same. Range errors can occur. **Example:** `F.To_F64 (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Is_Finite
**Call:** `F.Is_Finite (X : Real) return Boolean`. **Units, limits, result and errors:** Returns Boolean: all parts are finite. No unit or error. **Example:** `F.Is_Finite (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Is_NaN
**Call:** `F.Is_NaN (X : Real) return Boolean`. **Units, limits, result and errors:** Returns Boolean: the input is NaN. No unit or error. **Example:** `F.Is_NaN (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Abs_Of
**Call:** `F.Abs_Of (X : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Abs_Of (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Min
**Call:** `F.Min (X, Y : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Min (0.5, 0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Max
**Call:** `F.Max (X, Y : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Max (0.5, 0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Sqrt
**Call:** `F.Sqrt (X : Real) return Real`. **Units, limits, result and errors:** Returns the principal square root; real inputs must be nonnegative. Output units are the square root of input units. **Example:** `F.Sqrt (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Exp
**Call:** `F.Exp (X : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Exp (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Ln
**Call:** `F.Ln (X : Real) return Real`. **Units, limits, result and errors:** Natural logarithm; real input must be positive and has no unit. Returns Real. Domain errors can occur. **Example:** `F.Ln (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Sin
**Call:** `F.Sin (X : Real) return Real`. **Units, limits, result and errors:** Input in radians. Returns Real without a unit; finite inputs. No checked error. **Example:** `F.Sin (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Cos
**Call:** `F.Cos (X : Real) return Real`. **Units, limits, result and errors:** Input in radians. Returns Real without a unit; finite inputs. No checked error. **Example:** `F.Cos (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Sinh
**Call:** `F.Sinh (X : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Sinh (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Cosh
**Call:** `F.Cosh (X : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Cosh (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Tanh
**Call:** `F.Tanh (X : Real) return Real`. **Units, limits, result and errors:** Finite real inputs; returns the named operation. Abs_Of, Min and Max keep the input units; Exp, Sinh, Cosh and Tanh take and return values with no unit. Ada arithmetic exceptions can occur outside its domain or range. **Example:** `F.Tanh (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Asin
**Call:** `F.Asin (X : Real) return Real`. **Units, limits, result and errors:** Input in [-1,1], no unit. Returns radians; a domain error can occur. **Example:** `F.Asin (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Atan
**Call:** `F.Atan (X : Real) return Real`. **Units, limits, result and errors:** Input has no unit. Returns radians. **Example:** `F.Atan (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Atan2
**Call:** `F.Atan2 (Y, X : Real) return Real`. **Units, limits, result and errors:** Returns the angle of (X,Y), in radians. Finite inputs; no checked error. **Example:** `F.Atan2 (0.5, 0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Hypot
**Call:** `F.Hypot (X, Y : Real) return Real`. **Units, limits, result and errors:** Returns sqrt(X*X+Y*Y) in the input units. Finite inputs; range errors can occur. **Example:** `F.Hypot (0.5, 0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Floor
**Call:** `F.Floor (X : Real) return Real`. **Units, limits, result and errors:** Rounds down to an integer value of Real. Same units; no checked error. **Example:** `F.Floor (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Round
**Call:** `F.Round (X : Real) return Real`. **Units, limits, result and errors:** Rounds half away from zero. Same units as input; no checked error. **Example:** `F.Round (0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Mul_Add
**Call:** `F.Mul_Add (X, A, B : Real) return Real`. **Units, limits, result and errors:** Returns X*A+B with two roundings. Products and B must have the same units; range errors can occur. **Example:** `F.Mul_Add (0.5, 0.5, 0.5)`.
### Ricemath_Elliptic_Modular.Float_Ops.Scalbn
**Call:** `F.Scalbn (X : Real; N : Integer) return Real`. **Units, limits, result and errors:** Returns X*2**N in the input units; range errors can occur. **Example:** `F.Scalbn (0.5, 2)`.
Use `X` for an instance of `Ricemath_Elliptic_Modular.Complex_Ops`.

### Ricemath_Elliptic_Modular.Complex_Ops.Is_Finite
**Call:** `X.Is_Finite (Z : Complex) return Boolean`. **Units, limits, result and errors:** Returns Boolean: all parts are finite. No unit or error. **Example:** `X.Is_Finite ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Check_Finite_C
**Call:** `X.Check_Finite_C (Name : String; Z : Complex) return Complex_Result`. **Units, limits, result and errors:** Returns Z on success; Invalid_Input with Name if a part is not finite. Units stay the same. **Example:** `X.Check_Finite_C ("m", (0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Value_C
**Call:** `X.Value_C (Z : Complex) return Complex_Result`. **Units, limits, result and errors:** Returns Z on success; No_Value if a part is not finite. Units stay the same. **Example:** `X.Value_C ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops."+"
**Call:** `X."+" (L, R : Complex) return Complex`. **Units, limits, result and errors:** Complex arithmetic on finite values. Add and subtract equal units; multiplication and division combine units. No checked error; avoid a zero divisor. **Example:** `X."+" ((0.5, 0.0), (0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops."-"
**Call:** `X."-" (L, R : Complex) return Complex`. **Units, limits, result and errors:** Complex arithmetic on finite values. Add and subtract equal units; multiplication and division combine units. No checked error; avoid a zero divisor. **Example:** `X."-" ((0.5, 0.0), (0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops."-"
**Call:** `X."-" (Z : Complex) return Complex`. **Units, limits, result and errors:** Complex arithmetic on finite values. Add and subtract equal units; multiplication and division combine units. No checked error; avoid a zero divisor. **Example:** `X."-" ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops."*"
**Call:** `X."*" (L, R : Complex) return Complex`. **Units, limits, result and errors:** Complex arithmetic on finite values. Add and subtract equal units; multiplication and division combine units. No checked error; avoid a zero divisor. **Example:** `X."*" ((0.5, 0.0), (0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops."/"
**Call:** `X."/" (L, R : Complex) return Complex`. **Units, limits, result and errors:** Complex arithmetic on finite values. Add and subtract equal units; multiplication and division combine units. No checked error; avoid a zero divisor. **Example:** `X."/" ((0.5, 0.0), (0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Scale
**Call:** `X.Scale (Z : Complex; K : Real) return Complex`. **Units, limits, result and errors:** Returns Z*K; finite inputs. Units multiply. No checked error. **Example:** `X.Scale ((0.5, 0.0), 0.5)`.
### Ricemath_Elliptic_Modular.Complex_Ops.Abs_C
**Call:** `X.Abs_C (Z : Complex) return Real`. **Units, limits, result and errors:** Returns the modulus in the input units; finite inputs. No checked error. **Example:** `X.Abs_C ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Arg
**Call:** `X.Arg (Z : Complex) return Real`. **Units, limits, result and errors:** Returns the principal argument in radians; finite input. No checked error. **Example:** `X.Arg ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Exp
**Call:** `X.Exp (Z : Complex) return Complex`. **Units, limits, result and errors:** Principal complex exponential; no units. Finite inputs; no checked error. **Example:** `X.Exp ((0.5, 0.0))`.
### Ricemath_Elliptic_Modular.Complex_Ops.Sqrt
**Call:** `X.Sqrt (Z : Complex) return Complex`. **Units, limits, result and errors:** Principal complex square root; square root of input units. Finite inputs; no checked error. **Example:** `X.Sqrt ((0.5, 0.0))`.
The following functions belong to the root package (and its `Texts` package).

### Ricemath_Elliptic_Modular.Texts.To_Bounded_String
**Call:** `Ricemath_Elliptic_Modular.Texts.To_Bounded_String (Value : String) return Bounded_String`. **Units, limits, result and errors:** Stores up to Max_Text characters. No unit. Longer inputs violate the precondition. **Example:** `Ricemath_Elliptic_Modular.Texts.To_Bounded_String ("m")`.
### Ricemath_Elliptic_Modular.Texts.To_String
**Call:** `Ricemath_Elliptic_Modular.Texts.To_String (Value : Bounded_String) return String`. **Units, limits, result and errors:** Returns the stored String. No unit or error. **Example:** `Ricemath_Elliptic_Modular.Texts.To_String (Texts.To_Bounded_String ("m"))`.
### Ricemath_Elliptic_Modular.Invalid_Input_Error
**Call:** `Ricemath_Elliptic_Modular.Invalid_Input_Error (Name, Reason : String) return Error`. **Units, limits, result and errors:** Returns an Error with the named kind. Strings have at most Max_Text characters; longer strings violate the precondition. No unit. **Example:** `Ricemath_Elliptic_Modular.Invalid_Input_Error ("m", "m")`.
### Ricemath_Elliptic_Modular.Unsupported_Error
**Call:** `Ricemath_Elliptic_Modular.Unsupported_Error (Name, Reason : String) return Error`. **Units, limits, result and errors:** Returns an Error with the named kind. Strings have at most Max_Text characters; longer strings violate the precondition. No unit. **Example:** `Ricemath_Elliptic_Modular.Unsupported_Error ("m", "m")`.
### Ricemath_Elliptic_Modular.No_Value_Error
**Call:** `Ricemath_Elliptic_Modular.No_Value_Error (Reason : String) return Error`. **Units, limits, result and errors:** Returns an Error with the named kind. Strings have at most Max_Text characters; longer strings violate the precondition. No unit. **Example:** `Ricemath_Elliptic_Modular.No_Value_Error ("m")`.
### Ricemath_Elliptic_Modular.No_Convergence_Error
**Call:** `Ricemath_Elliptic_Modular.No_Convergence_Error (Reason : String) return Error`. **Units, limits, result and errors:** Returns an Error with the named kind. Strings have at most Max_Text characters; longer strings violate the precondition. No unit. **Example:** `Ricemath_Elliptic_Modular.No_Convergence_Error ("m")`.
### Ricemath_Elliptic_Modular.Message
**Call:** `Ricemath_Elliptic_Modular.Message (E : Error) return String`. **Units, limits, result and errors:** Returns the error as a String. No unit or error. **Example:** `Ricemath_Elliptic_Modular.Message (No_Value_Error ("pole"))`.
## Curves over a prime field

The package `Ricemath_Elliptic_Modular.Curve` ports the Rust module `curve`. It uses whole numbers (`U64`, `I64`, `I128`) and `Long_Float`. It is not generic. Each call returns a result record with `Success` and `Err`. The code is not constant time: do not use it for cryptography.

### Ricemath_Elliptic_Modular.Curve.New_Curve
**In plain words:** Makes the curve y^2 = x^3 + A x + B over the rational numbers. You need it to get the exact discriminant and j-invariant.

**Call:** `Ricemath_Elliptic_Modular.Curve.New_Curve (A, B : I64) return Curve_Result`. **Inputs:** `a`, `b` (no unit): whole numbers of type `I64`. **Result:** A `Curve_Result` that holds a `Curve`. **Errors:** The discriminant is 0 (`Invalid_Input`). A product does not fit in 128 bits (`No_Value`). **Example:** `C := New_Curve (-16, 16);`


### Ricemath_Elliptic_Modular.Curve.Discriminant
**In plain words:** Gives the discriminant -16 (4 A^3 + 27 B^2), exactly. You need it to find the primes where the curve is bad.

**Call:** `Ricemath_Elliptic_Modular.Curve.Discriminant (C : Curve) return I128`. **Inputs:** `c`: a curve from `New_Curve`. **Result:** A whole number of type `I128`. No unit. **Errors:** It does not fail. **Example:** `D := Discriminant (C.Value);`


### Ricemath_Elliptic_Modular.Curve.J_Invariant_Fraction
**In plain words:** Gives the j-invariant as a reduced fraction with a positive denominator. You need it when you want the exact value.

**Call:** `Ricemath_Elliptic_Modular.Curve.J_Invariant_Fraction (C : Curve) return Fraction_Result`. **Inputs:** `c`: a curve from `New_Curve`. **Result:** The numerator and the denominator, whole numbers of type `I128`. **Errors:** 6912 A^3 does not fit in 128 bits (`No_Value`). **Example:** `F := J_Invariant_Fraction (C.Value);`


### Ricemath_Elliptic_Modular.Curve.J_Invariant
**In plain words:** Gives the j-invariant as a `Long_Float`. You need it for a plot or a comparison.

**Call:** `Ricemath_Elliptic_Modular.Curve.J_Invariant (C : Curve) return Real_Result`. **Inputs:** `c`: a curve from `New_Curve`. **Result:** A real number, no unit. **Errors:** As `J_Invariant_Fraction`. **Example:** `J := J_Invariant (C.Value);`


### Ricemath_Elliptic_Modular.Curve.Is_Prime
**In plain words:** Tells whether `N` is a prime number. You need it to choose the primes for `New_Curve_Fp`.

**Call:** `Ricemath_Elliptic_Modular.Curve.Is_Prime (N : U64) return Boolean`. **Inputs:** `n`: a whole number of type `U64`. **Result:** `True` or `False`. The test is exact for every `U64`. **Errors:** It does not fail. **Example:** `B := Is_Prime (10007);`


### Ricemath_Elliptic_Modular.Curve.New_Curve_Fp
**In plain words:** Makes the curve modulo the prime `P`. You need it for the group law and the point counts.

**Call:** `Ricemath_Elliptic_Modular.Curve.New_Curve_Fp (A, B : I64; P : U64) return Curve_Fp_Result`. **Inputs:** `a`, `b` (no unit): whole numbers; `p`: a prime from 5 to 2^62 - 1. **Result:** A `Curve_Fp_Result` that holds a `Curve_Fp`. **Errors:** `p` is out of range or not prime. The curve is singular modulo `p` (a bad prime). All are `Invalid_Input`. **Example:** `F := New_Curve_Fp (-16, 16, 5);`


### Ricemath_Elliptic_Modular.Curve.Modulus
**In plain words:** Gives the prime `p` of the curve. You need it to read back the field.

**Call:** `Ricemath_Elliptic_Modular.Curve.Modulus (C : Curve_Fp) return U64`. **Inputs:** `c`: a curve from `New_Curve_Fp`. **Result:** A whole number. **Errors:** It does not fail. **Example:** `P := Modulus (F.Value);`


### Ricemath_Elliptic_Modular.Curve.Is_On_Curve
**In plain words:** Tells whether a point is on the curve. The point at infinity is. You need it to check a point before you add it.

**Call:** `Ricemath_Elliptic_Modular.Curve.Is_On_Curve (C : Curve_Fp; Pt : Point) return Boolean`. **Inputs:** `c`: a curve; `pt`: a point with both coordinates below `p`. **Result:** `True` or `False`. **Errors:** It does not fail. **Example:** `B := Is_On_Curve (F.Value, Pt);`


### Ricemath_Elliptic_Modular.Curve.Neg
**In plain words:** Gives the negative of a point. You need it with `Add` for a difference.

**Call:** `Ricemath_Elliptic_Modular.Curve.Neg (C : Curve_Fp; Pt : Point) return Point`. **Inputs:** `c`: a curve; `pt`: a point on the curve. **Result:** A point. **Errors:** It does not fail. **Example:** `Q := Neg (F.Value, Pt);`


### Ricemath_Elliptic_Modular.Curve.Add
**In plain words:** Adds two points by the chord and tangent rule. You need it for the group law.

**Call:** `Ricemath_Elliptic_Modular.Curve.Add (C : Curve_Fp; P1, P2 : Point) return Point`. **Inputs:** `c`: a curve; `p1`, `p2`: points on the curve. This is not checked. **Result:** A point. **Errors:** It does not fail. **Example:** `Q := Add (F.Value, P1, P2);`


### Ricemath_Elliptic_Modular.Curve.Double
**In plain words:** Doubles a point. You need it for the tangent step of the group law.

**Call:** `Ricemath_Elliptic_Modular.Curve.Double (C : Curve_Fp; Pt : Point) return Point`. **Inputs:** `c`: a curve; `pt`: a point on the curve. **Result:** A point. **Errors:** It does not fail. **Example:** `Q := Double (F.Value, Pt);`


### Ricemath_Elliptic_Modular.Curve.Scalar_Mul
**In plain words:** Gives `K` times a point by double and add. You need it to test the order of a point. `K = 0` gives infinity.

**Call:** `Ricemath_Elliptic_Modular.Curve.Scalar_Mul (C : Curve_Fp; Pt : Point; K : U64) return Point`. **Inputs:** `c`: a curve; `pt`: a point on the curve; `k`: a whole number. **Result:** A point. **Errors:** It does not fail. **Example:** `Q := Scalar_Mul (F.Value, Pt, 7);`


### Ricemath_Elliptic_Modular.Curve.Point_Count_Work_Len
**In plain words:** Gives the length of the work array of `Point_Count_BSGS`. You need it to size the array. It is about 1.4 p^(1/4).

**Call:** `Ricemath_Elliptic_Modular.Curve.Point_Count_Work_Len (P : U64) return Natural`. **Inputs:** `p`: a prime. **Result:** A whole number of `U64` values. **Errors:** It does not fail. **Example:** `N := Point_Count_Work_Len (10007);`


### Ricemath_Elliptic_Modular.Curve.Point_Count_Legendre
**In plain words:** Counts the points, infinity included, by a sum of Legendre symbols. You need it for a small `p` and to check the other method. It takes about p log p steps.

**Call:** `Ricemath_Elliptic_Modular.Curve.Point_Count_Legendre (C : Curve_Fp) return U64`. **Inputs:** `c`: a curve. **Result:** A whole number. **Errors:** It does not fail. **Example:** `N := Point_Count_Legendre (F.Value);`


### Ricemath_Elliptic_Modular.Curve.Point_Count
**In plain words:** Counts the points, infinity included. It sums Legendre symbols for `p` up to 4096 and uses baby steps and giant steps above. You need it to get `a_p = p + 1 - count`.

**Call:** `Ricemath_Elliptic_Modular.Curve.Point_Count (C : Curve_Fp; Work : in out U64_Array) return U64_Result`. **Inputs:** `c`: a curve; `work`: an array of at least `Point_Count_Work_Len (p)` values (not used for `p` up to 4096). **Result:** A whole number in a `U64_Result`. **Errors:** As `Point_Count_BSGS` for large `p`. **Example:** `R := Point_Count (F.Value, Work);`


### Ricemath_Elliptic_Modular.Curve.Point_Count_BSGS
**In plain words:** Counts the points by baby steps and giant steps with a fixed seed. The same call gives the same count. You need it for `p` above a few thousand. It works for `p` from 101.

**Call:** `Ricemath_Elliptic_Modular.Curve.Point_Count_BSGS (C : Curve_Fp; Work : in out U64_Array) return U64_Result`. **Inputs:** `c`: a curve; `work`: an array of at least `Point_Count_Work_Len (p)` values. **Result:** A whole number in a `U64_Result`. **Errors:** `work` is too short (`Invalid_Input`). 200 points do not decide (`No_Convergence`). **Example:** `R := Point_Count_BSGS (F.Value, Work);`


### Ricemath_Elliptic_Modular.Curve.Frobenius_Trace
**In plain words:** Gives the trace `a_p = p + 1 - count`. You need it after a point count.

**Call:** `Ricemath_Elliptic_Modular.Curve.Frobenius_Trace (P, Count : U64) return I64_Result`. **Inputs:** `p`: a prime from 2 to 2^62 - 1; `count`: the number of points, infinity included. **Result:** A whole number. **Errors:** `p` is out of range. `|a_p|` is above 2 sqrt(p) (`Invalid_Input`). **Example:** `T := Frobenius_Trace (5, 8);`


### Ricemath_Elliptic_Modular.Curve.Sato_Tate_Angle
**In plain words:** Gives the angle arccos (a_p / (2 sqrt p)), in radians from 0 to pi. You need it for a Sato-Tate histogram.

**Call:** `Ricemath_Elliptic_Modular.Curve.Sato_Tate_Angle (A_P : I64; P : U64) return Real_Result`. **Inputs:** `a_p`: a trace; `p`: a prime of at least 2. **Result:** A real number in radians. **Errors:** `p` is below 2. `|a_p|` is above 2 sqrt(p) (`Invalid_Input`). **Example:** `A := Sato_Tate_Angle (0, 17);`


### Ricemath_Elliptic_Modular.Curve.Euler_Factor
**In plain words:** Gives the Euler factor 1 / (1 - a_p p^-s + p^(1 - 2 s)). At a bad prime the last term is left out. You need it for an Euler product.

**Call:** `Ricemath_Elliptic_Modular.Curve.Euler_Factor (A_P : I64; P : U64; Good : Boolean; S : Long_Float) return Real_Result`. **Inputs:** `a_p`: a trace; `p`: a prime; `good`: `False` at a bad prime; `s`: a finite real number. **Result:** A real number. **Errors:** `p` is below 2, `s` is not finite, or the trace fails the Hasse bound at a good prime (`Invalid_Input`). The result is not finite (`No_Value`). **Example:** `F := Euler_Factor (-2, 5, True, 2.0);`


### Ricemath_Elliptic_Modular.Curve.L_Coefficients
**In plain words:** Fills `Output` with the coefficients a_1 to a_M of the L-series from the traces `a_p`. You need it once you have `a_p` for each prime up to M. Index `i` stands for `n = i`, counted from 1.

**Call:** `Ricemath_Elliptic_Modular.Curve.L_Coefficients (Ap : I64_Array; Bad : Boolean_Array; Output : in out I64_Array) return Status`. **Inputs:** `ap`, `bad`: arrays as long as `output`; `output`: the array to fill. **Result:** A `Status`. The array holds the coefficients. **Errors:** An array is too short, a bad prime has `|a_p|` above 1, or a trace fails the Hasse bound (`Invalid_Input`). A value does not fit in 64 bits (`No_Value`). **Example:** `S := L_Coefficients (Ap, Bad, Output);`


### Ricemath_Elliptic_Modular.Curve.L_Series
**In plain words:** Gives the partial sum of a_n n^-s with a bound of the rest. You need it to check an Euler product or estimate L(E, s).

**Call:** `Ricemath_Elliptic_Modular.Curve.L_Series (Coeffs : I64_Array; S : Long_Float) return L_Result`. **Inputs:** `coeffs`: the coefficients; `s`: a real number above 3/2. **Result:** The sum and the bound `Tail_Bound`. The bound is infinite for `s` up to 11/6. **Errors:** `coeffs` is empty or `s` is not above 3/2 (`Invalid_Input`). **Example:** `R := L_Series (Coeffs, 3.0);`


### Ricemath_Elliptic_Modular.Curve.L_Value_At_1
**In plain words:** Gives L(E, 1) from the coefficients, the conductor and the root number. You need it to find L(E, 1).

**Call:** `Ricemath_Elliptic_Modular.Curve.L_Value_At_1 (Coeffs : I64_Array; Conductor : U64; Root_Number : Integer) return L_Result`. **Inputs:** `coeffs`: the coefficients; `conductor`: from 1 to 2^53; `root_number`: 1 or -1. **Result:** The value and a bound `Tail_Bound`. `-1` gives 0. **Errors:** `coeffs` is empty, `conductor` is out of range, or `root_number` is not 1 or -1 (`Invalid_Input`). **Example:** `R := L_Value_At_1 (Coeffs, 11, 1);`

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change. This section is for a caller who has a measured number (value and
standard deviation) for each input. The package `Ricemath_Elliptic_Modular.Uncertain` has an
overload of each real function with the same name; it takes one `Measured` per input, in the
order of the plain function, and an optional correlation `Matrix` (the identity when none is given).
The C library does the work: link it with the program (functions with the ending `_propagate`).
Plain calls need no C library. The packages without `Uncertain`, such as `Complete` and `Jacobi`, import no C function.
The C library is built from `capi/` with cargo, so Rust is needed for this part.

From the root of a checkout, build the C library and then the program `main.adb`, which is the program below:
```sh
cargo build --release -p ricemath-elliptic-modular-capi
gnatmake -gnat2022 -Iada/src main.adb -largs target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm
```
With a project file that `with`s `ada/ricemath_elliptic_modular.gpr` and sets `-gnat2022` for Ada, add the same link options to the build: `gprbuild -p -j2 -P your.gpr -largs target/release/libricemath_elliptic_modular_capi.a -ldl -lpthread -lm`.

```ada
--  Uncertain call of K(m) with m = 0.5 +/- 0.002. The page docs/ada.md
--  (section "Numbers with an uncertainty") builds this file as main.adb.

with Ada.Text_IO;
with Ricemath_Elliptic_Modular.Uncertain;
with Ricemath_Elliptic_Modular.Complete;

procedure Uncertain_Example is
   package Integrals is new Ricemath_Elliptic_Modular.Complete (Long_Float);
   package Uncertain renames Ricemath_Elliptic_Modular.Uncertain;
   package Numbers is new Ada.Text_IO.Float_IO (Long_Float);

   Plain : constant Integrals.Result := Integrals.Ellipk (0.5);
   Meas  : constant Uncertain.Output :=
     Uncertain.Ellipk ((Value => 0.5, Std_Dev => 0.002));
begin
   if not Plain.Success then
      raise Program_Error with "plain K(0.5) failed";
   end if;
   Ada.Text_IO.Put ("K = ");
   Numbers.Put (Uncertain.Value (Meas), Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.Put (" +/- ");
   Numbers.Put (Uncertain.Std_Dev (Meas), Fore => 1, Aft => 6, Exp => 0);
   Ada.Text_IO.New_Line;
end Uncertain_Example;
```
```text
K = 1.854075 +/- 0.001694
```

Read the note of an output with `Note (Meas)` and `Image (Meas)`. A `near_limit` note (a nominal
value plus or minus 2 standard deviations leaves the range of the input) gives status 0 and a
full result. To read `Value` of an unavailable output, or of a failed call, raises `Unavailable`.
The test program `ada/tests/uncertain_check.adb` replays `tests/data/uncertain_reference.tsv`
and has calls with plain literals. Complex functions are not in scope (see `docs/uncertainty-scope.md`).

## Release notes
Version 0.1.1 adds the native Ada 2022 interface, generic real types,
error values and this checked example. This interface includes complete,
incomplete and Carlson integrals, real and complex Jacobi functions, inverses,
nomes, theta functions and derivatives, reduction, eta, E2, E4, E6, Delta, j,
and the lattice invariants g2 and g3.

P, Zeta, Sigma and P_Prime are in the Weierstrass package.

## Licence
Choose the MIT licence or the Apache Licence 2.0. The links below give both texts.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
