# Perl

## Status

`perl/` contains `Math::RiceMath::EllipticModular` version 0.1.0.
It is not on CPAN and has not been published. The licence is MIT OR Apache-2.0.

## Why this route

This is a pure-Perl port: using it needs no compiler, Rust installation, or
foreign-function interface. It requires Perl 5.20 or newer and has no runtime
dependency outside the Perl core. Calculations use Perl's native floating-point
numbers and core transcendental functions; this port does not promise the
cross-platform bit identity of the Rust implementation using libm.

## Setup

From the repository root, run the example directly from the checkout:

```sh
perl -I perl/lib perl/examples/example.pl
```

For a local installation, with `make` available:

```sh
cd perl
perl Makefile.PL INSTALL_BASE="$HOME/perl5"
make
make test
make install
```

Add the installation's library directory to `PERL5LIB` as appropriate for your
Perl installation. Tests require Test2::V0; it is not a runtime dependency.
The fixture tests also need the repository's `tests/fixtures/`, so run the test
suite from a full checkout. A distribution tarball is checked for packaging;
it does not include the repository fixtures or this guide.

## API

Import functions explicitly with `use Math::RiceMath::EllipticModular qw(ellipk);`.
Nothing is exported by default. Arguments below are in call order. Real arguments
and results are Perl numbers. Complex arguments and results are
`Math::RiceMath::EllipticModular::Complex` objects, constructed with
`$class->new($re, $im)` and read with `->re` and `->im`.
Tuple results are Perl lists: call them in list context.
The parameter is **m = k²**, not the modulus k. Angles are in radians.
All numeric inputs must be finite, including both components of a complex input.

| Function | Arguments | Result |
|---|---|---|
| `Error` | none | Base error class name. |
| `Complex` | none | Complex class name. |
| `Complete` | none | Complete/incomplete integral module name. |
| `ellipk` | real `m` | Complete first-kind integral K(m); finite m < 1; pole at 1. |
| `ellipe` | real `m` | Complete second-kind integral E(m); m <= 1. |
| `carlson_rf` | real `x, y, z` | Carlson RF. |
| `carlson_rd` | real `x, y, z` | Carlson RD. |
| `carlson_rc` | real `x, y` | Carlson RC; principal value when y < 0. |
| `carlson_rj` | real `x, y, z, p` | Carlson RJ. |
| `carlson_rg` | real `x, y, z` | Carlson RG. |
| `ellipf` | real `phi, m` | Incomplete first-kind integral F(phi given m). |
| `ellipe_incomplete` | real `phi, m` | Incomplete second-kind integral E(phi given m). |
| `ellippi` | real `n, m` | Complete third-kind integral Pi(n given m). |
| `ellippi_incomplete` | real `n, phi, m` | Incomplete third-kind integral Pi(n; phi given m). |
| `nome` | real `m` in [0, 1] | Real elliptic nome q, with endpoint limits. |
| `parameter_from_nome` | real `q` in [0, 1] | Real parameter m; q >= 0.9 rounds to 1. |
| `jacobi_sn_cn_dn` | real `u, m` | List (sn, cn, dn); m in [0, 1]. |
| `jacobi_sn` | real `u, m` | Real sn; m in [0, 1]. |
| `jacobi_cn` | real `u, m` | Real cn; m in [0, 1]. |
| `jacobi_dn` | real `u, m` | Real dn; m in [0, 1]. |
| `jacobi_am` | real `u, m` | Continuous amplitude; m in [0, 1]. |
| `jacobi_sn_cn_dn_any_m` | real `u, m` | List (sn, cn, dn), for any finite m. |
| `jacobi_sn_any_m` | real `u, m` | Real sn, for any finite m. |
| `jacobi_cn_any_m` | real `u, m` | Real cn, for any finite m. |
| `jacobi_dn_any_m` | real `u, m` | Real dn, for any finite m. |
| `jacobi_arcsn` | real `x, m` | Principal inverse sn in [-K, K]; x in [-1, 1], m in [0, 1]. |
| `jacobi_arccn` | real `x, m` | Principal inverse cn in [0, 2K]; x in [-1, 1], m in [0, 1]. |
| `jacobi_arcdn` | real `x, m` | Principal inverse dn in [0, K]; 0 < m <= 1, sqrt(1-m) <= x <= 1. |
| `jacobi_epsilon` | real `u, m` | E(am(u given m) given m); m in [0, 1]. |
| `jacobi_zeta` | real `u, m` | Jacobi zeta; m in [0, 1]. |
| `jacobi_sn_cn_dn_complex` | complex `z`, real `m` | List of complex (sn, cn, dn); m in [0, 1]. |
| `jacobi_sn_complex` | complex `z`, real `m` | Complex sn; m in [0, 1]. |
| `jacobi_cn_complex` | complex `z`, real `m` | Complex cn; m in [0, 1]. |
| `jacobi_dn_complex` | complex `z`, real `m` | Complex dn; m in [0, 1]. |
| `theta1` | complex `z, q` | Complex theta1(z, q). |
| `theta2` | complex `z, q` | Complex theta2(z, q). |
| `theta3` | complex `z, q` | Complex theta3(z, q). |
| `theta4` | complex `z, q` | Complex theta4(z, q). |
| `theta1_prime` | complex `z, q` | Complex derivative of theta1 with respect to z. |
| `theta2_prime` | complex `z, q` | Complex derivative of theta2 with respect to z. |
| `theta3_prime` | complex `z, q` | Complex derivative of theta3 with respect to z. |
| `theta4_prime` | complex `z, q` | Complex derivative of theta4 with respect to z. |
| `theta_tau` | complex `z, tau` | List of complex (theta1, theta2, theta3, theta4). |
| `reduce_tau` | complex `tau` | Reduced object: tau, a, b, c, d, eta_root accessors. |
| `dedekind_eta` | complex `tau` | Complex Dedekind eta. |
| `eisenstein_e2` | complex `tau` | Complex quasi-modular E2. |
| `eisenstein_e4` | complex `tau` | Complex normalized Eisenstein E4. |
| `eisenstein_e6` | complex `tau` | Complex normalized Eisenstein E6. |
| `modular_discriminant` | complex `tau` | Complex discriminant Delta = eta^24. |
| `klein_j` | complex `tau` | Complex Klein j, normalized to j(i) = 1728. |
| `weierstrass_g2` | complex `tau` | Complex lattice invariant g2. |
| `weierstrass_g3` | complex `tau` | Complex lattice invariant g3. |
| `weierstrass_p` | complex `z, tau` | Complex Weierstrass p. |
| `weierstrass_p_prime` | complex `z, tau` | Complex derivative of p with respect to z. |
| `weierstrass_zeta` | complex `z, tau` | Complex Weierstrass zeta. |
| `weierstrass_sigma` | complex `z, tau` | Complex Weierstrass sigma, normalized to sigma(z) ~ z. |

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

## Errors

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

Each variant is also a subclass, for example
`Math::RiceMath::EllipticModular::Error::InvalidInput`.

## Lint and tests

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

## Example

This is `perl/examples/example.pl`. Run it with the command in Setup.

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
