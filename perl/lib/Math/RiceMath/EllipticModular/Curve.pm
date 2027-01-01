package Math::RiceMath::EllipticModular::Curve;
use 5.020;
use strict;
use warnings;
use Exporter qw(import);
use Math::BigInt;
use POSIX qw(isfinite);
use Math::RiceMath::EllipticModular::Error;
our $VERSION   = 'v0.1.2';
our @EXPORT_OK = qw(curve_discriminant curve_j_invariant curve_j_invariant_fraction
    curve_is_prime curve_is_on_curve curve_neg curve_add curve_double curve_scalar_mul
    curve_point_count curve_point_count_legendre curve_point_count_bsgs curve_point_count_work_len);
my $E = 'Math::RiceMath::EllipticModular::Error';

sub _invalid {
    my ( $name, $reason ) = @_;
    return "${E}::InvalidInput"->throw( name => $name, reason => $reason );
}

sub checked_integer {
    my ( $x, $name, $lo, $hi ) = @_;
    _invalid( $name, 'must be an integer in range' )
        if !defined $x || "$x" !~ /\A-?\d+\z/x;
    my $n = Math::BigInt->new("$x");
    _invalid( $name, 'must be an integer in range' ) if $n < $lo || $n > $hi;
    return $n;
}

sub _sum {
    my ( $aa, $bb ) = @_;
    $aa = checked_integer( $aa, 'a', '-9223372036854775808', '9223372036854775807' );
    $bb = checked_integer( $bb, 'b', '-9223372036854775808', '9223372036854775807' );
    my $s = $aa->copy->bpow(3)->bmul(4)->badd( $bb->copy->bpow(2)->bmul(27) );
    _invalid( 'a, b', 'the discriminant is 0' ) if $s == 0;
    my $limit = Math::BigInt->new(2)->bpow(127);
    "${E}::NoValue"->throw( reason => 'the discriminant does not fit in i128' )
        if $s < -$limit || $s >= $limit || -16 * $s < -$limit || -16 * $s >= $limit;
    return ( $aa, $s );
}

sub curve_discriminant {
    my ( $aa,   $bb ) = @_;
    my ( undef, $s )  = _sum( $aa, $bb );
    return $s->bmul(-16);
}

sub curve_j_invariant_fraction {
    my ( $aa, $bb )         = @_;
    my ( $coefficient, $s ) = _sum( $aa, $bb );
    my $n     = $coefficient->bpow(3)->bmul(6912);
    my $limit = Math::BigInt->new(2)->bpow(127);
    "${E}::NoValue"->throw( reason => 'the numerator does not fit in i128' )
        if $n < -$limit || $n >= $limit;
    my $g = $n->copy->babs->bgcd($s);
    $n->bdiv($g);
    $s->bdiv($g);
    if ( $s < 0 ) { $n->bneg; $s->bneg; }
    return ( $n, $s );
}

sub curve_j_invariant {
    my ( $aa, $bb ) = @_;
    my ( $n,  $d )  = curve_j_invariant_fraction( $aa, $bb );
    return $n->numify / $d->numify;
}

sub curve_is_prime {
    my ($n) = @_;
    $n = checked_integer( $n, 'n', 0, '18446744073709551615' );
    return 0 if $n < 2;
    my @witnesses = ( 2, 3, 5, 7, 11, 13, 17, 19, 23, 29, 31, 37 );
    for my $q (@witnesses) {
        return 1 if $n == $q;
        return 0 if $n->copy->bmod($q) == 0;
    }
    my $d = $n->copy->bdec;
    my $s = 0;
    while ( $d->is_even ) { $d->brsft(1); $s++; }
    for my $aa (@witnesses) {
        my $x = Math::BigInt->new($aa)->bmodpow( $d, $n );
        next if $x == 1 || $x == $n - 1;
        my $pass = 0;
        for ( 1 .. $s - 1 ) {
            $x->bmul($x)->bmod($n);
            if ( $x == $n - 1 ) { $pass = 1; last; }
        }
        return 0 if !$pass;
    }
    return 1;
}

# Native products below 2^52 are exact; wider products stay in core Math::BigInt.
sub _mul {
    my ( $aa, $bb, $p ) = @_;
    return ( $aa * $bb ) % $p if $p < 2**26;
    return 0 + Math::BigInt->new("$aa")->bmul("$bb")->bmod("$p")->bstr;
}

sub _pow {
    my ( $aa, $n, $p ) = @_;
    return 0 + Math::BigInt->new("$aa")->bmodpow( "$n", "$p" )->bstr if $p >= 2**26;
    my $r = 1;
    while ( $n > 0 ) {
        $r  = _mul( $r,  $aa, $p ) if $n % 2;
        $aa = _mul( $aa, $aa, $p );
        { use integer; $n /= 2; }
    }
    return $r;
}

sub _field {
    my ( $aa, $bb, $p ) = @_;
    $p = checked_integer( $p, 'p', 5, '4611686018427387903' );
    _invalid( 'p', 'must be prime' ) if !curve_is_prime($p);
    $aa = checked_integer( $aa, 'a', '-9223372036854775808', '9223372036854775807' )->bmod($p);
    $bb = checked_integer( $bb, 'b', '-9223372036854775808', '9223372036854775807' )->bmod($p);
    my $disc = $aa->copy->bpow(3)->bmul(4)->badd( $bb->copy->bpow(2)->bmul(27) )->bmod($p);
    _invalid( 'a, b', 'singular modulo p' ) if $disc == 0;
    return [ map { 0 + $_->bstr } ( $aa, $bb, $p ) ];
}

sub _rhs {
    my ( $c, $x ) = @_;
    my ( $aa, $bb, $p ) = @{$c};
    return ( _mul( ( _mul( $x, $x, $p ) + $aa ) % $p, $x, $p ) + $bb ) % $p;
}

sub _on {
    my ( $c, $pt ) = @_;
    return 1 if !defined $pt;
    return 0 if ref($pt) ne 'ARRAY' || @{$pt} != 2;
    my $p = $c->[2];
    for my $v ( @{$pt} ) { return 0 if !defined $v || "$v" !~ /\A\d+\z/x || $v >= $p; }
    return _mul( $pt->[1], $pt->[1], $p ) == _rhs( $c, $pt->[0] );
}

sub _point {
    my ( $c, $pt ) = @_;
    _invalid( 'point', 'must be on the curve with reduced coordinates' ) if !_on( $c, $pt );
    return;
}

sub curve_is_on_curve {
    my ( $aa, $bb, $p, $pt ) = @_;
    return _on( _field( $aa, $bb, $p ), $pt );
}

sub _neg {
    my ( $c, $pt ) = @_;
    return defined $pt ? [ $pt->[0], ( $c->[2] - $pt->[1] ) % $c->[2] ] : undef;
}

sub _add {
    my ( $c, $u, $v ) = @_;
    return $v if !defined $u;
    return $u if !defined $v;
    my ( $aa, undef, $p ) = @{$c};
    my ( $x,   $y )  = @{$u};
    my ( $xx,  $yy ) = @{$v};
    my ( $num, $den );
    if ( $x == $xx ) {
        return if ( $y + $yy ) % $p == 0;
        $num = ( 3 * _mul( $x, $x, $p ) + $aa ) % $p;
        $den = ( 2 * $y ) % $p;
    }
    else { $num = ( $yy + $p - $y ) % $p; $den = ( $xx + $p - $x ) % $p; }
    my $s  = _mul( $num, _pow( $den, $p - 2, $p ), $p );
    my $rx = ( _mul( $s, $s, $p ) + 2 * $p - $x - $xx ) % $p;
    return [ $rx, ( _mul( $s, ( $x + $p - $rx ) % $p, $p ) + $p - $y ) % $p ];
}

sub _scale {
    my ( $c, $pt, $k ) = @_;
    my $r;
    while ( $k > 0 ) {
        $r  = _add( $c, $r,  $pt ) if $k % 2;
        $pt = _add( $c, $pt, $pt );
        { use integer; $k /= 2; }
    }
    return $r;
}

sub curve_neg {
    my ( $aa, $bb, $p, $pt ) = @_;
    my $c = _field( $aa, $bb, $p );
    _point( $c, $pt );
    return _neg( $c, $pt );
}

sub curve_add {
    my ( $aa, $bb, $p, $u, $v ) = @_;
    my $c = _field( $aa, $bb, $p );
    _point( $c, $u );
    _point( $c, $v );
    return _add( $c, $u, $v );
}

sub curve_double {
    my ( $aa, $bb, $p, $pt ) = @_;
    return curve_add( $aa, $bb, $p, $pt, $pt );
}

sub curve_scalar_mul {
    my ( $aa, $bb, $p, $pt, $k ) = @_;
    my $c = _field( $aa, $bb, $p );
    _point( $c, $pt );
    $k = checked_integer( $k, 'k', 0, '18446744073709551615' );
    my $r;
    while ( $k > 0 ) {
        $r  = _add( $c, $r,  $pt ) if $k->is_odd;
        $pt = _add( $c, $pt, $pt );
        $k->brsft(1);
    }
    return $r;
}

sub curve_point_count_work_len {
    my ($p) = @_;
    $p = checked_integer( $p, 'p', 0, '18446744073709551615' );
    my $r = $p->bsqrt->binc->bmul(4)->binc->bsqrt->bdiv(2)->binc;
    return 0 + $r->bstr;
}

sub _half {
    my ($n) = @_;
    use integer;
    return $n / 2;
}

sub _legendre {
    my ( $r, $p ) = @_;
    my $v = _pow( $r, _half( $p - 1 ), $p );
    return $v == 0 ? 0 : $v == 1 ? 1 : -1;
}

sub curve_point_count_legendre {
    my ( $aa, $bb, $p ) = @_;
    my $c     = _field( $aa, $bb, $p );
    my $count = $p + 1;
    for my $x ( 0 .. $p - 1 ) { $count += _legendre( _rhs( $c, $x ), $p ); }
    return $count;
}

# Tonelli and Shanks, used only to choose points for the count.
sub _sqrt_mod {
    my ( $aa, $p ) = @_;
    return 0 if $aa == 0;
    return   if _legendre( $aa, $p ) != 1;
    my ( $q, $s ) = ( $p - 1, 0 );
    while ( $q % 2 == 0 ) {
        { use integer; $q /= 2; }
        $s++;
    }
    my $z = 2;
    $z++ while _legendre( $z, $p ) != -1;
    my ( $c, $r, $t, $m )
        = ( _pow( $z, $q, $p ), _pow( $aa, _half( $q + 1 ), $p ), _pow( $aa, $q, $p ), $s );
    while ( $t != 1 ) {
        my ( $i, $v ) = ( 0, $t );
        while ( $v != 1 && $i < $m ) { $v = _mul( $v, $v, $p ); $i++; }
        return if $i >= $m;
        my $bb = $c;
        for ( 1 .. $m - $i - 1 ) { $bb = _mul( $bb, $bb, $p ); }
        $r = _mul( $r,  $bb, $p );
        $c = _mul( $bb, $bb, $p );
        $t = _mul( $t,  $c,  $p );
        $m = $i;
    }
    return $r;
}

sub _key {
    my ($pt) = @_;
    return defined $pt ? join q{,}, @{$pt} : 'O';
}

# Complete points in a baby table ensure that both signs are distinguished.
sub _candidates {
    my ( $c, $pt, $lo, $hi, $m ) = @_;
    my %baby;
    my $r;
    for my $j ( 0 .. $m - 1 ) {
        my $key = _key($r);
        return if exists $baby{$key};
        $baby{$key} = $j;
        $r = _add( $c, $r, $pt );
    }
    my $base  = $lo + $m - 1;
    my $giant = _scale( $c, $pt, $m );
    $r = _scale( $c, $pt, $base );
    my @out;
    while ( $base - $m + 1 <= $hi ) {
        my $j = $baby{ _key($r) };
        push @out, $base - $j if defined $j && $base - $j <= $hi;
        $base += $m;
        $r = _add( $c, $r, $giant );
    }
    return @out <= 64 ? \@out : undef;
}

sub curve_point_count_bsgs {
    my ( $aa, $bb, $p ) = @_;
    my $c = _field( $aa, $bb, $p );
    return curve_point_count_legendre( $aa, $bb, $p ) if $p < 101;
    my $radius = 2 * ( 0 + Math::BigInt->new("$p")->bsqrt->bstr + 1 );
    my ( $lo, $hi ) = ( $p + 1 - $radius, $p + 1 + $radius );
    my $m = 2 * curve_point_count_work_len($p) + 1;
    my $d = 2;
    $d++ while _legendre( $d, $p ) != -1;
    my $d2    = _mul( $d, $d, $p );
    my $twist = [ _mul( $c->[0], $d2, $p ), _mul( $c->[1], _mul( $d2, $d, $p ), $p ), $p ];
    my ( $x, $tx ) = ( 0, 0 );
    my $candidates;

    for my $trial ( 0 .. 199 ) {
        my $on_twist = defined $candidates && $trial % 2;
        my $cc       = $on_twist ? $twist : $c;
        my $pt;
        for ( 1 .. 1000 ) {
            my $xx = $on_twist ? $tx++ : $x++;
            $xx %= $p;
            my $y = _sqrt_mod( _rhs( $cc, $xx ), $p );
            if ( defined $y ) { $pt = [ $xx, $y ]; last; }
        }
        next if !defined $pt;
        if ( !defined $candidates ) { $candidates = _candidates( $c, $pt, $lo, $hi, $m ); }
        else {
            $candidates = [ grep { !defined _scale( $cc, $pt, $on_twist ? 2 * $p + 2 - $_ : $_ ) }
                    @{$candidates} ];
        }
        return $candidates->[0] if defined $candidates && @{$candidates} == 1;
    }
    return "${E}::NoConvergence"->throw( reason => 'the point count did not leave one candidate' );
}

sub curve_point_count {
    my ( $aa, $bb, $p ) = @_;
    return $p <= 4096
        ? curve_point_count_legendre( $aa, $bb, $p )
        : curve_point_count_bsgs( $aa, $bb, $p );
}
1;

__END__

=head1 NAME

Math::RiceMath::EllipticModular::Curve - Exact curve invariants and prime field arithmetic

=head1 DESCRIPTION

Functions are exported on request through Math::RiceMath::EllipticModular.
The curve is y squared = x cubed + a x + b. The public call forms and errors
are documented in that package. Integer products use the core Math::BigInt
module when native double precision cannot represent them exactly.
Point counts use Legendre sums or baby and giant steps in the Hasse interval,
with points of the quadratic twist to resolve ambiguous candidates.
These operations have variable running time and are for numerical mathematics.

=head1 LICENSE

Copyright Kevin J. Rice. Licensed under MIT OR Apache-2.0.

=cut
