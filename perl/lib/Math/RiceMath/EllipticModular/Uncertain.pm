package Math::RiceMath::EllipticModular::Uncertain;

use 5.020;
use strict;
use warnings;
use Carp         qw(carp croak);
use Scalar::Util qw(blessed);
use Math::RiceMath::EllipticModular::Error;

our $VERSION = 'v0.1.2';

my $E   = 'Math::RiceMath::EllipticModular::Error';
my $INF = 9**9**9;

# Name => [ number of outputs, [ input name, lower limit, upper limit ] ... ]. A limit of undef
# is no limit. Functions with a Complex argument are not in scope (real inputs only).
my $NONE = undef;
my %SPEC = (
    ellipk                => [ 1, [ m => $NONE, 1 ] ],
    ellipe                => [ 1, [ m => $NONE, 1 ] ],
    nome                  => [ 1, [ m => 0,     1 ] ],
    parameter_from_nome   => [ 1, [ q => 0,     1 ] ],
    jacobi_sn             => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_cn             => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_dn             => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_am             => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_epsilon        => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_zeta           => [ 1, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_sn_cn_dn       => [ 3, [ u => $NONE, $NONE ], [ m => 0,     1 ] ],
    jacobi_sn_cn_dn_any_m => [ 3, [ u => $NONE, $NONE ], [ m => $NONE, $NONE ] ],
    jacobi_sn_any_m       => [ 1, [ u => $NONE, $NONE ], [ m => $NONE, $NONE ] ],
    jacobi_cn_any_m       => [ 1, [ u => $NONE, $NONE ], [ m => $NONE, $NONE ] ],
    jacobi_dn_any_m       => [ 1, [ u => $NONE, $NONE ], [ m => $NONE, $NONE ] ],
    jacobi_arcsn          => [ 1, [ x => -1,    1 ],     [ m => 0,     1 ] ],
    jacobi_arccn          => [ 1, [ x => -1,    1 ],     [ m => 0,     1 ] ],
    jacobi_arcdn          => [ 1, [ x =>  0,    1 ],     [ m => 0,     1 ] ],
    carlson_rf => [ 1, [ x => 0, $NONE ], [ y => 0, $NONE ], [ z => 0, $NONE ] ],
    carlson_rd => [ 1, [ x => 0, $NONE ], [ y => 0, $NONE ], [ z => 0, $NONE ] ],
    carlson_rg => [ 1, [ x => 0, $NONE ], [ y => 0, $NONE ], [ z => 0, $NONE ] ],
    carlson_rc => [ 1, [ x => 0, $NONE ], [ y => $NONE, $NONE ] ],
    carlson_rj => [ 1, [ x => 0, $NONE ], [ y => 0, $NONE ], [ z => 0, $NONE ], [ p => 0, $NONE ] ],
    ellipf     => [ 1, [ phi => $NONE, $NONE ], [ m => $NONE, 1 ] ],
    ellipe_incomplete  => [ 1, [ phi => $NONE, $NONE ], [ m => $NONE, 1 ] ],
    ellippi            => [ 1, [ n => $NONE, 1 ], [ m => $NONE, 1 ] ],
    ellippi_incomplete => [ 1, [ n => $NONE, 1 ], [ phi => $NONE, $NONE ], [ m => $NONE, 1 ] ],
);

sub names {
    my @name = sort keys %SPEC;
    return @name;
}

# Replace the named functions of a package by wrappers. The wrapper finds out whether an
# argument is a reference only before the plain call; with no reference the plain function runs.
sub install {
    my ( $package, @name ) = @_;
    for my $name (@name) {
        no strict 'refs';          ## no critic (TestingAndDebugging::ProhibitNoStrict) -- install writes wrappers into the symbol table
        no warnings 'redefine';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- the wrapper replaces a defined sub on purpose
        my $plain = \&{"${package}::$name"};
        *{"${package}::$name"} = sub {
            for (@_) { return _call( $name, $plain, @_ ) if ref $_ }
            goto &{$plain};
        };
    }
    return 1;
}

sub _bad_std {
    my ($why) = @_;
    return "${E}::InvalidInput"->throw( name => 'std_dev', reason => $why );
}

sub _measured {
    my ( $arg, $name ) = @_;
    if ( !ref $arg ) { return ( $arg, 0 ) }
    if ( blessed $arg ) {
        croak
            "invalid input $name: an Uncertain object loses its correlations; pass { value => ..., std_dev => ... } records";
    }
    croak "invalid input $name: expected a number or a { value, std_dev } record"
        if ref $arg ne 'HASH' || !defined $arg->{value};
    _bad_std('std_dev is missing') if !defined $arg->{std_dev};
    my $s = $arg->{std_dev};
    _bad_std('std_dev must not be negative, infinite or NaN')
        if !( $s == $s ) || $s < 0 || $s == $INF;
    return ( $arg->{value}, $s );
}

# Five-point derivative with a step that halves until two steps agree. Near the edge of the
# domain a one-sided five-point formula is used.
sub _partial {
    my ( $plain, $x, $i, $k ) = @_;
    my $h    = 1e-3 * ( abs( $x->[$i] ) > 1 ? abs $x->[$i] : 1 );
    my $prev = _stencil( $plain, $x, $i, $k, $h );
    for ( 1 .. 20 ) {
        $h /= 2;
        my $d = _stencil( $plain, $x, $i, $k, $h );
        return $prev if !defined $d;
        return $d    if defined $prev && abs( $d - $prev ) <= 1e-10 * abs($d) + 1e-14;
        $prev = $d;
    }
    return $prev;
}

sub _stencil {
    my ( $plain, $x, $i, $k, $h ) = @_;
    my $at = sub {
        my ($d) = @_;
        my @v = @{$x};
        $v[$i] += $d;
        my @r = eval { $plain->(@v) };
        return if $@;
        return $r[$k];
    };
    my @c = map { $at->( $_ * $h ) } ( -2, -1, 1, 2 );
    return ( $c[0] - 8 * $c[1] + 8 * $c[2] - $c[3] ) / ( 12 * $h ) if 4 == grep {defined} @c;
    my $v0 = _v( $x, $plain, $i, $k );
    my @f  = map { $at->( $_ * $h ) } ( 1, 2, 3, 4 );
    return ( -25 * $v0 + 48 * $f[0] - 36 * $f[1] + 16 * $f[2] - 3 * $f[3] ) / ( 12 * $h )
        if 4 == grep {defined} @f;
    my @b = map { $at->( -$_ * $h ) } ( 1, 2, 3, 4 );
    return ( 25 * $v0 - 48 * $b[0] + 36 * $b[1] - 16 * $b[2] + 3 * $b[3] ) / ( 12 * $h )
        if 4 == grep {defined} @b;
    return;
}

sub _v {
    my ( $x, $plain, undef, $k ) = @_;
    my @r = $plain->( @{$x} );
    return $r[$k];
}

sub _call {
    my ( $name, $plain, @arg ) = @_;
    my $spec = $SPEC{$name} or croak "invalid input $name: the function has no uncertain form";
    my ( $outputs, @input ) = @{$spec};
    croak "wrong number of arguments for $name" if @arg != @input;
    my ( @x, @u );
    for my $i ( 0 .. $#arg ) {
        my ( $v, $s ) = _measured( $arg[$i], $input[$i][0] );
        push @x, $v;
        push @u, $s;
    }
    my @value = $plain->(@x);    # a nominal value out of range throws as in the plain call
    my ( @warn, %unavailable );
    for my $i ( 0 .. $#x ) {
        my ( $n, $lo, $hi ) = @{ $input[$i] };
        next if $u[$i] == 0;
        if (   ( defined $lo && $x[$i] - 2 * $u[$i] < $lo )
            || ( defined $hi && $x[$i] + 2 * $u[$i] > $hi ) )
        {
            push @warn, "near_limit: input $n is within 2 standard deviations of its limit";
        }
    }
    my @name = $outputs == 1 ? ('value') : (qw(sn cn dn));
    my %out;
    my $any = 0;
    for my $k ( 0 .. $outputs - 1 ) {
        my @g = map { $u[$_] == 0 ? 0 : _partial( $plain, \@x, $_, $k ) } 0 .. $#x;
        if ( grep { !defined } @g ) {
            $unavailable{ $name[$k] } = 'the gradient is not available near the edge of the domain';
            $out{ $name[$k] }         = { value => undef, std_dev => undef, gradient => [] };
            next;
        }
        $any = 1;
        my $var = 0;
        $var += ( $g[$_] * $u[$_] )**2 for 0 .. $#x;
        $out{ $name[$k] } = { value => $value[$k], std_dev => sqrt($var), gradient => \@g };
    }
    "${E}::NoValue"->throw( reason => 'no output has an uncertain value' ) if !$any;
    carp $_ for @warn;
    my %extra = ( warnings => \@warn, unavailable => \%unavailable );
    return $outputs == 1 ? { %{ $out{value} }, %extra } : { %out, %extra };
}

1;

=head1 NAME

Math::RiceMath::EllipticModular::Uncertain - Numbers with a standard deviation for the real functions

=head1 SYNOPSIS

    use Math::RiceMath::EllipticModular qw(ellipk);
    my $r = ellipk( { value => 0.5, std_dev => 0.01 } );
    # $r->{value}, $r->{std_dev}, $r->{gradient}, $r->{warnings}, $r->{unavailable}

=head1 DESCRIPTION

This module is part of L<Math::RiceMath::EllipticModular>. It makes each real function accept a
record C<{ value =E<gt> ..., std_dev =E<gt> ... }> for any argument, mixed with plain numbers.
A call with no reference runs the plain function. The inputs count as independent. The gradient is
found by numeric differences of the plain function. Seams of a function are not detected here.

=head1 FUNCTIONS

=head2 install

C<install(package, names)> wraps the named functions of a package.

=head2 names

C<names()> returns the names of the functions that accept a record.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 LICENSE

Copyright Kevin J. Rice.

Licensed under MIT OR Apache-2.0, at your option.

=cut
