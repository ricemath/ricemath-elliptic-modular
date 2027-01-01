package main;
use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use IO::Uncompress::Gunzip          qw(gunzip $GunzipError);
use Carp                            qw(croak);
use FindBin                         qw($Bin);
use Math::RiceMath::EllipticModular qw(curve_discriminant curve_j_invariant
    curve_j_invariant_fraction curve_is_prime curve_is_on_curve curve_neg curve_add
    curve_double curve_scalar_mul curve_point_count curve_point_count_legendre
    curve_point_count_bsgs curve_point_count_work_len frobenius_trace sato_tate_angle
    euler_factor l_coefficients l_series l_value_at_1 reduce_max_steps);

my $data;
gunzip "$Bin/data/curve.tsv.gz" => \$data or croak "cannot read curve data: $GunzipError";
if ( -f "$Bin/../../tests/data/curve.tsv" ) {
    open my $source, '<:raw', "$Bin/../../tests/data/curve.tsv";
    my $original = do { local $/ = undef; <$source> };
    close $source;
    is $data, $original, 'bundled replay is byte-equal to generated curve.tsv';
}
open my $fh, '<', \$data;
my @rows;
while ( my $line = <$fh> ) {
    next if $line =~ /^\#/x;
    chomp $line;
    push @rows, [ split /\t/x, $line ];
}
close $fh;
my @coeffs = map { $_->[2] } grep { $_->[0] eq 'coef11a1' } @rows;

sub near {
    my ( $got, $want, $label ) = @_;
    ok abs( $got - $want ) <= 64 * 2**-52 * ( 1 + abs($want) ), $label;
    return;
}

# Given generated curve rows, when replayed, then exact invariants and fractions agree.
sub replay_rows {
    for my $row (@rows) {
        my ( $tag, @v ) = @{$row};
        next if $tag eq 'count' && $v[2] > 13 && $v[2] < 1999;
        if ( $tag eq 'curve' ) {
            my ( $a, $b, $disc, $num, $den ) = @v;
            is '' . curve_discriminant( $a, $b ),                   $disc,          'discriminant';
            is [ map {"$_"} curve_j_invariant_fraction( $a, $b ) ], [ $num, $den ], 'fraction';
            near( curve_j_invariant( $a, $b ), $num / $den, 'j invariant' );
        }
        if ( $tag eq 'count' ) {
            my ( $a, $b, $p, $count ) = @v;
            ok curve_is_prime($p), 'reference modulus is prime';

            # Selected small and large primes keep this replay below one minute.
            is curve_point_count_legendre( $a, $b, $p ), $count, 'Legendre count' if $p < 2000;
            if ( $p < 20 || $p >= 2000 ) {
                is curve_point_count( $a, $b, $p ),      $count, 'point count';
                is curve_point_count_bsgs( $a, $b, $p ), $count, 'baby and giant steps';
            }
            ok curve_point_count_work_len($p) > 0, 'work length';
        }
        if ( $tag eq 'mul' ) {
            my ( $a, $b, $p, $x, $y, $k, $rx, $ry ) = @v;
            my $pt       = [ $x, $y ];
            my $expected = $rx eq '-' ? undef : [ $rx, $ry ];
            is curve_scalar_mul( $a, $b, $p, $pt, $k ), $expected, 'scalar replay';
            ok curve_is_on_curve( $a, $b, $p, $pt ), 'reference point';
            is curve_add( $a, $b, $p, $pt, curve_neg( $a, $b, $p, $pt ) ), undef,  'inverse';
            is curve_double( $a, $b, $p, $pt ), curve_add( $a, $b, $p, $pt, $pt ), 'doubling';
        }
        if ( $tag eq 'big' ) {
            my ( $a, $b, $p, @xy ) = @v;
            while (@xy) {
                my $pt = [ splice @xy, 0, 2 ];
                ok curve_is_on_curve( $a, $b, $p, $pt ), 'large exact point';
                my $negative = curve_neg( $a, $b, $p, $pt );
                ok curve_is_on_curve( $a, $b, $p, $negative ), 'large negative stays on curve';
                is curve_add( $a, $b, $p, $pt, $negative ), undef, 'large inverse';
                my $double = curve_double( $a, $b, $p, $pt );
                ok curve_is_on_curve( $a, $b, $p, $double ), 'large double stays on curve';
                is curve_scalar_mul( $a, $b, $p, $pt, 2 ), $double, 'large scalar double';
            }
        }
        if ( $tag eq 'trace' ) {
            my ( $which, $p, $trace ) = @v;
            is frobenius_trace( $p, $p + 1 - $trace ), $trace, 'trace replay';
        }
        if ( $tag eq 'angle' ) { near( sato_tate_angle( @v[ 0, 1 ] ), $v[2], 'angle' ); }
        if ( $tag eq 'euler' ) { near( euler_factor( @v[ 0 .. 3 ] ),  $v[4], 'Euler factor' ); }
        if ( $tag eq 'lseries' ) {
            my ( $s, $m, $value ) = @v;
            my $result = l_series( [ @coeffs[ 0 .. $m - 1 ] ], $s );
            near( $result->{value}, $value, 'L series' );
            ok $result->{tail_bound} > 0, 'positive tail bound';
        }
        if ( $tag eq 'lvalue11a1' ) {
            my ( $n, $w, $m, $value ) = @v;
            near( l_value_at_1( [ @coeffs[ 0 .. $m - 1 ] ], $n, $w )->{value}, $value, 'L at 1' );
        }
    }

    return;
}
replay_rows();

# Given prime coefficients from the oracle, when extended, then all 120 coefficients agree.
my @bad = (0) x @coeffs;
$bad[10] = 1;
is l_coefficients( \@coeffs, \@bad ), \@coeffs, 'coefficient recurrence replay';
is reduce_max_steps(),                1000,     'reduction iteration limit';

# Given boundary inputs, when called, then infinity and empty results are preserved.
is curve_scalar_mul( -16, 16, 5, [ 4, 4 ], 0 ), undef,    'zero scalar';
is curve_add( -16, 16, 5, undef, [ 4, 4 ] ),    [ 4, 4 ], 'identity';
is l_coefficients( [], [] ),                    [],       'empty coefficients';
is l_value_at_1( \@coeffs, 11, -1 ), { value => 0, tail_bound => 0 }, 'odd root number';
ok !curve_is_prime(3_215_031_751),             'composite pseudoprime';
ok !curve_is_prime(1),                         'one is not prime';
ok !curve_is_on_curve( -16, 16, 5, [ 5, 0 ] ), 'coordinates must be reduced';

# Given invalid domains, when evaluated, then structured errors name the failing input.
for my $case (
    [ sub { curve_discriminant( 0, 0 ) },           'a, b' ],
    [ sub { curve_point_count( 1, 1, 9 ) },         'p' ],
    [ sub { curve_point_count( -16, 16, 37 ) },     'a, b' ],
    [ sub { curve_double( -16, 16, 5, [ 0, 0 ] ) }, 'point' ],
    [ sub { frobenius_trace( 5, 100 ) },            'count' ],
    [ sub { sato_tate_angle( 100, 5 ) },            'a_p' ],
    [ sub { l_coefficients( [ 0, 9 ], [ 0, 1 ] ) }, 'ap' ],
    [ sub { l_series( [], 2 ) },                    'coeffs' ],
    [ sub { l_series( [1], 1 ) },                   's' ],
    [ sub { l_value_at_1( [1], 0, 1 ) },            'conductor' ],
    [ sub { l_value_at_1( [1], 11, 0 ) },           'root_number' ],
    )
{
    my ( $call, $name ) = @{$case};
    my $success = eval { $call->(); 1 };
    ok !$success && ref($@) && $@->name eq $name, "invalid $name";
}
done_testing;
1;
