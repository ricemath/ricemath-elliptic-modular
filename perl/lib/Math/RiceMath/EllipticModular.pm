package Math::RiceMath::EllipticModular;

use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::RiceMath::EllipticModular::Error;
use Math::RiceMath::EllipticModular::Complex;

our $VERSION   = '0.1.0';
our @EXPORT_OK = qw(Error Complex);

sub Error   { return 'Math::RiceMath::EllipticModular::Error' }
sub Complex { return 'Math::RiceMath::EllipticModular::Complex' }

1;

__END__

=head1 NAME

Math::RiceMath::EllipticModular - Pure-Perl elliptic and modular functions

=head1 SYNOPSIS

    use Math::RiceMath::EllipticModular ();

=head1 DESCRIPTION

This distribution provides the pure-Perl port of RiceMath elliptic and modular
functions. It requires Perl 5.20 or newer and has no runtime dependency outside
the Perl core. This initial distribution scaffold exports no functions.

=head1 FUNCTIONS

=head2 Error

Gives the class name of the base error class, C<Math::RiceMath::EllipticModular::Error>.

=head2 Complex

Gives the class name of the complex number class, C<Math::RiceMath::EllipticModular::Complex>.

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
