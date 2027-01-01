package Math::RiceMath::EllipticModular::LSeries;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use POSIX                                  qw(acos);
use Math::RiceMath::EllipticModular::Curve ();
our $VERSION = 'v0.1.2';
our @EXPORT_OK
    = qw(frobenius_trace sato_tate_angle euler_factor l_coefficients l_series l_value_at_1);
my $E   = 'Math::RiceMath::EllipticModular::Error';
my $INF = 9**9**9;

sub _finite {
    my ($x) = @_;
    return $x == $x && $x != $INF && $x != -$INF;
}

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

sub _integer {
    my ( $x, $name, $lo, $hi ) = @_;
    return Math::RiceMath::EllipticModular::Curve::checked_integer( $x, $name, $lo, $hi );
}

sub _hasse {
    my ( $ap, $p, $name ) = @_;
    _invalid( $name, 'outside the Hasse interval' )
        if Math::BigInt->new("$ap")->bpow(2) > Math::BigInt->new("$p")->bmul(4);
    return;
}

sub frobenius_trace {
    my ( $p, $count ) = @_;
    $p     = _integer( $p,     'p',     2, '4611686018427387903' );
    $count = _integer( $count, 'count', 0, '18446744073709551615' );
    my $a = $p + 1 - $count;
    _hasse( $a, $p, 'count' );
    return 0 + $a->bstr;
}

sub sato_tate_angle {
    my ( $ap, $p ) = @_;
    $p  = _integer( $p,  'p',   2,                      '18446744073709551615' );
    $ap = _integer( $ap, 'a_p', '-9223372036854775808', '9223372036854775807' );
    _hasse( $ap, $p, 'a_p' );
    my $x = $ap->numify / ( 2 * sqrt( $p->numify ) );
    $x =  1 if $x > 1;
    $x = -1 if $x < -1;
    return acos($x);
}

sub euler_factor {
    my ( $ap, $p, $good, $s ) = @_;
    $p  = _integer( $p,  'p',   2,                      '18446744073709551615' );
    $ap = _integer( $ap, 'a_p', '-9223372036854775808', '9223372036854775807' );
    _invalid( 's',    'must be finite' ) if !defined $s    || !_finite($s);
    _invalid( 'good', 'must be 0 or 1' ) if !defined $good || ( $good != 0 && $good != 1 );
    _hasse( $ap, $p, 'a_p' ) if $good;
    my $lp  = log( $p->numify );
    my $den = 1 - $ap->numify * exp( -$s * $lp ) + ( $good ? exp( ( 1 - 2 * $s ) * $lp ) : 0 );
    "${E}::NoValue"->throw( reason => 'the Euler factor is not finite' ) if $den == 0;
    my $v = 1 / $den;
    "${E}::NoValue"->throw( reason => 'the Euler factor is not finite' ) if !_finite($v);
    return $v;
}

sub l_coefficients {
    my ( $ap, $bad ) = @_;
    _invalid( 'ap', 'ap and bad must have equal lengths' ) if @{$ap} != @{$bad};
    my @out;
    for my $n ( 1 .. @{$ap} ) {
        if ( $n == 1 ) { push @out, 1; next; }
        my $q = 2;
        $q++ while $q * $q <= $n && $n % $q;
        $q = $n if $n % $q;
        my ( $rest, $pk, $k ) = ( $n, 1, 0 );
        while ( $rest % $q == 0 ) { $rest /= $q; $pk *= $q; $k++; }
        my $v;
        if ( $rest > 1 ) { $v = Math::BigInt->new( $out[ $pk - 1 ] )->bmul( $out[ $rest - 1 ] ); }
        else {
            my $aq
                = _integer( $ap->[ $q - 1 ], 'ap', '-9223372036854775808', '9223372036854775807' );
            my $b = $bad->[ $q - 1 ];
            _invalid( 'bad', 'must be 0 or 1' ) if !defined $b || ( $b != 0 && $b != 1 );
            _invalid( 'ap',  'a bad prime trace must be -1, 0 or 1' ) if $b && abs($aq) > 1;
            _hasse( $aq, $q, 'ap' ) if !$b;
            $v
                = $k == 1
                ? $aq
                : $aq->bmul( $out[ $pk / $q - 1 ] )
                ->bsub( $b ? 0 : Math::BigInt->new( $out[ $pk / $q / $q - 1 ] )->bmul($q) );
        }
        "${E}::NoValue"->throw( reason => 'a coefficient does not fit in i64' )
            if $v < Math::BigInt->new('-9223372036854775808')
            || $v > Math::BigInt->new('9223372036854775807');
        push @out, 0 + $v->bstr;
    }
    return \@out;
}

sub _coeffs {
    my ($coeffs) = @_;
    _invalid( 'coeffs', 'must not be empty' ) if !@{$coeffs};
    return [ map { _integer( $_, 'coeffs', '-9223372036854775808', '9223372036854775807' )->numify }
            @{$coeffs} ];
}

sub l_series {
    my ( $coeffs, $s ) = @_;
    $coeffs = _coeffs($coeffs);
    _invalid( 's', 'must be finite and above 3/2' ) if !defined $s || !_finite($s) || $s <= 3 / 2;
    my ( $total, $n ) = ( 0, 0 );
    for my $a ( @{$coeffs} ) { $n++; $total += $a * exp( -$s * log($n) ); }
    my $tail
        = $s > 11 / 6 ? ( 154 / 100 ) * exp( ( 11 / 6 - $s ) * log($n) ) / ( $s - 11 / 6 ) : $INF;
    return { value => $total, tail_bound => $tail };
}

sub l_value_at_1 {
    my ( $coeffs, $conductor, $root ) = @_;
    $coeffs    = _coeffs($coeffs);
    $conductor = _integer( $conductor, 'conductor', 1, '9007199254740992' );
    _invalid( 'root_number', 'must be 1 or -1' ) if !defined $root || ( $root != 1 && $root != -1 );
    my $c = 8 * atan2( 1, 1 ) / sqrt( $conductor->numify );
    my ( $total, $n ) = ( 0, 0 );
    for my $a ( @{$coeffs} ) { $n++; $total += $a / $n * exp( -$c * $n ); }
    my $tail = 2 * exp( -$c * ( $n + 1 ) ) / ( 1 - exp( -$c ) );
    return { value => ( 1 + $root ) * $total, tail_bound => ( 1 + $root ) * $tail };
}
1;

__END__

=head1 NAME

Math::RiceMath::EllipticModular::LSeries - Frobenius traces and real L-series sums

=head1 DESCRIPTION

Exports are available from Math::RiceMath::EllipticModular. Coefficient arrays
start at a(1). L-series sums return a hash reference with C<value> and C<tail_bound>.
The tail bound and its limitations follow the existing Rust curve module:
the Dirichlet bound uses the unproved divisor estimate 1.54 n^(1/3).
No finite bound is supplied for s at or below 11/6.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
