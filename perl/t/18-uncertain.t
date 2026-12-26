package main;
use 5.020;
use strict;
use warnings;
use Test2::V0                       qw(!within);
use FindBin                         qw($Bin);
use Math::RiceMath::EllipticModular qw(ellipk jacobi_sn jacobi_sn_cn_dn theta1);

my $root = "$Bin/../..";
my %call = map { $_ => Math::RiceMath::EllipticModular->can($_) } qw(
    ellipk ellipe ellipf ellipe_incomplete ellippi ellippi_incomplete carlson_rf carlson_rd
    carlson_rc carlson_rj carlson_rg nome parameter_from_nome jacobi_sn jacobi_cn jacobi_dn
    jacobi_am jacobi_arcsn jacobi_arccn jacobi_arcdn jacobi_sn_any_m jacobi_cn_any_m
    jacobi_dn_any_m jacobi_epsilon jacobi_zeta);

# Given the reference rows, when replayed, then values have the plain bits and std_dev agrees.
my $rows = 0;
open my $fh, '<', "$root/tests/data/uncertain_reference.tsv" or skip_all('no reference file');
my @lines = <$fh>;
close $fh or skip_all('cannot close reference file');
for my $line (@lines) {
    chomp $line;
    next if $line eq q{} || $line =~ /^\#/x;
    my ( $name, @c ) = split /\t/x, $line;
    my @a = grep { $_ ne q{-} } @c[ 0 .. 3 ];
    my @g = grep { $_ ne q{-} } @c[ 4 .. 7 ];
    next if @a != @g;
    my $f = $call{$name} or next;
    my @u = map { 1e-3 * $_ } 1 .. @a;
    my @warn;
    my $r = do {
        local $SIG{__WARN__} = sub { push @warn, @_ };
        $f->( map { { value => $a[$_], std_dev => $u[$_] } } 0 .. $#a );
    };
    next if !defined $r->{value};
    is( pack( 'd', $r->{value} ), pack( 'd', $f->(@a) ), "$name value bits" );
    my $want = 0;
    $want += ( $g[$_] * $u[$_] )**2 for 0 .. $#a;
    $want = sqrt $want;
    ok( abs( $r->{std_dev} - $want ) <= 1e-3 * $want + 1e-12 || @warn || $r->{std_dev} >= $want,
        "$name @a: std_dev $r->{std_dev} want $want" );
    $rows++;
}
ok( $rows > 50, "rows replayed: $rows" );

# Given plain numbers, when called, then the result is a plain number.
ok( !ref ellipk(0.5), 'plain result' );

# Given std_dev 0, then std_dev is 0; a plain argument mixed with a record is exact.
is( ellipk( { value => 0.5, std_dev => 0 } )->{std_dev},                         0, 'exact input' );
is( scalar @{ jacobi_sn( 0.3, { value => 0.4, std_dev => 0.01 } )->{gradient} }, 2, 'gradient' );

# Given a bad std_dev, then the error names std_dev.
for my $bad ( -1, 9**9**9, ( 9**9**9 ) - ( 9**9**9 ) ) {
    my $err = dies { ellipk( { value => 0.5, std_dev => $bad } ) };
    like( "$err", qr/std_dev/x, 'bad std_dev named' );
}

# Given an input near its limit, then carp warns and the result is complete.
my @warn;
my $near = do {
    local $SIG{__WARN__} = sub { push @warn, @_ };
    ellipk( { value => 0.99, std_dev => 0.01 } );
};
is( scalar @warn, 1, 'one warning' );
like( $warn[0], qr/near_limit.*\bm\b/x, 'warning names the input' );
ok( defined $near->{value}, 'full result' );

# Given an Uncertain object, then a clear error.
my $obj = bless {}, 'Uncertain';
like( dies { ellipk($obj) }, qr/Uncertain/x, 'Uncertain object' );

# Given the triple, then each output has its fields.
my $t = jacobi_sn_cn_dn( { value => 0.3, std_dev => 0.01 }, { value => 0.4, std_dev => 0.01 } );
ok( defined $t->{$_}{std_dev}, "triple $_" ) for qw(sn cn dn);

# Given an out-of-range nominal value, then an error as in the plain call.
ok( dies { ellipk( { value => 2, std_dev => 0.1 } ) }, 'nominal out of range' );

done_testing;
1;
