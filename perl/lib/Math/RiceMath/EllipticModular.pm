package Math::RiceMath::EllipticModular;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::EllipticModular::Error;
use Math::RiceMath::EllipticModular::Complex;
use Math::RiceMath::EllipticModular::Complete qw(ellipk ellipe carlson_rf carlson_rd carlson_rc
    ellipf ellipe_incomplete carlson_rj carlson_rg ellippi ellippi_incomplete);

use Math::RiceMath::EllipticModular::Jacobi
    qw(jacobi_sn_cn_dn jacobi_sn jacobi_cn jacobi_dn jacobi_sn_cn_dn_any_m
    jacobi_sn_any_m jacobi_cn_any_m jacobi_dn_any_m jacobi_am jacobi_arcsn jacobi_arccn
    jacobi_arcdn jacobi_epsilon jacobi_zeta);
use Math::RiceMath::EllipticModular::JacobiComplex
    qw(jacobi_sn_cn_dn_complex jacobi_sn_complex jacobi_cn_complex jacobi_dn_complex);
use Math::RiceMath::EllipticModular::ModularGroup qw(reduce_tau);
use Math::RiceMath::EllipticModular::Eta          qw(dedekind_eta eisenstein_e2);

use Math::RiceMath::EllipticModular::Nome  qw(nome parameter_from_nome);
use Math::RiceMath::EllipticModular::Theta qw(theta1 theta2 theta3 theta4
    theta1_prime theta2_prime theta3_prime theta4_prime theta_tau);

use Math::RiceMath::EllipticModular::Modular
    qw(eisenstein_e4 eisenstein_e6 modular_discriminant klein_j
    weierstrass_g2 weierstrass_g3 weierstrass_p weierstrass_p_prime weierstrass_zeta weierstrass_sigma);

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(eisenstein_e4 eisenstein_e6 modular_discriminant klein_j
    weierstrass_g2 weierstrass_g3 weierstrass_p weierstrass_p_prime weierstrass_zeta weierstrass_sigma
    Error Complex Complete ellipk ellipe carlson_rf carlson_rd carlson_rc
    ellipf ellipe_incomplete carlson_rj carlson_rg ellippi ellippi_incomplete
    jacobi_sn_cn_dn jacobi_sn jacobi_cn jacobi_dn jacobi_sn_cn_dn_any_m
    jacobi_sn_any_m jacobi_cn_any_m jacobi_dn_any_m jacobi_am jacobi_arcsn jacobi_arccn
    jacobi_arcdn jacobi_epsilon jacobi_zeta
    jacobi_sn_cn_dn_complex jacobi_sn_complex jacobi_cn_complex jacobi_dn_complex
    reduce_tau dedekind_eta eisenstein_e2 nome parameter_from_nome
    theta1 theta2 theta3 theta4 theta1_prime theta2_prime theta3_prime theta4_prime theta_tau);

sub Error    { return 'Math::RiceMath::EllipticModular::Error' }
sub Complex  { return 'Math::RiceMath::EllipticModular::Complex' }
sub Complete { return 'Math::RiceMath::EllipticModular::Complete' }

1;

__END__

=head1 NAME

Math::RiceMath::EllipticModular - Pure-Perl elliptic and modular functions

=head1 SYNOPSIS

    use Math::RiceMath::EllipticModular ();

=head1 DESCRIPTION

This distribution provides the pure-Perl port of RiceMath elliptic and modular
functions. It requires Perl 5.20 or newer and has no runtime dependency outside
the Perl core. Functions are exported on request.

=head1 FUNCTIONS

=head2 Error

Gives the class name of the base error class, C<Math::RiceMath::EllipticModular::Error>.

=head2 Complex

Gives the class name of the complex number class, C<Math::RiceMath::EllipticModular::Complex>.

=head2 Complete

Gives the class name of the module with the complete and incomplete integrals,
C<Math::RiceMath::EllipticModular::Complete>.

=head2 ellipk, ellipe, carlson_rf, carlson_rd, carlson_rc, ellipf, ellipe_incomplete, carlson_rj, carlson_rg, ellippi, ellippi_incomplete

Re-exported on request from L<Math::RiceMath::EllipticModular::Complete>.

=head2 jacobi_sn_cn_dn jacobi_sn jacobi_cn jacobi_dn jacobi_sn_cn_dn_any_m jacobi_sn_any_m jacobi_cn_any_m jacobi_dn_any_m jacobi_am jacobi_arcsn jacobi_arccn jacobi_arcdn jacobi_epsilon jacobi_zeta

Re-exported on request from L<Math::RiceMath::EllipticModular::Jacobi>.

=head2 jacobi_sn_cn_dn_complex jacobi_sn_complex jacobi_cn_complex jacobi_dn_complex

Re-exported on request from L<Math::RiceMath::EllipticModular::JacobiComplex>.

=head2 reduce_tau

Re-exported on request from L<Math::RiceMath::EllipticModular::ModularGroup>.

=head2 dedekind_eta eisenstein_e2

Re-exported on request from L<Math::RiceMath::EllipticModular::Eta>.

=head2 nome parameter_from_nome

Re-exported on request from L<Math::RiceMath::EllipticModular::Nome>.

=head2 theta1 theta2 theta3 theta4 theta1_prime theta2_prime theta3_prime theta4_prime theta_tau

Re-exported on request from L<Math::RiceMath::EllipticModular::Theta>.

=head2 eisenstein_e4 eisenstein_e6 modular_discriminant klein_j weierstrass_g2 weierstrass_g3 weierstrass_p weierstrass_p_prime weierstrass_zeta weierstrass_sigma

Re-exported on request from L<Math::RiceMath::EllipticModular::Modular>.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
