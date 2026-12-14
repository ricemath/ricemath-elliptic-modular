# Math::RiceMath::EllipticModular, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/docs/pages/under-construction.md#vb)

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
This Perl module works with ordinary Perl numbers (double precision). It has no single-precision mode.

## Install

The module is not on CPAN. Build it from a checkout of the repository.
It needs Perl 5.20 or newer. It runs on any platform that has Perl.
It has no runtime dependency outside the Perl core.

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

This second program shows the fields of an error object:

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipk);

my $ok = eval { ellipk(1); 1 };
my $err = $@;
if ( !$ok && ref $err && $err->isa( Math::RiceMath::EllipticModular->Error ) ) {
    say 'kind: ',    $err->kind;
    say 'message: ', $err->message;
    say 'reason: ',  $err->reason;
}
```

Output:

```text
kind: NoValue
message: no value: K(1) is infinite
reason: K(1) is infinite
```

## Functions

Arguments are in call order. Real arguments and results are Perl numbers.
Complex arguments and results are `Math::RiceMath::EllipticModular::Complex` objects.
Make one with `$class->new($re, $im)`, where `$class` is `Math::RiceMath::EllipticModular->Complex`. Read it with `->re` and `->im`.
Tuple results are Perl lists: call them in list context.
The parameter is **m = k squared**, not the modulus k. Angles are in radians.
All numeric inputs must be finite, including both parts of a complex input.

| Function | Arguments | Result |
|---|---|---|
| `Error` | none | Base error class name. |
| `Complex` | none | Complex class name. |
| `Complete` | none | Complete/incomplete integral module name. |
| [`ellipk`](#ellipk) | real `m` | Complete first-kind integral K(m); finite m < 1; pole at 1. |
| [`ellipe`](#ellipe) | real `m` | Complete second-kind integral E(m); m <= 1. |
| [`carlson_rf`](#carlson_rf) | real `x, y, z` | Carlson RF. |
| [`carlson_rd`](#carlson_rd) | real `x, y, z` | Carlson RD. |
| [`carlson_rc`](#carlson_rc) | real `x, y` | Carlson RC; principal value when y < 0. |
| [`carlson_rj`](#carlson_rj) | real `x, y, z, p` | Carlson RJ. |
| [`carlson_rg`](#carlson_rg) | real `x, y, z` | Carlson RG. |
| [`ellipf`](#ellipf) | real `phi, m` | Incomplete first-kind integral F(phi given m). |
| [`ellipe_incomplete`](#ellipe_incomplete) | real `phi, m` | Incomplete second-kind integral E(phi given m). |
| [`ellippi`](#ellippi) | real `n, m` | Complete third-kind integral Pi(n given m). |
| [`ellippi_incomplete`](#ellippi_incomplete) | real `n, phi, m` | Incomplete third-kind integral Pi(n; phi given m). |
| [`nome`](#nome) | real `m` in [0, 1] | Real elliptic nome q, with endpoint limits. |
| [`parameter_from_nome`](#parameter_from_nome) | real `q` in [0, 1] | Real parameter m; q >= 0.9 rounds to 1. |
| [`jacobi_sn_cn_dn`](#jacobi_sn_cn_dn) | real `u, m` | List (sn, cn, dn); m in [0, 1]. |
| [`jacobi_sn`](#jacobi_sn) | real `u, m` | Real sn; m in [0, 1]. |
| [`jacobi_cn`](#jacobi_cn) | real `u, m` | Real cn; m in [0, 1]. |
| [`jacobi_dn`](#jacobi_dn) | real `u, m` | Real dn; m in [0, 1]. |
| [`jacobi_am`](#jacobi_am) | real `u, m` | Continuous amplitude; m in [0, 1]. |
| [`jacobi_sn_cn_dn_any_m`](#jacobi_sn_cn_dn_any_m) | real `u, m` | List (sn, cn, dn), for any finite m. |
| [`jacobi_sn_any_m`](#jacobi_sn_any_m) | real `u, m` | Real sn, for any finite m. |
| [`jacobi_cn_any_m`](#jacobi_cn_any_m) | real `u, m` | Real cn, for any finite m. |
| [`jacobi_dn_any_m`](#jacobi_dn_any_m) | real `u, m` | Real dn, for any finite m. |
| [`jacobi_arcsn`](#jacobi_arcsn) | real `x, m` | Principal inverse sn in [-K, K]; x in [-1, 1], m in [0, 1]. |
| [`jacobi_arccn`](#jacobi_arccn) | real `x, m` | Principal inverse cn in [0, 2K]; x in [-1, 1], m in [0, 1]. |
| [`jacobi_arcdn`](#jacobi_arcdn) | real `x, m` | Principal inverse dn in [0, K]; 0 < m <= 1, sqrt(1-m) <= x <= 1. |
| [`jacobi_epsilon`](#jacobi_epsilon) | real `u, m` | E(am(u given m) given m); m in [0, 1]. |
| [`jacobi_zeta`](#jacobi_zeta) | real `u, m` | Jacobi zeta; m in [0, 1]. |
| [`jacobi_sn_cn_dn_complex`](#jacobi_sn_cn_dn_complex) | complex `z`, real `m` | List of complex (sn, cn, dn); m in [0, 1]. |
| [`jacobi_sn_complex`](#jacobi_sn_complex) | complex `z`, real `m` | Complex sn; m in [0, 1]. |
| [`jacobi_cn_complex`](#jacobi_cn_complex) | complex `z`, real `m` | Complex cn; m in [0, 1]. |
| [`jacobi_dn_complex`](#jacobi_dn_complex) | complex `z`, real `m` | Complex dn; m in [0, 1]. |
| [`theta1`](#theta1) | complex `z, q` | Complex theta1(z, q). |
| [`theta2`](#theta2) | complex `z, q` | Complex theta2(z, q). |
| [`theta3`](#theta3) | complex `z, q` | Complex theta3(z, q). |
| [`theta4`](#theta4) | complex `z, q` | Complex theta4(z, q). |
| [`theta1_prime`](#theta1_prime) | complex `z, q` | Complex derivative of theta1 with respect to z. |
| [`theta2_prime`](#theta2_prime) | complex `z, q` | Complex derivative of theta2 with respect to z. |
| [`theta3_prime`](#theta3_prime) | complex `z, q` | Complex derivative of theta3 with respect to z. |
| [`theta4_prime`](#theta4_prime) | complex `z, q` | Complex derivative of theta4 with respect to z. |
| [`theta_tau`](#theta_tau) | complex `z, tau` | List of complex (theta1, theta2, theta3, theta4). |
| [`reduce_tau`](#reduce_tau) | complex `tau` | Reduced object: tau, a, b, c, d, eta_root accessors. |
| [`dedekind_eta`](#dedekind_eta) | complex `tau` | Complex Dedekind eta. |
| [`eisenstein_e2`](#eisenstein_e2) | complex `tau` | Complex quasi-modular E2. |
| [`eisenstein_e4`](#eisenstein_e4) | complex `tau` | Complex normalized Eisenstein E4. |
| [`eisenstein_e6`](#eisenstein_e6) | complex `tau` | Complex normalized Eisenstein E6. |
| [`modular_discriminant`](#modular_discriminant) | complex `tau` | Complex discriminant Delta = eta^24. |
| [`klein_j`](#klein_j) | complex `tau` | Complex Klein j, normalized to j(i) = 1728. |
| [`weierstrass_g2`](#weierstrass_g2) | complex `tau` | Complex lattice invariant g2. |
| [`weierstrass_g3`](#weierstrass_g3) | complex `tau` | Complex lattice invariant g3. |
| [`weierstrass_p`](#weierstrass_p) | complex `z, tau` | Complex Weierstrass p. |
| [`weierstrass_p_prime`](#weierstrass_p_prime) | complex `z, tau` | Complex derivative of p with respect to z. |
| [`weierstrass_zeta`](#weierstrass_zeta) | complex `z, tau` | Complex Weierstrass zeta. |
| [`weierstrass_sigma`](#weierstrass_sigma) | complex `z, tau` | Complex Weierstrass sigma, normalized to sigma(z) ~ z. |

The nome-based theta functions and their derivatives require abs(q) <= 0.6
and use q = exp(i pi tau) with the principal q^(1/4) branch.
`theta_tau` uses modular transformations, requires Im(tau) > 0, and supports
larger nomes with the continuous root exp(i pi tau / 4).
All other tau arguments also require Im(tau) > 0. Modular series use
q = exp(2 pi i tau). Weierstrass periods are 1 and tau.
`reduce_tau` returns a `Math::RiceMath::EllipticModular::ModularGroup::Reduced`
object. Its `automorphy_factor($original_tau)` method gives c*tau+d.
For detailed integral domains and class methods, read the module POD with
`perldoc -l` or `perldoc perl/lib/Math/RiceMath/EllipticModular/Complete.pm`.

### `ellipk`

**In plain words:** Gives the quarter length of the swing path for a pendulum, in a scaled form. You need it when a problem has an ellipse shape or a large swing. The answer is the complete elliptic integral of the first kind, K.

**Call:** `my $k = ellipk($m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |

**Result:** Number. Greater than 0. It is pi/2 when `m` is 0.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole. K(1) is infinite.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipk);

printf "%.12f\n", ellipk(0.5);
```

Output:

```text
1.854074677301
```

**Method:** Arithmetic-geometric mean (AGM).

### `ellipe`

**In plain words:** Gives the arc length of an ellipse, in a scaled form. You need it when you must find how long the curve of an ellipse is. The answer is the complete elliptic integral of the second kind, E.

**Call:** `my $e = ellipe($m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |

**Result:** Number. It is pi/2 when `m` is 0 and 1 when `m` is 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipe);

printf "%.12f\n", ellipe(0.5);
```

Output:

```text
1.350643881048
```

**Method:** AGM with a running sum.

### `ellipf`

**In plain words:** Gives the incomplete elliptic integral of the first kind, F(phi given m). You need it for an arc of an ellipse that is not a full quarter.

**Call:** `my $v = ellipf($phi, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter | finite, at most 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipf);

printf "%.12f\n", ellipf(0.5, 0.5);
```

Output:

```text
0.510467135628
```

**Method:** Carlson RF, with a shift by whole half turns.

### `ellipe_incomplete`

**In plain words:** Gives the incomplete elliptic integral of the second kind, E(phi given m). You need it for the length of a part of an ellipse.

**Call:** `my $v = ellipe_incomplete($phi, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellipe_incomplete);

printf "%.12f\n", ellipe_incomplete(0.5, 0.5);
```

Output:

```text
0.489910959793
```

**Method:** Carlson RF and RD.

### `ellippi`

**In plain words:** Gives the complete elliptic integral of the third kind, Pi(n given m).

**Call:** `my $v = ellippi($n, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | none | characteristic | finite, n < 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellippi);

printf "%.12f\n", ellippi(0.25, 0.5);
```

Output:

```text
2.167619360767
```

**Method:** Carlson RF and RJ.

### `ellippi_incomplete`

**In plain words:** Gives the incomplete elliptic integral of the third kind, Pi(n; phi given m).

**Call:** `my $v = ellippi_incomplete($n, $phi, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | number | none | characteristic | finite |
| `phi` | number | radian | amplitude angle | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, at most 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(ellippi_incomplete);

printf "%.12f\n", ellippi_incomplete(0.25, 0.5, 0.5);
```

Output:

```text
0.521123122664
```

**Method:** Carlson RF and RJ.

### `carlson_rf`

**In plain words:** Gives the Carlson symmetric integral RF. You need it as a building block for the other elliptic integrals.

**Call:** `my $v = carlson_rf($x, $y, $z);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(carlson_rf);

printf "%.12f\n", carlson_rf(1, 2, 3);
```

Output:

```text
0.726945935469
```

**Method:** Duplication (repeated averaging).

### `carlson_rd`

**In plain words:** Gives the Carlson symmetric integral RD. You need it as a building block for the other elliptic integrals.

**Call:** `my $v = carlson_rd($x, $y, $z);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(carlson_rd);

printf "%.12f\n", carlson_rd(1, 2, 3);
```

Output:

```text
0.290460281029
```

**Method:** Duplication (repeated averaging).

### `carlson_rc`

**In plain words:** Gives the Carlson degenerate integral RC. You need it when two of the three arguments of RF are equal.

**Call:** `my $v = carlson_rc($x, $y);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0 |
| `y` | number | none | argument | finite, not 0; a negative y gives the principal value |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(carlson_rc);

printf "%.12f\n", carlson_rc(1, 2);
```

Output:

```text
0.785398163397
```

**Method:** Duplication (repeated averaging).

### `carlson_rj`

**In plain words:** Gives the Carlson symmetric integral RJ. You need it as a building block for the third-kind integrals.

**Call:** `my $v = carlson_rj($x, $y, $z, $p);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |
| `p` | number | none | argument | finite, not 0 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(carlson_rj);

printf "%.12f\n", carlson_rj(1, 2, 3, 4);
```

Output:

```text
0.239848099750
```

**Method:** Duplication (repeated averaging).

### `carlson_rg`

**In plain words:** Gives the Carlson symmetric integral RG. You need it as a building block for the other elliptic integrals.

**Call:** `my $v = carlson_rg($x, $y, $z);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | argument | finite, at least 0, see Errors |
| `y` | number | none | argument | finite, at least 0, see Errors |
| `z` | number | none | argument | finite, at least 0, see Errors |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(carlson_rg);

printf "%.12f\n", carlson_rg(1, 2, 3);
```

Output:

```text
1.401847099991
```

**Method:** A sum of RF and RD terms.

### `nome`

**In plain words:** Turns the parameter `m` into the nome `q`. You need it when you know `m` and must call a theta function.

**Call:** `my $q = nome($m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number `q` from 0 to 1. The ends 0 and 1 give 0 and 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(nome);

printf "%.12f\n", nome(0.5);
```

Output:

```text
0.043213918264
```

**Method:** Series for m up to one half, and the complementary parameter above that.

### `parameter_from_nome`

**In plain words:** Turns the nome `q` back into the parameter `m`. You need it when you know `q` and must call a Jacobi function.

**Call:** `my $m = parameter_from_nome($q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | number | none | nome | finite, 0 to 1 |

**Result:** Number `m` from 0 to 1. A `q` of 0.9 or more rounds to 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(parameter_from_nome);

printf "%.12f\n", parameter_from_nome(0.043213918264);
```

Output:

```text
0.500000000002
```

**Method:** Ratio of theta series, then Newton steps.

### `jacobi_sn_cn_dn`

**In plain words:** Gives the three Jacobi values for one input, in one call. You need it when you want more than one of sn, cn and dn, because it costs less than three calls.

**Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** List of three numbers: sn, cn, dn. Call in list context.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn);

my ($sn, $cn, $dn) = jacobi_sn_cn_dn(0.5, 0.5);
printf "%.9f %.9f %.9f\n", $sn, $cn, $dn;
```

Output:

```text
0.470750474 0.882266395 0.942972426
```

**Method:** AGM descent (Landen steps), then a back-step.

### `jacobi_sn`

**In plain words:** Tells you the sine-like Jacobi value. You need it when you track the position of a swinging pendulum.

**Call:** `my $v = jacobi_sn($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number: number sn(u given m), from -1 to 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn);

printf "%.9f\n", jacobi_sn(0.5, 0.5);
```

Output:

```text
0.470750474
```

**Method:** The same AGM descent as `jacobi_sn_cn_dn`.

### `jacobi_cn`

**In plain words:** Tells you the cosine-like Jacobi value. You need it when you want the other part of the swing, next to sn.

**Call:** `my $v = jacobi_cn($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number: number cn(u given m), from -1 to 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_cn);

printf "%.9f\n", jacobi_cn(0.5, 0.5);
```

Output:

```text
0.882266395
```

**Method:** The same AGM descent as `jacobi_sn_cn_dn`.

### `jacobi_dn`

**In plain words:** Tells you the third Jacobi value, dn. You need it when a formula asks for the rate of change of the angle.

**Call:** `my $v = jacobi_dn($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number: number dn(u given m), at most 1.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_dn);

printf "%.9f\n", jacobi_dn(0.5, 0.5);
```

Output:

```text
0.942972426
```

**Method:** The same AGM descent as `jacobi_sn_cn_dn`.

### `jacobi_am`

**In plain words:** Tells you the angle of the swing, in radians, that matches the input `u`. You need it when you want an angle and not a position.

**Call:** `my $a = jacobi_am($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number: the amplitude, in radian. It keeps growing with `u`.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_am);

printf "%.9f\n", jacobi_am(0.5, 0.5);
```

Output:

```text
0.490141205
```

**Method:** Arc tangent of sn and cn, with the turns counted.

### `jacobi_sn_cn_dn_any_m`

**In plain words:** Gives sn, cn and dn for any finite `m`, in one call.

**Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn_any_m($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |

**Result:** List of three numbers: sn, cn, dn. Call in list context.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_any_m);

my ($sn, $cn, $dn) = jacobi_sn_cn_dn_any_m(0.5, 1.5);
printf "%.9f %.9f %.9f\n", $sn, $cn, $dn;
```

Output:

```text
0.453527910 0.891242074 0.831545941
```

**Method:** A transformation of `m` to the range 0 to 1.

### `jacobi_sn_any_m`

**In plain words:** Gives the Jacobi function sn for any finite `m`, also below 0 and above 1.

**Call:** `my $v = jacobi_sn_any_m($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn_any_m);

printf "%.9f\n", jacobi_sn_any_m(0.5, 1.5);
```

Output:

```text
0.453527910
```

**Method:** A transformation of `m` to the range 0 to 1.

### `jacobi_cn_any_m`

**In plain words:** Gives the Jacobi function cn for any finite `m`, also below 0 and above 1.

**Call:** `my $v = jacobi_cn_any_m($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_cn_any_m);

printf "%.9f\n", jacobi_cn_any_m(0.5, 1.5);
```

Output:

```text
0.891242074
```

**Method:** A transformation of `m` to the range 0 to 1.

### `jacobi_dn_any_m`

**In plain words:** Gives the Jacobi function dn for any finite `m`, also below 0 and above 1.

**Call:** `my $v = jacobi_dn_any_m($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k | any finite number |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_dn_any_m);

printf "%.9f\n", jacobi_dn_any_m(0.5, 1.5);
```

Output:

```text
0.831545941
```

**Method:** A transformation of `m` to the range 0 to 1.

### `jacobi_arcsn`

**In plain words:** Gives the principal inverse of the Jacobi function sn. You need it to find `u` from a known value.

**Call:** `my $u = jacobi_arcsn($x, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | x from -1 to 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number `u` in the range [-K, K] (K is the complete integral ellipk(m)).

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_arcsn);

printf "%.9f\n", jacobi_arcsn(0.5, 0.5);
```

Output:

```text
0.535622733
```

**Method:** Carlson RF.

### `jacobi_arccn`

**In plain words:** Gives the principal inverse of the Jacobi function cn. You need it to find `u` from a known value.

**Call:** `my $u = jacobi_arccn($x, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | x from -1 to 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number `u` in the range [0, 2K] (K is the complete integral ellipk(m)).

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_arccn);

printf "%.9f\n", jacobi_arccn(0.5, 0.5);
```

Output:

```text
1.142429058
```

**Method:** Carlson RF.

### `jacobi_arcdn`

**In plain words:** Gives the principal inverse of the Jacobi function dn. You need it to find `u` from a known value.

**Call:** `my $u = jacobi_arcdn($x, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number | none | value of the function | sqrt(1-m) <= x <= 1, and 0 < m <= 1 |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number `u` in the range [0, K] (K is the complete integral ellipk(m)).

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_arcdn);

printf "%.9f\n", jacobi_arcdn(0.9, 0.5);
```

Output:

```text
0.688792792
```

**Method:** Carlson RF.

### `jacobi_epsilon`

**In plain words:** Gives E(am(u given m) given m), the Jacobi epsilon function.

**Call:** `my $v = jacobi_epsilon($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_epsilon);

printf "%.9f\n", jacobi_epsilon(0.5, 0.5);
```

Output:

```text
0.480625146
```

**Method:** Carlson integrals with whole periods taken out.

### `jacobi_zeta`

**In plain words:** Gives the Jacobi zeta function Z(u given m).

**Call:** `my $v = jacobi_zeta($u, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u` | number | none | argument of the Jacobi function | finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** Number.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_zeta);

printf "%.9f\n", jacobi_zeta(0.5, 0.5);
```

Output:

```text
0.116388501
```

**Method:** epsilon(u) - E(m) u / K(m).

### `jacobi_sn_cn_dn_complex`

**In plain words:** Gives the three Jacobi values for a complex input, in one call. You need it when your input has two parts, for example in a wave problem.

**Call:** `my ($sn, $cn, $dn) = jacobi_sn_cn_dn_complex($z, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** List of three `Complex` objects: sn, cn, dn.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn_cn_dn_complex);

my $c = Math::RiceMath::EllipticModular->Complex;
my ($sn) = jacobi_sn_cn_dn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $sn->re, $sn->im;
```

Output:

```text
0.489963904 +0.209795505i
```

**Method:** Addition formula over a real and an imaginary part.

### `jacobi_sn_complex`

**In plain words:** Tells you the sine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only sn.

**Call:** `my $v = jacobi_sn_complex($z, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_sn_complex);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_sn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.489963904 +0.209795505i
```

**Method:** The same method as `jacobi_sn_cn_dn_complex`.

### `jacobi_cn_complex`

**In plain words:** Tells you the cosine-like Jacobi value for a complex input. You need it when the input is a complex number and you want only cn.

**Call:** `my $v = jacobi_cn_complex($z, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_cn_complex);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_cn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.903816538 -0.113731295i
```

**Method:** The same method as `jacobi_sn_cn_dn_complex`.

### `jacobi_dn_complex`

**In plain words:** Tells you the third Jacobi value for a complex input. You need it when the input is a complex number and you want only dn.

**Call:** `my $v = jacobi_dn_complex($z, $m);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | complex argument | both parts finite |
| `m` | number | none | parameter m = k*k, not the modulus k | finite, 0 to 1 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(jacobi_dn_complex);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = jacobi_dn_complex($c->new(0.5, 0.25), 0.5);
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.951259143 -0.054029559i
```

**Method:** The same method as `jacobi_sn_cn_dn_complex`.

### `theta1`

**In plain words:** Tells you the value of the theta function number 1 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 1.

**Call:** `my $t = theta1($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta1);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta1($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
0.353519332 +0.117863604i
```

**Method:** Power series in the nome `q`.

### `theta2`

**In plain words:** Tells you the value of the theta function number 2 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 2.

**Call:** `my $t = theta2($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta2);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta2($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
1.318908313 -0.052397308i
```

**Method:** Power series in the nome `q`.

### `theta3`

**In plain words:** Tells you the value of the theta function number 3 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 3.

**Call:** `my $t = theta3($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta3);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta3($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
1.338012245 -0.046698857i
```

**Method:** Power series in the nome `q`.

### `theta4`

**In plain words:** Tells you the value of the theta function number 4 at the point `z`. You need it when a formula for heat flow, a wave or a number problem asks for theta 4.

**Call:** `my $t = theta4($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta4);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta4($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
0.664494858 +0.044248699i
```

**Method:** Power series in the nome `q`.

### `theta1_prime`

**In plain words:** Gives the derivative of theta1 with respect to z.

**Call:** `my $t = theta1_prime($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta1_prime);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta1_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
1.179882000 -0.001528660i
```

**Method:** Term-by-term derivative of the power series.

### `theta2_prime`

**In plain words:** Gives the derivative of theta2 with respect to z.

**Call:** `my $t = theta2_prime($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta2_prime);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta2_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
-0.529134108 -0.158384290i
```

**Method:** Term-by-term derivative of the power series.

### `theta3_prime`

**In plain words:** Gives the derivative of theta3 with respect to z.

**Call:** `my $t = theta3_prime($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta3_prime);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta3_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
-0.473682808 -0.134840073i
```

**Method:** Term-by-term derivative of the power series.

### `theta4_prime`

**In plain words:** Gives the derivative of theta4 with respect to z.

**Call:** `my $t = theta4_prime($z, $q);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `q` | Complex object | none | nome | both parts finite; abs(q) <= 0.6 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: an input is not finite, or is outside the limits above. Give a number inside the limits.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta4_prime);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = theta4_prime($c->new(0.3, 0.1), $c->new(0.2, 0));
printf "%.9f %+.9fi\n", $t->re, $t->im;
```

Output:

```text
0.447888204 +0.131029787i
```

**Method:** Term-by-term derivative of the power series.

### `theta_tau`

**In plain words:** Gives all four theta values for a `tau`, also when the nome is large.

**Call:** `my ($t1, $t2, $t3, $t4) = theta_tau($z, $tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | angle variable | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** List of four `Complex` objects: theta1 to theta4.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(theta_tau);

my $c = Math::RiceMath::EllipticModular->Complex;
my ($t1) = theta_tau($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $t1->re, $t1->im;
```

Output:

```text
0.224686337 +0.092225848i
```

**Method:** Modular transformations, then the nome series.

### `dedekind_eta`

**In plain words:** Tells you the Dedekind eta value at `tau`. You need it when a number problem or a string model asks for eta.

**Call:** `my $v = dedekind_eta($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object: Dedekind eta.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(dedekind_eta);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = dedekind_eta($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.729844359 +0.018883193i
```

**Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.

### `eisenstein_e2`

**In plain words:** Gives the quasi-modular Eisenstein series E2.

**Call:** `my $v = eisenstein_e2($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(eisenstein_e2);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.989674054 -0.007517033i
```

**Method:** Series in `q = exp(2 pi i tau)`.

### `eisenstein_e4`

**In plain words:** Tells you the Eisenstein series E4 at `tau`. You need it when you build the j-invariant or the shape of a lattice.

**Call:** `my $v = eisenstein_e4($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object: Eisenstein E4.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(eisenstein_e4);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e4($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
1.103384897 +0.075558023i
```

**Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.

### `eisenstein_e6`

**In plain words:** Tells you the Eisenstein series E6 at `tau`. You need it next to E4 for the shape of a lattice.

**Call:** `my $v = eisenstein_e6($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object: Eisenstein E6.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(eisenstein_e6);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = eisenstein_e6($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.781840911 -0.161937104i
```

**Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.

### `modular_discriminant`

**In plain words:** Tells you the modular discriminant at `tau`. It is zero nowhere in the upper half plane, so you can divide by it.

**Call:** `my $v = modular_discriminant($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object: discriminant.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(modular_discriminant);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = modular_discriminant($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.000427879 +0.000305991i
```

**Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.

### `klein_j`

**In plain words:** Tells you the Klein j-invariant at `tau`. You need it to know if two lattices have the same shape: equal shapes give equal j.

**Call:** `my $v = klein_j($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object: Klein j.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(klein_j);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = klein_j($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
2352.654261183 -1038.509453250i
```

**Method:** Series in `q = exp(2 pi i tau)` after a reduction of `tau`.

### `reduce_tau`

**In plain words:** Moves `tau` to the point of the same family that is easiest to use. You need it when you want the small, standard point for `tau` and the matrix that gets there.

**Call:** `my $r = reduce_tau($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Math::RiceMath::EllipticModular::ModularGroup::Reduced` object. Accessors: `tau` (a `Complex` object), `a`, `b`, `c`, `d` (whole numbers) and `eta_root` (whole number, 0 to 23).

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `Unsupported`: the input is valid but beyond a limit of this port. Use a smaller value. The point is too far from the origin for exact whole-number steps.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(reduce_tau);

my $c = Math::RiceMath::EllipticModular->Complex;
my $r = reduce_tau($c->new(2.25, 1));
printf "%d %d %d %d %d\n", $r->a, $r->b, $r->c, $r->d, $r->eta_root;
printf "%.6f %+.6fi\n", $r->tau->re, $r->tau->im;
```

Output:

```text
1 -2 0 1 22
0.250000 +1.000000i
```

**Method:** Shifts and inverts `tau` until it lies in the fundamental domain.

### `Reduced::automorphy_factor`

**In plain words:** Gives the number `c * tau + d` for the matrix of a reduction. You need it when you must undo or check a reduction by hand.

**Call:** `my $f = $r->automorphy_factor($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | the original point given to `reduce_tau` | both parts finite |

**Result:** A `Complex` object: c*tau + d.

**Errors:** each one is an exception object (see [Errors](#errors)).

- No error for a finite `tau`.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(reduce_tau);

my $c = Math::RiceMath::EllipticModular->Complex;
my $t = $c->new(2.25, 1);
my $f = reduce_tau($t)->automorphy_factor($t);
printf "%.6f %+.6fi\n", $f->re, $f->im;
```

Output:

```text
1.000000 +0.000000i
```

**Method:** Computes c*tau + d with one rounding in the real part.

### `weierstrass_g2`

**In plain words:** Gives the lattice invariant g2 of the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_g2($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_g2);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_g2($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
143.306293222 +9.813384481i
```

**Method:** Eisenstein series E4 or E6 with a scale factor.

### `weierstrass_g3`

**In plain words:** Gives the lattice invariant g3 of the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_g3($tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_g3);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_g3($c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
222.712119334 -46.128765036i
```

**Method:** Eisenstein series E4 or E6 with a scale factor.

### `weierstrass_p`

**In plain words:** Gives the Weierstrass function p for the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_p($z, $tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_p);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_p($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
8.572217737 -5.442989228i
```

**Method:** Theta functions of the lattice.

### `weierstrass_p_prime`

**In plain words:** Gives the derivative of p with respect to z for the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_p_prime($z, $tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_p_prime);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_p_prime($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
-31.140759444 +54.792512995i
```

**Method:** Theta functions of the lattice.

### `weierstrass_zeta`

**In plain words:** Gives the Weierstrass zeta function for the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_zeta($z, $tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_zeta);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_zeta($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
2.961035419 -1.070657982i
```

**Method:** Theta functions of the lattice.

### `weierstrass_sigma`

**In plain words:** Gives the Weierstrass sigma function, scaled so that sigma(z) is close to z near 0 for the lattice with periods 1 and `tau`.

**Call:** `my $v = weierstrass_sigma($z, $tau);`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | Complex object | none | point | both parts finite |
| `tau` | Complex object | none | point in the upper half plane | both parts finite; im > 0 |

**Result:** A `Complex` object.

**Errors:** each one is an exception object (see [Errors](#errors)).

- `InvalidInput`: `tau` is not finite, or its imaginary part is 0 or less. Give a `tau` with im > 0.
- `NoValue`: the result is a pole or is not finite. Move the input away from the pole.
- `NoConvergence`: the iteration did not settle. Change the input slightly.

**Example:**

```perl
use 5.020;
use strict;
use warnings;

use Math::RiceMath::EllipticModular qw(weierstrass_sigma);

my $c = Math::RiceMath::EllipticModular->Complex;
my $v = weierstrass_sigma($c->new(0.3, 0.1), $c->new(0.1, 1.2));
printf "%.9f %+.9fi\n", $v->re, $v->im;
```

Output:

```text
0.300244257 +0.098041555i
```

**Method:** Theta functions of the lattice.

## Errors

Each failure throws an object that derives from `Math::RiceMath::EllipticModular::Error`.
Catch it with `eval`. Save `$@` at once, before another `eval` can change it.
Use `->isa($error_class)` to tell a library error from another exception.

Fields of the object, read with methods:

- `->kind`: the variant name, for example `InvalidInput`.
- `->message`: the display text. Stringification gives the same text.
- `->name`: the name of the input that failed, where one applies.
- `->reason`: the cause, in words.

Failures throw an object derived from `Math::RiceMath::EllipticModular::Error`.
Catch it with `eval`, save `$@` before another eval, and use `->isa($error_class)`
to distinguish library errors from other exceptions. The example below does this
check immediately after eval. `->kind`, `->message`, `->name`, and `->reason`
provide the variant, display text, input name (where applicable), and reason.
Stringification gives the message.

- `InvalidInput`: a nonfinite input or invalid domain, such as m > 1 for K.
- `Unsupported`: a valid domain beyond a supported limit, such as 0.6 < abs(q) < 1
  in the nome-based theta functions, or a reduction matrix limit.
- `NoValue`: a pole or nonfinite result, such as K(1) or a Weierstrass lattice pole.
- `NoConvergence`: an iteration reaches its limit without satisfying its stop rule.

Each variant is also a subclass, for example `Math::RiceMath::EllipticModular::Error::InvalidInput`.

## Number types

- Real values are Perl numbers. They are double precision on a normal Perl.
- Complex values are `Math::RiceMath::EllipticModular::Complex` objects with a real and an imaginary part.
- Lists (sn, cn, dn and similar) come back as Perl lists. Call them in list context.
- `reduce_tau` gives whole numbers `a`, `b`, `c`, `d` and `eta_root`.
- This module has no single-precision mode. The Rust, Python and JavaScript pages describe `f32`. It does not apply here.

## Accuracy

The Perl tests compare each function with stored reference values.
The same values and the same tolerances are used as for the Rust library.
Every test passes. The size of the largest error is set by those tolerances.
Perl uses its own floating-point numbers and its own `sin`, `cos`, `exp` and `atan2`. A result can differ in the last digits between platforms. The Rust library gives the same bits on every platform. This module does not promise that.

## Release notes

Newest first. These are the changes that a Perl user can see.

- **Unreleased:** The Perl module is in this repository and in no package registry. Build it from a checkout, as Install says. This page now has one section for each function.
- **0.1.1 (the version of the module in the repository):** The module has the functions in the table above, the `Complex` and error classes, and a runnable example. It needs Perl 5.20 or newer.

The full list of changes is in [CHANGELOG.md](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).

## Technical notes

These notes are for people who work on the module.

### Why a pure-Perl port

Using it needs no compiler, no Rust installation and no foreign-function interface.
It uses the native floating-point numbers of Perl and its core transcendental functions.

### Tests that need the repository

The reference-value tests need the `tests/fixtures/` folder of the repository, so run the test suite from a full checkout.
A distribution tarball is checked for packaging. It does not hold those files or this page.
For detailed integral domains and class methods, read the module POD with `perldoc -l` or `perldoc perl/lib/Math/RiceMath/EllipticModular/Complete.pm`.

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

`20-docs.t` compares the first Perl block of this page byte for byte with the script, checks each output line with its document line number, runs every Perl example block of this page and compares its output with the text block after it, and checks that every optional export has an API table entry. `21-dist.t` copies `perl/` to a temporary
directory outside the checkout and runs `perl Makefile.PL`, `make distcheck`,
and `make dist`; it checks for a nonempty tarball and cleans the temporary copy.
It skips with a reason when make is missing. No generated distribution files
are left in the checkout.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-elliptic-modular/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
