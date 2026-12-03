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

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(Error Complex Complete ellipk ellipe carlson_rf carlson_rd carlson_rc
    ellipf ellipe_incomplete carlson_rj carlson_rg ellippi ellippi_incomplete
    jacobi_sn_cn_dn jacobi_sn jacobi_cn jacobi_dn jacobi_sn_cn_dn_any_m
    jacobi_sn_any_m jacobi_cn_any_m jacobi_dn_any_m jacobi_am jacobi_arcsn jacobi_arccn
    jacobi_arcdn jacobi_epsilon jacobi_zeta);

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

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
