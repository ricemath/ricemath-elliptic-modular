# Math::RiceMath::EllipticModular, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [COBOL](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/cobol/README.md) | [Java](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/vb/README.md)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
This Perl module works with ordinary Perl numbers (double precision). It has no single-precision mode.


## Install

It needs Perl 5.20 or newer. It runs on any platform that has Perl.
It has no runtime dependency outside the Perl core.

Install the module from CPAN with this command:

```sh
cpanm Math::RiceMath::EllipticModular@0.1.2
```

See the [CPAN page](https://metacpan.org/pod/Math::RiceMath::EllipticModular) for details.

You can also build the module from a checkout of the repository.

To run a program straight from the checkout, run this command in the repository root:

```sh
perl -I perl/lib perl/examples/example.pl
```

To install it, with `make` available:

```sh
cd perl
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make test
make install
```

Add the library directory of the installation to `PERL5LIB`.
The tests need Test2::V0. The module itself does not need it.

The import line names each function that you want. Nothing is exported by default:

```perl
use Math::RiceMath::EllipticModular qw(ellipk);
```

## Quick start

This program gets results and shows one error. It is `perl/examples/example.pl`. Run it with the command in Install.

```perl
package main;

use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipk jacobi_sn_cn_dn nome klein_j reduce_tau);

my $complex = Math::RiceMath::EllipticModular->Complex;
my $error   = Math::RiceMath::EllipticModular->Error;

printf "ellipk(0.5) = %.12f\n", ellipk(0.5);

my ( $sn, $cn, $dn ) = jacobi_sn_cn_dn( 0.5, 0.5 );
printf "sn, cn, dn = %.9f %.9f %.9f\n", $sn, $cn, $dn;

printf "nome(0.5) = %.12f\n", nome(0.5);

my $j = klein_j( $complex->new( 0, 1 ) );
printf "klein_j(i) = %.6f %+.6fi\n", $j->re, $j->im;

my $reduced = reduce_tau( $complex->new( 2.25, 1 ) );
printf "reduce_tau(2.25 + i) is a %s\n", ref $reduced;

my $ok = eval { ellipk(2); 1 };
if ( !$ok && ref $@ && $@->isa($error) ) {
    printf "error kind %s: %s\n", $@->kind, $@->message;
}

1;
```


<!-- expected output of perl/examples/example.pl -->
```text
ellipk(0.5) = 1.854074677301
sn, cn, dn = 0.470750474 0.882266395 0.942972426
nome(0.5) = 0.043213918264
klein_j(i) = 1728.000000 +0.000000i
reduce_tau(2.25 + i) is a Math::RiceMath::EllipticModular::ModularGroup::Reduced
error kind InvalidInput: invalid input m: outside the domain of the function
```

## Functions

Arguments are in call order. Real values are Perl numbers. Complex values are `Math::RiceMath::EllipticModular::Complex` objects: make one with `$class->new($re, $im)`, where `$class` is `Math::RiceMath::EllipticModular->Complex`, and read it with `->re` and `->im`.
Tuple results are Perl lists: call them in list context. The parameter is **m = k squared**, not the modulus k. Angles are in radians. All numeric inputs must be finite.
The class names `Error`, `Complex` and `Complete` are also exportable. Each example below runs after the line `use 5.020; use strict; use warnings;`, which is not repeated. A line that starts with `# =>` is the printed output.

- Integrals: [`ellipk`](#ellipk), [`ellipe`](#ellipe), [`ellipf`](#ellipf), [`ellipe_incomplete`](#ellipe_incomplete), [`ellippi`](#ellippi), [`ellippi_incomplete`](#ellippi_incomplete), [`carlson_rf`](#carlson_rf), [`carlson_rd`](#carlson_rd), [`carlson_rc`](#carlson_rc), [`carlson_rj`](#carlson_rj), [`carlson_rg`](#carlson_rg)
- Nome: [`nome`](#nome), [`parameter_from_nome`](#parameter_from_nome)
- Jacobi: [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn), [`jacobi_sn`](#jacobi_sn), [`jacobi_cn`](#jacobi_cn), [`jacobi_dn`](#jacobi_dn), [`jacobi_am`](#jacobi_am), [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m), [`jacobi_sn_any_m`](#jacobi_sn_any_m), [`jacobi_cn_any_m`](#jacobi_cn_any_m), [`jacobi_dn_any_m`](#jacobi_dn_any_m), [`jacobi_arcsn`](#jacobi_arcsn), [`jacobi_arccn`](#jacobi_arccn), [`jacobi_arcdn`](#jacobi_arcdn), [`jacobi_epsilon`](#jacobi_epsilon), [`jacobi_zeta`](#jacobi_zeta), [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex), [`jacobi_sn_complex`](#jacobi_sn_complex), [`jacobi_cn_complex`](#jacobi_cn_complex), [`jacobi_dn_complex`](#jacobi_dn_complex)
- Theta: [`theta1`](#theta1), [`theta2`](#theta2), [`theta3`](#theta3), [`theta4`](#theta4), [`theta1_prime`](#theta1_prime), [`theta2_prime`](#theta2_prime), [`theta3_prime`](#theta3_prime), [`theta4_prime`](#theta4_prime), [`theta_tau`](#theta_tau)
- Modular: [`dedekind_eta`](#dedekind_eta), [`eisenstein_e2`](#eisenstein_e2), [`eisenstein_e4`](#eisenstein_e4), [`eisenstein_e6`](#eisenstein_e6), [`modular_discriminant`](#modular_discriminant), [`klein_j`](#klein_j), [`reduce_tau`](#reduce_tau), [`Reduced::automorphy_factor`](#reducedautomorphy_factor)
- Weierstrass: [`weierstrass_g2`](#weierstrass_g2), [`weierstrass_g3`](#weierstrass_g3), [`weierstrass_p`](#weierstrass_p), [`weierstrass_p_prime`](#weierstrass_p_prime), [`weierstrass_zeta`](#weierstrass_zeta), [`weierstrass_sigma`](#weierstrass_sigma)

### `ellipk`
**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

- **Call:** `my $k = ellipk($m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |
- **Result:** Number. Greater than 0. It is pi/2 when `m` is 0.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. K(1) is infinite. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Arithmetic-geometric mean (AGM).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellipk);
printf "%.12f\n", ellipk(0.5);
# => 1.854074677301
```
### `ellipe`
**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

- **Call:** `my $e = ellipe($m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |
- **Result:** Number. It is pi/2 when `m` is 0 and 1 when `m` is 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** AGM with a running sum.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellipe);
printf "%.12f\n", ellipe(0.5);
# => 1.350643881048
```
### `ellipf`
**In plain words:** Gives the incomplete elliptic integral of the first kind, F(phi given m). You need it for an arc of an ellipse that is not a full quarter.

- **Call:** `my $v = ellipf($phi, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter | finite, at most 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Carlson RF, with a shift by whole half turns.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellipf);
printf "%.12f\n", ellipf(0.5, 0.5);
# => 0.510467135628
```
### `ellipe_incomplete`
**In plain words:** Gives the incomplete elliptic integral of the second kind, E(phi given m). You need it for the length of a part of an ellipse.

- **Call:** `my $v = ellipe_incomplete($phi, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Carlson RF and RD.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellipe_incomplete);
printf "%.12f\n", ellipe_incomplete(0.5, 0.5);
# => 0.489910959793
```
### `ellippi`
**In plain words:** Gives the complete elliptic integral of the third kind, Pi(n given m).

- **Call:** `my $v = ellippi($n, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | none | characteristic | finite, n < 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Carlson RF and RJ.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellippi);
printf "%.12f\n", ellippi(0.25, 0.5);
# => 2.167619360767
```
### `ellippi_incomplete`
**In plain words:** Gives the incomplete elliptic integral of the third kind, Pi(n; phi given m).

- **Call:** `my $v = ellippi_incomplete($n, $phi, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | none | characteristic | finite |
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Carlson RF and RJ.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(ellippi_incomplete);
printf "%.12f\n", ellippi_incomplete(0.25, 0.5, 0.5);
# => 0.521123122664
```
### `carlson_rf`
**In plain words:** Gives the Carlson symmetric integral RF. You need it as a building block for the other elliptic integrals.

- **Call:** `my $v = carlson_rf($x, $y, $z);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Duplication (repeated averaging).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(carlson_rf);
printf "%.12f\n", carlson_rf(1, 2, 3);
# => 0.726945935469
```
### `carlson_rd`
**In plain words:** Gives the Carlson symmetric integral RD. You need it as a building block for the other elliptic integrals.

- **Call:** `my $v = carlson_rd($x, $y, $z);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Duplication (repeated averaging).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(carlson_rd);
printf "%.12f\n", carlson_rd(1, 2, 3);
# => 0.290460281029
```
### `carlson_rc`
**In plain words:** Gives the Carlson degenerate integral RC. You need it when two of the three arguments of RF are equal.

- **Call:** `my $v = carlson_rc($x, $y);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0 |
| `y` | number | none | argument | finite, not 0; a negative y gives the principal value |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Duplication (repeated averaging).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(carlson_rc);
printf "%.12f\n", carlson_rc(1, 2);
# => 0.785398163397
```
### `carlson_rj`
**In plain words:** Gives the Carlson symmetric integral RJ. You need it as a building block for the third-kind integrals.

- **Call:** `my $v = carlson_rj($x, $y, $z, $p);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |
| `p` | number | none | argument | finite, not 0 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Duplication (repeated averaging).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(carlson_rj);
printf "%.12f\n", carlson_rj(1, 2, 3, 4);
# => 0.239848099750
```
### `carlson_rg`
**In plain words:** Gives the Carlson symmetric integral RG. You need it as a building block for the other elliptic integrals.

- **Call:** `my $v = carlson_rg($x, $y, $z);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** A sum of RF and RD terms.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(carlson_rg);
printf "%.12f\n", carlson_rg(1, 2, 3);
# => 1.401847099991
```
### `nome`
**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

- **Call:** `my $q = nome($m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Series for m up to one half, and the complementary parameter above that.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(nome);
printf "%.12f\n", nome(0.5);
# => 0.043213918264
```
### `parameter_from_nome`
**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

- **Call:** `my $m = parameter_from_nome($q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | none | nome | finite, 0 to 1 |
- **Result:** Number `m` from 0 to 1. A `q` of 0.9 or more rounds to 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Ratio of theta series, then Newton steps.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(parameter_from_nome);
printf "%.12f\n", parameter_from_nome(0.043213918264);
# => 0.500000000002
```
### `jacobi_sn_cn_dn`
**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

- **Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** List of three numbers: sn, cn, dn. Call in list context.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** AGM descent (Landen steps), then a back-step.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn);
my ($sn, $cn, $dn) = jacobi_sn_cn_dn(0.5, 0.5);
printf "%.9f %.9f %.9f\n", $sn, $cn, $dn;
# => 0.470750474 0.882266395 0.942972426
```
### `jacobi_sn`
**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

- **Call:** `my $v = jacobi_sn($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number: number sn(u given m), from -1 to 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** The same AGM descent as `jacobi_sn_cn_dn`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn);
printf "%.9f\n", jacobi_sn(0.5, 0.5);
# => 0.470750474
```
### `jacobi_cn`
**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

- **Call:** `my $v = jacobi_cn($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number: number cn(u given m), from -1 to 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** The same AGM descent as `jacobi_sn_cn_dn`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn);
printf "%.9f\n", jacobi_cn(0.5, 0.5);
# => 0.882266395
```
### `jacobi_dn`
**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

- **Call:** `my $v = jacobi_dn($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number: number dn(u given m), at most 1.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** The same AGM descent as `jacobi_sn_cn_dn`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn);
printf "%.9f\n", jacobi_dn(0.5, 0.5);
# => 0.942972426
```
### `jacobi_am`
**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

- **Call:** `my $a = jacobi_am($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number: the amplitude, in radian. It keeps growing with `u`.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Arc tangent of sn and cn, with the turns counted.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_am);
printf "%.9f\n", jacobi_am(0.5, 0.5);
# => 0.490141205
```
### `jacobi_sn_cn_dn_any_m`
**In plain words:** Gives sn, cn and dn for any finite `m`, in one call.

- **Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn_any_m($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |
- **Result:** List of three numbers: sn, cn, dn. Call in list context.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** A transformation of `m` to the range 0 to 1.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_any_m);
my ($sn, $cn, $dn) = jacobi_sn_cn_dn_any_m(0.5, 1.5);
printf "%.9f %.9f %.9f\n", $sn, $cn, $dn;
# => 0.453527910 0.891242074 0.831545941
```
### `jacobi_sn_any_m`
**In plain words:** Gives the Jacobi function sn for any finite `m`, also below 0 and above 1.

- **Call:** `my $v = jacobi_sn_any_m($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** A transformation of `m` to the range 0 to 1.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_any_m);
printf "%.9f\n", jacobi_sn_any_m(0.5, 1.5);
# => 0.453527910
```
### `jacobi_cn_any_m`
**In plain words:** Gives the Jacobi function cn for any finite `m`, also below 0 and above 1.

- **Call:** `my $v = jacobi_cn_any_m($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** A transformation of `m` to the range 0 to 1.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn_any_m);
printf "%.9f\n", jacobi_cn_any_m(0.5, 1.5);
# => 0.891242074
```
### `jacobi_dn_any_m`
**In plain words:** Gives the Jacobi function dn for any finite `m`, also below 0 and above 1.

- **Call:** `my $v = jacobi_dn_any_m($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** A transformation of `m` to the range 0 to 1.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn_any_m);
printf "%.9f\n", jacobi_dn_any_m(0.5, 1.5);
# => 0.831545941
```
### `jacobi_arcsn`
**In plain words:** Gives the principal inverse of the Jacobi function sn. You need it to find `u` from a known value.

- **Call:** `my $u = jacobi_arcsn($x, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | x from -1 to 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number `u` in the range [-K, K] (K is the complete integral ellipk(m)).
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Carlson RF.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_arcsn);
printf "%.9f\n", jacobi_arcsn(0.5, 0.5);
# => 0.535622733
```
### `jacobi_arccn`
**In plain words:** Gives the principal inverse of the Jacobi function cn. You need it to find `u` from a known value.

- **Call:** `my $u = jacobi_arccn($x, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | x from -1 to 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number `u` in the range [0, 2K] (K is the complete integral ellipk(m)).
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Carlson RF.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_arccn);
printf "%.9f\n", jacobi_arccn(0.5, 0.5);
# => 1.142429058
```
### `jacobi_arcdn`
**In plain words:** Gives the principal inverse of the Jacobi function dn. You need it to find `u` from a known value.

- **Call:** `my $u = jacobi_arcdn($x, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | sqrt(1-m) <= x <= 1, and 0 < m <= 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number `u` in the range [0, K] (K is the complete integral ellipk(m)).
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Carlson RF.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_arcdn);
printf "%.9f\n", jacobi_arcdn(0.9, 0.5);
# => 0.688792792
```
### `jacobi_epsilon`
**In plain words:** Gives E(am(u given m) given m), the Jacobi epsilon function.

- **Call:** `my $v = jacobi_epsilon($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** Carlson integrals with whole periods taken out.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_epsilon);
printf "%.9f\n", jacobi_epsilon(0.5, 0.5);
# => 0.480625146
```
### `jacobi_zeta`
**In plain words:** Gives the Jacobi zeta function Z(u given m).

- **Call:** `my $v = jacobi_zeta($u, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** Number.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- **Method:** epsilon(u) - E(m) u / K(m).
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_zeta);
printf "%.9f\n", jacobi_zeta(0.5, 0.5);
# => 0.116388501
```
### `jacobi_sn_cn_dn_complex`
**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

- **Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn_complex($z, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** List of three `Complex` objects: sn, cn, dn.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** Addition formula over a real and an imaginary part.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_complex);
my $c = Math::RiceMath::EllipticModular->Complex;
my ($sn) = jacobi_sn_cn_dn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $sn->re, $sn->im;
# => 0.489963904 +0.209795505i
```
### `jacobi_sn_complex`
**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

- **Call:** `my $v = jacobi_sn_complex($z, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** The same method as `jacobi_sn_cn_dn_complex`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_complex);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_sn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.489963904 +0.209795505i
```
### `jacobi_cn_complex`
**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

- **Call:** `my $v = jacobi_cn_complex($z, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** The same method as `jacobi_sn_cn_dn_complex`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn_complex);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_cn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.903816538 -0.113731295i
```
### `jacobi_dn_complex`
**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

- **Call:** `my $v = jacobi_dn_complex($z, $m);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** The same method as `jacobi_sn_cn_dn_complex`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn_complex);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_dn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.951259143 -0.054029559i
```
### `theta1`
**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

- **Call:** `my $t = theta1($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Power series in the nome `q`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta1);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta1($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 0.353519332 +0.117863604i
```
### `theta2`
**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

- **Call:** `my $t = theta2($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Power series in the nome `q`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta2);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta2($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 1.318908313 -0.052397308i
```
### `theta3`
**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

- **Call:** `my $t = theta3($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Power series in the nome `q`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta3);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta3($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 1.338012245 -0.046698857i
```
### `theta4`
**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

- **Call:** `my $t = theta4($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Power series in the nome `q`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta4);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta4($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 0.664494858 +0.044248699i
```
### `theta1_prime`
**In plain words:** Gives the derivative of theta1 with respect to z.

- **Call:** `my $t = theta1_prime($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Term-by-term derivative of the power series.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta1_prime);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta1_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 1.179882000 -0.001528660i
```
### `theta2_prime`
**In plain words:** Gives the derivative of theta2 with respect to z.

- **Call:** `my $t = theta2_prime($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Term-by-term derivative of the power series.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta2_prime);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta2_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => -0.529134108 -0.158384290i
```
### `theta3_prime`
**In plain words:** Gives the derivative of theta3 with respect to z.

- **Call:** `my $t = theta3_prime($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Term-by-term derivative of the power series.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta3_prime);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta3_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => -0.473682808 -0.134840073i
```
### `theta4_prime`
**In plain words:** Gives the derivative of theta4 with respect to z.

- **Call:** `my $t = theta4_prime($z, $q);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.
- **Method:** Term-by-term derivative of the power series.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta4_prime);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta4_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
# => 0.447888204 +0.131029787i
```
### `theta_tau`
**In plain words:** Gives all four theta values for a `tau`, also when the nome is large.

- **Call:** `my ($t1, $t2, $t3, $t4) = theta_tau($z, $tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** List of four `Complex` objects: theta1 to theta4.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** Modular transformations, then the nome series.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(theta_tau);
my $c = Math::RiceMath::EllipticModular->Complex;
my ($t1) = theta_tau($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $t1->re, $t1->im;
# => 0.224686337 +0.092225848i
```
### `dedekind_eta`
**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

- **Call:** `my $v = dedekind_eta($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object: Dedekind eta.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(dedekind_eta);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = dedekind_eta($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.729844359 +0.018883193i
```
### `eisenstein_e2`
**In plain words:** Gives the quasi-modular Eisenstein series E2.

- **Call:** `my $v = eisenstein_e2($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e2);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.989674054 -0.007517033i
```
### `eisenstein_e4`
**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

- **Call:** `my $v = eisenstein_e4($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object: Eisenstein E4.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e4);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e4($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 1.103384897 +0.075558023i
```
### `eisenstein_e6`
**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

- **Call:** `my $v = eisenstein_e6($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object: Eisenstein E6.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e6);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e6($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.781840911 -0.161937104i
```
### `modular_discriminant`
**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

- **Call:** `my $v = modular_discriminant($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object: discriminant.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(modular_discriminant);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = modular_discriminant($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.000427879 +0.000305991i
```
### `klein_j`
**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

- **Call:** `my $v = klein_j($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object: Klein j.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(klein_j);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = klein_j($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 2352.654261183 -1038.509453250i
```
### `reduce_tau`
**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

- **Call:** `my $r = reduce_tau($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Math::RiceMath::EllipticModular::ModularGroup::Reduced` object. Accessors: `tau` (a `Complex` object), `a`, `b`, `c`, `d` (whole numbers) and `eta_root` (whole number, 0 to 23).
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value. The point is too far from the origin for exact whole-number steps. `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- **Method:** Shifts and inverts `tau` until it lies in the fundamental domain.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(reduce_tau);
my $c = Math::RiceMath::EllipticModular->Complex;
my $r = reduce_tau($c->new(2.25, 1));
printf "%d %d %d %d %d\n", $r->a, $r->b, $r->c, $r->d, $r->eta_root;
printf "%.6f %+.6fi\n", $r->tau->re, $r->tau->im;
# => 1 -2 0 1 22
# => 0.250000 +1.000000i
```
### `Reduced::automorphy_factor`
**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

- **Call:** `my $f = $r->automorphy_factor($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | the original point given to `reduce_tau` | both parts finite |
- **Result:** A `Complex` object: c*tau + d.
- **Errors:** No error for a finite `tau`.
- **Method:** Computes c*tau + d with one rounding in the real part.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(reduce_tau);
my $c = Math::RiceMath::EllipticModular->Complex;
my $t = $c->new(2.25, 1);
my $f = reduce_tau($t)->automorphy_factor($t);
printf "%.6f %+.6fi\n", $f->re, $f->im;
# => 1.000000 +0.000000i
```
### `weierstrass_g2`
**In plain words:** Gives the lattice invariant g2 of the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_g2($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Eisenstein series E4 or E6 with a scale factor.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_g2);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_g2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 143.306293222 +9.813384481i
```
### `weierstrass_g3`
**In plain words:** Gives the lattice invariant g3 of the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_g3($tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Eisenstein series E4 or E6 with a scale factor.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_g3);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_g3($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 222.712119334 -46.128765036i
```
### `weierstrass_p`
**In plain words:** Gives the Weierstrass function p for the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_p($z, $tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Theta functions of the lattice.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_p);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_p($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 8.572217737 -5.442989228i
```
### `weierstrass_p_prime`
**In plain words:** Gives the derivative of p with respect to z for the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_p_prime($z, $tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Theta functions of the lattice.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_p_prime);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_p_prime($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => -31.140759444 +54.792512995i
```
### `weierstrass_zeta`
**In plain words:** Gives the Weierstrass zeta function for the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_zeta($z, $tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Theta functions of the lattice.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_zeta);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_zeta($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 2.961035419 -1.070657982i
```
### `weierstrass_sigma`
**In plain words:** Gives the Weierstrass sigma function, scaled so that sigma(z) is close to z near 0 for the lattice with periods 1 and `tau`.

- **Call:** `my $v = weierstrass_sigma($z, $tau);`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |
- **Result:** A `Complex` object.
- **Errors:** `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0. `NoValue`: the result is a pole or is not finite. Move the input away from the pole. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Method:** Theta functions of the lattice.
- **Example:**
```perl
use Math::RiceMath::EllipticModular qw(weierstrass_sigma);
my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_sigma($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
# => 0.300244257 +0.098041555i
```

## Curve and L-series functions

The short model is y squared = x cubed + a x + b. Points are array references
`[$x, $y]`, with `undef` for infinity. Field calls require a prime 5 <= p < 2^62
and nonsingular signed 64-bit coefficients. Exact invariants use core Math::BigInt.
Invalid domains throw `InvalidInput`, overflow throws `NoValue`, and an
unresolved point count throws `NoConvergence`. Inputs are not modified.

| Function | Call and result |
| --- | --- |
| [`curve_discriminant`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_discriminant) | `curve_discriminant($a, $b)`. Exact discriminant -16 (4 a^3 + 27 b^2), returned as a Math::BigInt. |
| [`curve_j_invariant`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_j_invariant) | `curve_j_invariant($a, $b)`. The j-invariant as a double. |
| [`curve_j_invariant_fraction`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_j_invariant_fraction) | `curve_j_invariant_fraction($a, $b)`. A list (numerator, denominator) of Math::BigInt values, reduced with positive denominator. |
| [`curve_is_prime`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_is_prime) | `curve_is_prime($n)`. True exactly for primes in the unsigned 64-bit range; Miller and Rabin with twelve fixed witnesses. |
| [`curve_is_on_curve`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_is_on_curve) | `curve_is_on_curve($a, $b, $p, $point)`. True for a reduced affine point on the curve, or infinity. |
| [`curve_neg`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_neg) | `curve_neg($a, $b, $p, $point)`. The negative of the point. |
| [`curve_add`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_add) | `curve_add($a, $b, $p, $left, $right)`. The sum of two points, by the chord and tangent formulas. |
| [`curve_double`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_double) | `curve_double($a, $b, $p, $point)`. Twice the point. |
| [`curve_scalar_mul`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_scalar_mul) | `curve_scalar_mul($a, $b, $p, $point, $k)`. The point k P for an unsigned 64-bit scalar. |
| [`curve_point_count`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_point_count) | `curve_point_count($a, $b, $p)`. The number of points including infinity: Legendre sum through p = 4096, baby and giant steps above it. |
| [`curve_point_count_legendre`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_point_count_legendre) | `curve_point_count_legendre($a, $b, $p)`. The number of points from the Legendre symbol sum; linear in p times the exponentiation cost. |
| [`curve_point_count_bsgs`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_point_count_bsgs) | `curve_point_count_bsgs($a, $b, $p)`. The number of points by baby and giant steps in the Hasse interval, filtered with the quadratic twist. Below p = 101 it uses the Legendre sum. |
| [`curve_point_count_work_len`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#curve_point_count_work_len) | `curve_point_count_work_len($p)`. The C-compatible number of scratch values, floor(sqrt(4 (floor(sqrt(p)) + 1) + 1) / 2) + 1. Perl count functions allocate their own arrays. |
| [`frobenius_trace`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#frobenius_trace) | `frobenius_trace($p, $count)`. The trace p + 1 - count, checked against the Hasse bound. |
| [`sato_tate_angle`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#sato_tate_angle) | `sato_tate_angle($a_p, $p)`. The angle acos(a_p / (2 sqrt(p))) in radians. |
| [`euler_factor`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#euler_factor) | `euler_factor($a_p, $p, $good, $s)`. The reciprocal of 1 - a_p p^(-s) + p^(1 - 2s); the last term is omitted when good is 0. |
| [`l_coefficients`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#l_coefficients) | `l_coefficients($ap, $bad)`. An array reference of a(1) through a(M), from equal-length trace and bad-prime array references. Index p - 1 holds a_p and the flag 0 or 1. Composite entries are ignored. Supply traces at 2, 3 and all bad primes. |
| [`l_series`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#l_series) | `l_series($coeffs, $s)`. A hash reference with value and tail_bound for the finite sum of a_n n^(-s), s > 3/2. The tail is infinite through s = 11/6. Above it, the bound follows the existing unproved divisor estimate 1.54 n^(1/3). |
| [`l_value_at_1`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#l_value_at_1) | `l_value_at_1($coeffs, $conductor, $root_number)`. A hash reference with value and tail_bound for the exponentially weighted sum at 1; 1 <= conductor <= 2^53, root_number is 1 or -1. The tail follows the existing coefficient estimate; root -1 gives zero. |
| [`reduce_max_steps`](https://metacpan.org/pod/Math::RiceMath::EllipticModular#reduce_max_steps) | `reduce_max_steps()`. The iteration limit used by reduce_tau, currently 1000. |

## Numbers with an uncertainty

See the [guide on numbers with an uncertainty](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/guide/numbers-with-an-uncertainty.md) for an example in each language.

Plain calls do not change.

Any argument of a real function can be a record `{ value => ..., std_dev => ... }`, mixed with plain numbers.

```perl
my $k = ellipk(0.5);                                   # plain call
my $r = ellipk( { value => 0.5, std_dev => 0.01 } );   # uncertain call
# $r->{value}, $r->{std_dev}, $r->{gradient}, $r->{warnings}, $r->{unavailable}
```

- The inputs count as independent. Where they are not, use the gradient with your own correlation.
- A plain number counts as exact. A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.
- When the nominal value plus or minus 2 standard deviations leaves the range of an input, the call uses `carp` and `warnings` names the input.
- An output with no uncertain value is `undef`; `unavailable` maps its name to the reason.
- An `Uncertain` object of the RiceMath uncertain library gives an error: its correlations would be lost.
- The gradient comes from numeric differences of the plain function.
- Functions with a Complex argument are not in scope.

## Errors

Each failure throws an object that derives from `Math::RiceMath::EllipticModular::Error`. Catch it with `eval`. Save `$@` at once, before another `eval` can change it. Use `->isa($error_class)` to tell a library error from another exception.

- Fields, read with methods: `->kind` (the variant name), `->message` (the display text, also the string value), `->name` (the input that failed, where one applies), `->reason` (the cause, in words).
- `InvalidInput`: an input is not finite or is outside the domain, for example m > 1 for K.
- `Unsupported`: a valid domain beyond a supported limit, for example 0.6 < abs(q) < 1 in the nome-based theta functions.
- `NoValue`: a pole or a result that is not finite, for example K(1).
- `NoConvergence`: an iteration reached its limit before its stop rule was met.
- Each variant is also a subclass, for example `Math::RiceMath::EllipticModular::Error::InvalidInput`.

## Number types

- Real values are Perl numbers: double precision on a normal Perl.
- Complex values are `Complex` objects with a real and an imaginary part.
- `reduce_tau` gives whole numbers `a`, `b`, `c`, `d` and `eta_root`.
- This module has no single-precision mode. Other language pages describe `f32`. It does not apply here.

## Accuracy

The Perl tests compare each function with stored reference values. They use the same values and tolerances as the Rust library. Every test passes. The largest error is set by those tolerances. Perl uses its own `sin`, `cos`, `exp` and `atan2`, so a result can differ in the last digits between platforms.

## Release notes

Newest first. These are the changes that a Perl user can see.

- **Unreleased:** This page has one section for each function. The module is on CPAN as version 0.1.2. Install it with `cpanm Math::RiceMath::EllipticModular`.
- **0.1.2 (the version in the repository):** The module has the functions above, the `Complex` and error classes, and a runnable example. It needs Perl 5.20 or newer.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.d/_frame.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

These notes are for people who work on the module.

- It is a pure-Perl port: no compiler, no Rust and no foreign-function interface. It uses the native floating-point numbers of Perl.
- The reference-value tests need the `tests/fixtures/` folder, so run them from a full checkout. A distribution tarball does not hold those files or this page. For class methods, read the module POD with `perldoc`.
- Run `nice -n 10 tools/gate.sh` from the repository root. Its Perl steps are `perl -c` and `podchecker` on every file, `perlcritic --profile perl/.perlcriticrc` at severity 3 (an exception needs `## no critic (Policy::Name) -- reason`), `perltidy --profile=perl/.perltidyrc -st` (output must match), and `prove -I perl/lib -r perl/t` with Test2::V0. The gate reports skipped checks when optional tools are missing.
- Focused run: `prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t`.
- `20-docs.t` compares the first Perl block of the quick start byte for byte with the script, checks each output line with its document line number, and runs every example block of this page, comparing its output with the `# =>` lines.
- `21-dist.t` copies the tree to a temporary directory outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, checks for a nonempty tarball and cleans up. It skips with a reason when `make` is missing.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
