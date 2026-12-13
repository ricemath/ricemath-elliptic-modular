# Math::RiceMath::EllipticModular, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This Perl module calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the module a number. It gives back the value, or a clear error when the input is not valid.
The module is pure Perl. It needs no compiler and no other module.

## Install

The module is in this repository. It is in no package registry (it is not on CPAN). Build it from a checkout.

- **Supported Perl:** Perl 5.20 or newer. The module uses only the Perl core.
- **Platforms:** any platform that has Perl. The code is pure Perl.
- **Run from a checkout:** go to the repository root and run the example directly.

```sh
perl -I perl/lib perl/examples/example.pl
```

- **Install on your computer:** you need `make`.

```sh
cd perl
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make test
make install
```

Add the library directory of the installation (for example `$HOME/perl5/lib/perl5`) to `PERL5LIB`.
The tests need `Test2::V0`. The module does not need it to run.

The import line names the functions that you want: `use Math::RiceMath::EllipticModular qw(ellipk);`. The module exports nothing by default.

Arguments are in call order. Real arguments and results are Perl numbers.
Complex arguments and results are `Math::RiceMath::EllipticModular::Complex` objects.
The parameter is **m = k^2**, not the modulus k. Angles are in radians.
All numeric inputs must be finite, including both parts of a complex input.

## Quick start

This program gets a result and then shows an error. It is `perl/examples/example.pl`.
Run it with `perl -I perl/lib perl/examples/example.pl` from the repository root.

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

This table is the index. Each function has its own section below.
The module also has three class-name functions: `Error`, `Complex` and `Complete`.
They return the name of the class or module, so you can write `Math::RiceMath::EllipticModular->Complex`.

| Function | Arguments | Result | Section |
|---|---|---|---|
| `Error` | none | Base error class name. | [Errors](#errors) |
| `Complex` | none | Complex class name. | [Number types](#number-types) |
| `Complete` | none | Complete/incomplete integral module name. | [Number types](#number-types) |
| `ellipk` | m | A Perl number, no unit. | [details](#ellipk) |
| `ellipe` | m | A Perl number, no unit. | [details](#ellipe) |
| `carlson_rf` | x, y, z | A Perl number, no unit. | [details](#carlson_rf) |
| `carlson_rd` | x, y, z | A Perl number, no unit. | [details](#carlson_rd) |
| `carlson_rc` | x, y | A Perl number, no unit. | [details](#carlson_rc) |
| `carlson_rj` | x, y, z, p | A Perl number, no unit. | [details](#carlson_rj) |
| `carlson_rg` | x, y, z | A Perl number, no unit. | [details](#carlson_rg) |
| `ellipf` | phi, m | A Perl number, no unit. | [details](#ellipf) |
| `ellipe_incomplete` | phi, m | A Perl number, no unit. | [details](#ellipe_incomplete) |
| `ellippi` | n, m | A Perl number, no unit. | [details](#ellippi) |
| `ellippi_incomplete` | n, phi, m | A Perl number, no unit. | [details](#ellippi_incomplete) |
| `nome` | m | A Perl number, no unit. | [details](#nome) |
| `parameter_from_nome` | q | A Perl number, no unit. | [details](#parameter_from_nome) |
| `jacobi_sn_cn_dn` | u, m | A list of three Perl numbers: sn, cn and dn. | [details](#jacobi_sn_cn_dn) |
| `jacobi_sn` | u, m | A Perl number, no unit. | [details](#jacobi_sn) |
| `jacobi_cn` | u, m | A Perl number, no unit. | [details](#jacobi_cn) |
| `jacobi_dn` | u, m | A Perl number, no unit. | [details](#jacobi_dn) |
| `jacobi_am` | u, m | A Perl number, no unit. | [details](#jacobi_am) |
| `jacobi_sn_cn_dn_any_m` | u, m | A list of three Perl numbers: sn, cn and dn. | [details](#jacobi_sn_cn_dn_any_m) |
| `jacobi_sn_any_m` | u, m | A Perl number, no unit. | [details](#jacobi_sn_any_m) |
| `jacobi_cn_any_m` | u, m | A Perl number, no unit. | [details](#jacobi_cn_any_m) |
| `jacobi_dn_any_m` | u, m | A Perl number, no unit. | [details](#jacobi_dn_any_m) |
| `jacobi_arcsn` | x, m | A Perl number, no unit. | [details](#jacobi_arcsn) |
| `jacobi_arccn` | x, m | A Perl number, no unit. | [details](#jacobi_arccn) |
| `jacobi_arcdn` | x, m | A Perl number, no unit. | [details](#jacobi_arcdn) |
| `jacobi_epsilon` | u, m | A Perl number, no unit. | [details](#jacobi_epsilon) |
| `jacobi_zeta` | u, m | A Perl number, no unit. | [details](#jacobi_zeta) |
| `jacobi_sn_cn_dn_complex` | z, m | A list of three `Complex` objects: sn, cn and dn. | [details](#jacobi_sn_cn_dn_complex) |
| `jacobi_sn_complex` | z, m | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#jacobi_sn_complex) |
| `jacobi_cn_complex` | z, m | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#jacobi_cn_complex) |
| `jacobi_dn_complex` | z, m | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#jacobi_dn_complex) |
| `theta1` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta1) |
| `theta1_prime` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta1_prime) |
| `theta2` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta2) |
| `theta2_prime` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta2_prime) |
| `theta3` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta3) |
| `theta3_prime` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta3_prime) |
| `theta4` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta4) |
| `theta4_prime` | z, q | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#theta4_prime) |
| `theta_tau` | z, tau | A list of four `Complex` objects: theta1, theta2, theta3 and theta4. | [details](#theta_tau) |
| `dedekind_eta` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#dedekind_eta) |
| `eisenstein_e2` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#eisenstein_e2) |
| `eisenstein_e4` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#eisenstein_e4) |
| `eisenstein_e6` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#eisenstein_e6) |
| `modular_discriminant` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#modular_discriminant) |
| `klein_j` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#klein_j) |
| `weierstrass_g2` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_g2) |
| `weierstrass_g3` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_g3) |
| `weierstrass_p` | z, tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_p) |
| `weierstrass_p_prime` | z, tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_p_prime) |
| `weierstrass_zeta` | z, tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_zeta) |
| `weierstrass_sigma` | z, tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#weierstrass_sigma) |
| `reduce_tau` | tau | A `Math::RiceMath::EllipticModular::ModularGroup::Reduced` object. | [details](#reduce_tau) |
| `Reduced::automorphy_factor` | tau | A `Math::RiceMath::EllipticModular::Complex` object. | [details](#reducedautomorphy_factor) |

The nome-based theta functions and their derivatives need abs(q) <= 0.6 and use q = exp(i pi tau) with the principal q^(1/4) branch.
`theta_tau` uses modular transformations and needs Im(tau) > 0. It also works with larger nomes.
All other `tau` functions need Im(tau) > 0 and use q = exp(2 pi i tau). The periods of the Weierstrass functions are 1 and tau.
Tuple results are Perl lists: call them in list context.
The module has no single-precision type. All Perl numbers are double precision.

### `ellipk`

- **In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.
- **Call:** `ellipk($m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellipk);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, and less than 1. |

- **Result:** A Perl number, no unit. It is pi/2 when `m` is 0.
- **Errors:** `InvalidInput` (name `m`): `m` is not finite or is more than 1. `NoValue`: `m` is 1, where K is infinite. Give `m` less than 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellipk);
printf "%.12f\n", ellipk(0.5);
```

```text
1.854074677301
```

- **Method:** It uses the arithmetic-geometric mean (AGM).

### `ellipe`

- **In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.
- **Call:** `ellipe($m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellipe);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite and not more than 1. |

- **Result:** A Perl number, no unit. It is pi/2 when `m` is 0 and 1 when `m` is 1.
- **Errors:** `InvalidInput` (name `m`): `m` is not finite or is more than 1. Give `m` not more than 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellipe);
printf "%.12f\n", ellipe(0.5);
```

```text
1.350643881048
```

- **Method:** It uses the arithmetic-geometric mean (AGM) with a running sum.

### `carlson_rf`

- **In plain words:** Gives the symmetric elliptic integral RF of Carlson. You need it as a base for the other elliptic integrals.
- **Call:** `carlson_rf($x, $y, $z)`. Import it with `use Math::RiceMath::EllipticModular qw(carlson_rf);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | Finite, 0 or more. |
| `y` | Perl number | none | A real input. | Finite, 0 or more. |
| `z` | Perl number | none | A real input. | Finite, 0 or more. At most one of x, y, z is 0. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(carlson_rf);
printf "%.12f\n", carlson_rf(1, 2, 3);
```

```text
0.726945935469
```

- **Method:** It uses the duplication method for Carlson's symmetric form RF.

### `carlson_rd`

- **In plain words:** Gives the symmetric elliptic integral RD of Carlson, the form that goes with the second kind. You need it for the second-kind integrals.
- **Call:** `carlson_rd($x, $y, $z)`. Import it with `use Math::RiceMath::EllipticModular qw(carlson_rd);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | Finite, 0 or more. |
| `y` | Perl number | none | A real input. | Finite, 0 or more. |
| `z` | Perl number | none | A real input. | Finite, more than 0. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(carlson_rd);
printf "%.12f\n", carlson_rd(1, 2, 3);
```

```text
0.290460281029
```

- **Method:** It uses the duplication method for Carlson's symmetric form RD.

### `carlson_rc`

- **In plain words:** Gives the degenerate Carlson integral RC, a form that needs only two inputs. You need it for inverse circular and hyperbolic functions.
- **Call:** `carlson_rc($x, $y)`. Import it with `use Math::RiceMath::EllipticModular qw(carlson_rc);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | Finite, 0 or more. |
| `y` | Perl number | none | A real input. | Finite and not 0. When y is less than 0, the result is the principal value. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(carlson_rc);
printf "%.12f\n", carlson_rc(1, 2);
```

```text
0.785398163397
```

- **Method:** It uses the duplication method for Carlson's degenerate form RC.

### `carlson_rj`

- **In plain words:** Gives the symmetric elliptic integral RJ of Carlson, the form that goes with the third kind. You need it for the third-kind integrals.
- **Call:** `carlson_rj($x, $y, $z, $p)`. Import it with `use Math::RiceMath::EllipticModular qw(carlson_rj);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | Finite, 0 or more. |
| `y` | Perl number | none | A real input. | Finite, 0 or more. |
| `z` | Perl number | none | A real input. | Finite, 0 or more. |
| `p` | Perl number | none | The fourth real input of RJ. | Finite and not 0. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(carlson_rj);
printf "%.12f\n", carlson_rj(1, 2, 3, 4);
```

```text
0.239848099750
```

- **Method:** It uses the duplication method for Carlson's symmetric form RJ.

### `carlson_rg`

- **In plain words:** Gives the symmetric elliptic integral RG of Carlson. You need it for the arc length of an ellipse and for the incomplete second-kind integral.
- **Call:** `carlson_rg($x, $y, $z)`. Import it with `use Math::RiceMath::EllipticModular qw(carlson_rg);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | Finite, 0 or more. |
| `y` | Perl number | none | A real input. | Finite, 0 or more. |
| `z` | Perl number | none | A real input. | Finite, 0 or more. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(carlson_rg);
printf "%.12f\n", carlson_rg(1, 2, 3);
```

```text
1.401847099991
```

- **Method:** It combines RF and RD in the standard identity for Carlson's RG.

### `ellipf`

- **In plain words:** Gives the incomplete elliptic integral of the first kind, F. You need it for the length of a part of an arc.
- **Call:** `ellipf($phi, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellipf);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | Perl number | radians | The amplitude angle. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite and not more than 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers `m` outside its domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellipf);
printf "%.12f\n", ellipf(0.5, 0.5);
```

```text
0.510467135628
```

- **Method:** It writes F as sin(phi) times Carlson RF.

### `ellipe_incomplete`

- **In plain words:** Gives the incomplete elliptic integral of the second kind, E. You need it for the arc length of a part of an ellipse.
- **Call:** `ellipe_incomplete($phi, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellipe_incomplete);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | Perl number | radians | The amplitude angle. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite and not more than 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers `m` outside its domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellipe_incomplete);
printf "%.12f\n", ellipe_incomplete(0.5, 0.5);
```

```text
0.489910959793
```

- **Method:** It writes E with Carlson RF and RD.

### `ellippi`

- **In plain words:** Gives the complete elliptic integral of the third kind, Pi. You need it for problems with a pole in the integrand.
- **Call:** `ellippi($n, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellippi);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | Perl number | none | The characteristic n of the third-kind integral. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite and not more than 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. The value is a pole when n = 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellippi);
printf "%.12f\n", ellippi(0.2, 0.5);
```

```text
2.092956582732
```

- **Method:** It writes Pi with Carlson RF and RJ.

### `ellippi_incomplete`

- **In plain words:** Gives the incomplete elliptic integral of the third kind, Pi. You need it for a part of an arc when the integrand has a pole.
- **Call:** `ellippi_incomplete($n, $phi, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(ellippi_incomplete);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | Perl number | none | The characteristic n of the third-kind integral. | Finite. |
| `phi` | Perl number | radians | The amplitude angle. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite and not more than 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `InvalidInput` also covers an input outside the domain. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(ellippi_incomplete);
printf "%.12f\n", ellippi_incomplete(0.2, 0.5, 0.5);
```

```text
0.518929368562
```

- **Method:** It writes Pi with Carlson RF and RJ.

### `nome`

- **In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.
- **Call:** `nome($m)`. Import it with `use Math::RiceMath::EllipticModular qw(nome);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit. It is 0 when `m` is 0 and 1 when `m` is 1.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(nome);
printf "%.12f\n", nome(0.5);
```

```text
0.043213918264
```

- **Method:** It forms q = exp(-pi K'/K) with the AGM.

### `parameter_from_nome`

- **In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.
- **Call:** `parameter_from_nome($q)`. Import it with `use Math::RiceMath::EllipticModular qw(parameter_from_nome);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | Perl number | none | The nome q. | Finite, from 0 to 1. A q of 0.9 or more gives 1. |

- **Result:** A Perl number, no unit. It is between 0 and 1.
- **Errors:** `InvalidInput` (name `q`): `q` is not finite or is outside [0, 1]. Give `q` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(parameter_from_nome);
printf "%.12f\n", parameter_from_nome(0.05);
```

```text
0.551870345467
```

- **Method:** It computes m = (theta2(q) / theta3(q))^4 from theta-null sums.

### `jacobi_sn_cn_dn`

- **In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.
- **Call:** `jacobi_sn_cn_dn($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A list of three Perl numbers: sn, cn and dn. Call it in list context.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn);
my @v = jacobi_sn_cn_dn(0.5, 0.5);
printf "%.9f %.9f %.9f\n", @v;
```

```text
0.470750474 0.882266395 0.942972426
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_sn`

- **In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.
- **Call:** `jacobi_sn($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn);
printf "%.12f\n", jacobi_sn(0.5, 0.5);
```

```text
0.470750473656
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_cn`

- **In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.
- **Call:** `jacobi_cn($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_cn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn);
printf "%.12f\n", jacobi_cn(0.5, 0.5);
```

```text
0.882266394890
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_dn`

- **In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.
- **Call:** `jacobi_dn($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_dn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn);
printf "%.12f\n", jacobi_dn(0.5, 0.5);
```

```text
0.942972425777
```

- **Method:** It uses the descending Landen transformation.

### `jacobi_am`

- **In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.
- **Call:** `jacobi_am($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_am);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit. The unit is radians. The value grows with `u` and does not jump.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_am);
printf "%.12f\n", jacobi_am(0.5, 0.5);
```

```text
0.490141205414
```

- **Method:** It follows the Landen steps and keeps the angle continuous.

### `jacobi_sn_cn_dn_any_m`

- **In plain words:** Gives sn, cn and dn for any finite `m`, also below 0 and above 1. You need it when `m` leaves the range of the basic Jacobi functions.
- **Call:** `jacobi_sn_cn_dn_any_m($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_any_m);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite. Any sign. |

- **Result:** A list of three Perl numbers: sn, cn and dn. Call it in list context.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_any_m);
my @v = jacobi_sn_cn_dn_any_m(0.5, -0.5);
printf "%.9f %.9f %.9f\n", @v;
```

```text
0.488139943 0.872765373 1.057894277
```

- **Method:** It maps `m` outside [0, 1] to [0, 1] with a standard modulus change, then uses the Landen transformation.

### `jacobi_sn_any_m`

- **In plain words:** Gives sn for any finite `m`, also below 0 and above 1. You need it when `m` leaves the range of the basic Jacobi functions.
- **Call:** `jacobi_sn_any_m($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn_any_m);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite. Any sign. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_any_m);
printf "%.12f\n", jacobi_sn_any_m(0.5, -0.5);
```

```text
0.488139943372
```

- **Method:** It maps `m` outside [0, 1] to [0, 1] with a standard modulus change, then uses the Landen transformation.

### `jacobi_cn_any_m`

- **In plain words:** Gives cn for any finite `m`, also below 0 and above 1. You need it when `m` leaves the range of the basic Jacobi functions.
- **Call:** `jacobi_cn_any_m($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_cn_any_m);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite. Any sign. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn_any_m);
printf "%.12f\n", jacobi_cn_any_m(0.5, -0.5);
```

```text
0.872765372643
```

- **Method:** It maps `m` outside [0, 1] to [0, 1] with a standard modulus change, then uses the Landen transformation.

### `jacobi_dn_any_m`

- **In plain words:** Gives dn for any finite `m`, also below 0 and above 1. You need it when `m` leaves the range of the basic Jacobi functions.
- **Call:** `jacobi_dn_any_m($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_dn_any_m);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite. Any sign. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput`: an input is not a finite number. Give finite numbers. `NoValue`: the result is infinite or not a number. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn_any_m);
printf "%.12f\n", jacobi_dn_any_m(0.5, -0.5);
```

```text
1.057894277401
```

- **Method:** It maps `m` outside [0, 1] to [0, 1] with a standard modulus change, then uses the Landen transformation.

### `jacobi_arcsn`

- **In plain words:** Gives the number u whose sn is `x`: the inverse of sn. You need it to find the argument that gives a known sn.
- **Call:** `jacobi_arcsn($x, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_arcsn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | From -1 to 1. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit. It lies in [-K, K].
- **Errors:** `InvalidInput`: `x` is outside [-1, 1], or `m` is outside [0, 1], or an input is not finite. Correct the input. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_arcsn);
printf "%.12f\n", jacobi_arcsn(0.5, 0.5);
```

```text
0.535622732805
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobi_arccn`

- **In plain words:** Gives the number u whose cn is `x`: the inverse of cn. You need it to find the argument that gives a known cn.
- **Call:** `jacobi_arccn($x, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_arccn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | From -1 to 1. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit. It lies in [0, 2K].
- **Errors:** `InvalidInput`: `x` is outside [-1, 1], or `m` is outside [0, 1], or an input is not finite. Correct the input. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_arccn);
printf "%.12f\n", jacobi_arccn(0.5, 0.5);
```

```text
1.142429058046
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobi_arcdn`

- **In plain words:** Gives the number u whose dn is `x`: the inverse of dn. You need it to find the argument that gives a known dn.
- **Call:** `jacobi_arcdn($x, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_arcdn);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | Perl number | none | A real input. | From sqrt(1 - m) to 1. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | More than 0 and not more than 1. |

- **Result:** A Perl number, no unit. It lies in [0, K].
- **Errors:** `InvalidInput`: `m` is 0 or outside (0, 1], or `x` is outside [sqrt(1 - m), 1], or an input is not finite. Correct the input. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_arcdn);
printf "%.12f\n", jacobi_arcdn(0.9, 0.5);
```

```text
0.688792792396
```

- **Method:** It writes the inverse as a Carlson integral.

### `jacobi_epsilon`

- **In plain words:** Gives the Jacobi epsilon function: the incomplete integral E taken at the Jacobi amplitude. You need it as a base for the Jacobi zeta function.
- **Call:** `jacobi_epsilon($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_epsilon);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_epsilon);
printf "%.12f\n", jacobi_epsilon(0.5, 0.5);
```

```text
0.480625145808
```

- **Method:** It computes E(am(u) given m) with the Jacobi amplitude and the incomplete integral E.

### `jacobi_zeta`

- **In plain words:** Gives the Jacobi zeta function. You need it in the theory of elliptic functions and in some orbit problems.
- **Call:** `jacobi_zeta($u, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_zeta);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | Perl number | none | The argument of the Jacobi function. | Finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A Perl number, no unit.
- **Errors:** `InvalidInput` (name `m`): `m` is outside [0, 1] or not finite. Give `m` from 0 to 1. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_zeta);
printf "%.12f\n", jacobi_zeta(0.5, 0.5);
```

```text
0.116388500547
```

- **Method:** It computes epsilon(u) - (E / K) * u.

### `jacobi_sn_cn_dn_complex`

- **In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.
- **Call:** `jacobi_sn_cn_dn_complex($z, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_complex);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A list of three `Complex` objects: sn, cn and dn. Call it in list context.
- **Errors:** `InvalidInput`: a part of `z` is not finite, or `m` is outside [0, 1]. Correct the input. `NoValue`: the result is not finite. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_complex);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my @w = jacobi_sn_cn_dn_complex($c->new(0.3, 0.2), 0.5);
printf "%.9f %+.9fi\n", $_->re, $_->im for @w;
```

```text
0.301848910 +0.188596677i
0.973588681 -0.058472025i
0.986438337 -0.028855175i
```

- **Method:** It builds the values from the theta functions of the nome of `m`.

### `jacobi_sn_complex`

- **In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.
- **Call:** `jacobi_sn_complex($z, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_sn_complex);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` is not finite, or `m` is outside [0, 1]. Correct the input. `NoValue`: the result is not finite. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_sn_complex);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = jacobi_sn_complex($c->new(0.3, 0.2), 0.5);
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.301848910 +0.188596677i
```

- **Method:** It builds the values from the theta functions of the nome of `m`.

### `jacobi_cn_complex`

- **In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.
- **Call:** `jacobi_cn_complex($z, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_cn_complex);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` is not finite, or `m` is outside [0, 1]. Correct the input. `NoValue`: the result is not finite. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_cn_complex);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = jacobi_cn_complex($c->new(0.3, 0.2), 0.5);
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.973588681 -0.058472025i
```

- **Method:** It builds the values from the theta functions of the nome of `m`.

### `jacobi_dn_complex`

- **In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.
- **Call:** `jacobi_dn_complex($z, $m)`. Import it with `use Math::RiceMath::EllipticModular qw(jacobi_dn_complex);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `m` | Perl number | none | The parameter m = k^2 (not the modulus k). | Finite, from 0 to 1. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` is not finite, or `m` is outside [0, 1]. Correct the input. `NoValue`: the result is not finite. `NoConvergence`: the iteration did not settle. Change the input slightly.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(jacobi_dn_complex);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = jacobi_dn_complex($c->new(0.3, 0.2), 0.5);
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.986438337 -0.028855175i
```

- **Method:** It builds the values from the theta functions of the nome of `m`.

### `theta1`

- **In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.
- **Call:** `theta1($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta1);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta1);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta1($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.318741465 +0.246792873i
```

- **Method:** It sums the theta series with the principal q^(1/4) branch.

### `theta1_prime`

- **In plain words:** Gives the derivative of theta1 with respect to z. You need it when a formula uses the slope of a theta function.
- **Call:** `theta1_prime($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta1_prime);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta1_prime);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta1_prime($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
1.092633242 +0.045282760i
```

- **Method:** It sums the term-by-term derivative of the theta series.

### `theta2`

- **In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.
- **Call:** `theta2($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta2);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta2);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta2($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
1.139000578 +0.067570668i
```

- **Method:** It sums the theta series with the principal q^(1/4) branch.

### `theta2_prime`

- **In plain words:** Gives the derivative of theta2 with respect to z. You need it when a formula uses the slope of a theta function.
- **Call:** `theta2_prime($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta2_prime);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta2_prime);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta2_prime($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
-0.325988922 -0.304711559i
```

- **Method:** It sums the term-by-term derivative of the theta series.

### `theta3`

- **In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.
- **Call:** `theta3($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta3);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta3);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta3($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
1.201848241 +0.043056934i
```

- **Method:** It sums the theta series with the principal q^(1/4) branch.

### `theta3_prime`

- **In plain words:** Gives the derivative of theta3 with respect to z. You need it when a formula uses the slope of a theta function.
- **Call:** `theta3_prime($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta3_prime);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta3_prime);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta3_prime($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
-0.175543543 -0.259070457i
```

- **Method:** It sums the term-by-term derivative of the theta series.

### `theta4`

- **In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.
- **Call:** `theta4($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta4);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta4);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta4($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.798563598 -0.042621300i
```

- **Method:** It sums the theta series with the principal q^(1/4) branch.

### `theta4_prime`

- **In plain words:** Gives the derivative of theta4 with respect to z. You need it when a formula uses the slope of a theta function.
- **Call:** `theta4_prime($z, $q)`. Import it with `use Math::RiceMath::EllipticModular qw(theta4_prime);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `q` | Complex object | none | The nome q, a complex number. | Both parts finite. abs(q) is 0.6 or less. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: `z` or `q` is not finite. `Unsupported`: abs(`q`) is more than 0.6. Use a smaller `q`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta4_prime);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = theta4_prime($c->new(0.3, 0.2), $c->new(0.1, 0.05));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.177188471 +0.256304025i
```

- **Method:** It sums the term-by-term derivative of the theta series.

### `theta_tau`

- **In plain words:** Gives the four theta functions at one point `z` for a point `tau`. You need it when you know `tau` and not the nome, or when the nome is large.
- **Call:** `theta_tau($z, $tau)`. Import it with `use Math::RiceMath::EllipticModular qw(theta_tau);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A list of four `Complex` objects: theta1, theta2, theta3 and theta4. Call it in list context.
- **Errors:** `InvalidInput`: an input is not finite, or the imaginary part of `tau` is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: the reduction needs more than 64 steps. `NoValue`: a result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(theta_tau);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my @w = theta_tau($c->new(0.3, 0.2), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $_->re, $_->im for @w;
```

```text
0.222255908 +0.167493303i
0.761118163 +0.013401462i
1.042431509 +0.002542653i
0.957569550 -0.002542421i
```

- **Method:** It moves `tau` into the fundamental domain with modular transformations, then sums the series.

### `dedekind_eta`

- **In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.
- **Call:** `dedekind_eta($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(dedekind_eta);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(dedekind_eta);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = dedekind_eta($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.729844359 +0.018883193i
```

- **Method:** It reduces `tau`, then uses the eta product with the exact 24th root of unity.

### `eisenstein_e2`

- **In plain words:** Gives the quasi-modular Eisenstein series E2. You need it in the theory of modular forms; it does not stay the same under the modular steps.
- **Call:** `eisenstein_e2($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(eisenstein_e2);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e2);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = eisenstein_e2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.989674054 -0.007517033i
```

- **Method:** It reduces `tau`, then sums the q-series with the quasi-modular correction.

### `eisenstein_e4`

- **In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.
- **Call:** `eisenstein_e4($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(eisenstein_e4);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e4);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = eisenstein_e4($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
1.103384897 +0.075558023i
```

- **Method:** It reduces `tau`, then sums 1 + 240 times the divisor-power series in q.

### `eisenstein_e6`

- **In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.
- **Call:** `eisenstein_e6($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(eisenstein_e6);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(eisenstein_e6);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = eisenstein_e6($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.781840911 -0.161937104i
```

- **Method:** It reduces `tau`, then sums 1 - 504 times the divisor-power series in q.

### `modular_discriminant`

- **In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.
- **Call:** `modular_discriminant($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(modular_discriminant);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(modular_discriminant);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = modular_discriminant($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.000427879 +0.000305991i
```

- **Method:** It computes eta(tau)^24.

### `klein_j`

- **In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.
- **Call:** `klein_j($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(klein_j);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`. It is 1728 at tau = i.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(klein_j);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = klein_j($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
2352.654261183 -1038.509453250i
```

- **Method:** It forms 1728 E4^3 / (E4^3 - E6^2), with the E4 and discriminant ratio, normalized so that j(i) = 1728.

### `weierstrass_g2`

- **In plain words:** Gives the invariant g2 of the lattice with periods 1 and `tau`. You need it for the Weierstrass differential equation.
- **Call:** `weierstrass_g2($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_g2);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_g2);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_g2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
143.306293222 +9.813384481i
```

- **Method:** It computes (4 pi^4 / 3) times E4.

### `weierstrass_g3`

- **In plain words:** Gives the invariant g3 of the lattice with periods 1 and `tau`. You need it for the Weierstrass differential equation.
- **Call:** `weierstrass_g3($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_g3);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput` (name `tau`): a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_g3);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_g3($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
222.712119334 -46.128765036i
```

- **Method:** It computes (8 pi^6 / 27) times E6.

### `weierstrass_p`

- **In plain words:** Gives the Weierstrass p function for the lattice with periods 1 and `tau`. You need it to describe an elliptic curve.
- **Call:** `weierstrass_p($z, $tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_p);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` or `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`. `NoValue`: `z` is a lattice point (a pole). Use a `z` that is not on the lattice.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_p);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_p($c->new(0.3, 0.2), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
3.150610066 -6.124717349i
```

- **Method:** It reduces `tau` and `z` to the fundamental domain, then sums the q-series.

### `weierstrass_p_prime`

- **In plain words:** Gives the derivative of the Weierstrass p function with respect to `z`. You need it with p to place a point on an elliptic curve.
- **Call:** `weierstrass_p_prime($z, $tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_p_prime);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` or `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`. `NoValue`: `z` is a lattice point (a pole). Use a `z` that is not on the lattice.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_p_prime);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_p_prime($c->new(0.3, 0.2), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
11.636760623 +46.506676764i
```

- **Method:** It differentiates the q-series of p.

### `weierstrass_zeta`

- **In plain words:** Gives the Weierstrass zeta function, a function with a simple pole at each lattice point. You need it as the integral of minus p.
- **Call:** `weierstrass_zeta($z, $tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_zeta);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` or `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`. `NoValue`: `z` is a lattice point (a pole). Use a `z` that is not on the lattice.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_zeta);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_zeta($c->new(0.3, 0.2), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
2.346564041 -1.648868199i
```

- **Method:** It sums the q-series of zeta after the reduction.

### `weierstrass_sigma`

- **In plain words:** Gives the Weierstrass sigma function, normalized so that sigma(z) is close to z near 0. You need it for the product form of elliptic functions.
- **Call:** `weierstrass_sigma($z, $tau)`. Import it with `use Math::RiceMath::EllipticModular qw(weierstrass_sigma);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | The complex argument z. | Both parts finite. |
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** `InvalidInput`: a part of `z` or `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far out that the reduction does not fit. Use a nearer `tau`. `NoValue`: the result is not finite. Use another `tau`.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(weierstrass_sigma);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $w = weierstrass_sigma($c->new(0.3, 0.2), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
0.303759728 +0.199674902i
```

- **Method:** It sums the q-series of sigma after the reduction.

### `reduce_tau`

- **In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.
- **Call:** `reduce_tau($tau)`. Import it with `use Math::RiceMath::EllipticModular qw(reduce_tau);`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | Imaginary part more than 0. |

- **Result:** A `Math::RiceMath::EllipticModular::ModularGroup::Reduced` object. Its fields are read with methods: `->tau` (a Complex object, the new point), `->a`, `->b`, `->c`, `->d` (whole numbers of the matrix) and `->eta_root` (a whole number from 0 to 23).
- **Errors:** `InvalidInput`: a part of `tau` is not finite, or its imaginary part is 0 or less. Give `tau` with a positive imaginary part. `Unsupported`: `tau` is so far from the origin that the whole-number steps do not fit. Use a nearer `tau`. `NoValue`: the result is not finite.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(reduce_tau);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $r = reduce_tau($c->new(2.25, 1));
printf "tau = %.6f %+.6fi\n", $r->tau->re, $r->tau->im;
printf "a b c d = %d %d %d %d\n", $r->a, $r->b, $r->c, $r->d;
printf "eta_root = %d\n", $r->eta_root;
```

```text
tau = 0.250000 +1.000000i
a b c d = 1 -2 0 1
eta_root = 22
```

- **Method:** It shifts and inverts `tau` step by step until it lies in the fundamental domain.

### `Reduced::automorphy_factor`

- **In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.
- **Call:** `$reduced->automorphy_factor($tau)`. `$reduced` comes from `reduce_tau`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | The point tau in the upper half plane. | The original `tau` that you gave to `reduce_tau`. Both parts finite. |

- **Result:** A `Math::RiceMath::EllipticModular::Complex` object. Read it with `->re` and `->im`.
- **Errors:** It gives no error for finite input.
- **Example:**

```perl
use Math::RiceMath::EllipticModular qw(reduce_tau);
my $c = 'Math::RiceMath::EllipticModular::Complex';
my $tau = $c->new(2.25, 1);
my $r = reduce_tau($tau);
my $w = $r->automorphy_factor($tau);
printf "%.9f %+.9fi\n", $w->re, $w->im;
```

```text
1.000000000 +0.000000000i
```

- **Method:** It computes c * tau + d with one rounding in the real part.


## Errors

A failure throws an object. Its class is `Math::RiceMath::EllipticModular::Error` or one of its subclasses.
Catch it with `eval`. Save `$@` at once, because the next `eval` can reset it.
Use `->isa($error)` to tell a library error from another failure.

The object has these fields. Read each one with a method:

- `->kind`: the variant name, for example `InvalidInput`.
- `->message`: the display text. Stringifying the object gives the same text.
- `->name`: the name of the input at fault, or `undef` when no input is at fault.
- `->reason`: the cause.

The variants are:

- `InvalidInput`: an input is not finite or is outside the domain, such as m > 1 for K. Correct the input.
- `Unsupported`: the input is valid but beyond a limit of the module, such as 0.6 < abs(q) < 1 in the nome-based theta functions. Use a nearer input.
- `NoValue`: a pole or a result that is not finite, such as K(1). Use another input.
- `NoConvergence`: an iteration reached its limit. Change the input slightly.

Each variant is also a subclass, for example `Math::RiceMath::EllipticModular::Error::InvalidInput`.

This program catches an error:

```perl
use Math::RiceMath::EllipticModular qw(ellipk);
my $error = Math::RiceMath::EllipticModular->Error;
my $ok = eval { ellipk(1); 1 };
my $caught = $@;
if ( !$ok && ref $caught && $caught->isa($error) ) {
    printf "%s: %s\n", $caught->kind, $caught->message;
}
```

```text
NoValue: no value: K(1) is infinite
```

## Number types

- **Real number:** a Perl number (a double). Pass any finite number.
- **Complex number:** a `Math::RiceMath::EllipticModular::Complex` object. Make it with `$class->new($re, $im)`, where `$class` is `Math::RiceMath::EllipticModular->Complex`. Read it with `->re` and `->im`.
- **List result:** a Perl list. Call the function in list context, for example `my ($sn, $cn, $dn) = jacobi_sn_cn_dn(0.5, 0.5);`.
- **Reduced object:** the result of `reduce_tau`, of class `Math::RiceMath::EllipticModular::ModularGroup::Reduced`. It has the methods `tau`, `a`, `b`, `c`, `d`, `eta_root` and `automorphy_factor($original_tau)`.
- **Precision:** double precision only. There is no single-precision type in Perl.

## Accuracy

The module uses the native floating-point numbers of Perl and the core math functions of Perl.
It does not promise results that are the same on every platform to the last bit.
The module tests compare the Perl results with reference values for each function.
The reference values come from the high-precision tools of the repository.
Each test row has its own error bound. A result must be inside that bound.
No largest error is published for the Perl module itself.
The [validation report](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/validation-report.json) of the Rust library lists the measured error of each function against high-precision values.

## Release notes

Newest first. Only changes that a user of Perl can see are here.

- **Unreleased:** The Perl module `Math::RiceMath::EllipticModular` 0.1.1 is in this repository. It is in no package registry. Build it from a checkout, as the Install section says. This page now has a plain-language section for each function.

The full list of changes is in the [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

This part is for maintainers.

### Why this route

This is a pure-Perl port: using it needs no compiler, Rust installation, or
foreign-function interface. It requires Perl 5.20 or newer and has no runtime
dependency outside the Perl core. Calculations use Perl's native floating-point
numbers and core transcendental functions; this port does not promise the
cross-platform bit identity of the Rust implementation using libm.

### Lint and tests

Run `nice -n 10 tools/gate.sh` from the repository root. Its Perl steps are:

1. `perl -Iperl/lib -c` on every module, test, example and Makefile.PL;
   `podchecker -warnings -warnings` on modules.
2. `perlcritic --profile perl/.perlcriticrc` at severity 3. A necessary exception
   must use `## no critic (Policy::Name) -- reason`; name the policy and explain why.
3. `perltidy --profile=perl/.perltidyrc -st` for each Perl file; output must match.
4. `prove -I perl/lib -r perl/t`, using Test2::V0.

The gate reports skipped checks when optional lint tools or Test2::V0 are missing.
For a focused run with Test2::V0 installed:

```sh
prove -I perl/lib perl/t/20-docs.t perl/t/21-dist.t
```

`20-docs.t` compares the following Perl block byte for byte with the script,
checks each output line with its document line number, and checks that every
optional export has an API table entry. `21-dist.t` copies `perl/` to a temporary
directory outside the checkout and runs `perl Makefile.PL`, `make distcheck`,
and `make dist`; it checks for a nonempty tarball and cleans the temporary copy.
It skips with a reason when make is missing. No generated distribution files
are left in the checkout.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
