use 5.020;
use strict;
use warnings;
use autodie;

BEGIN {
    if ( !eval { require Test2::V0; 1 } ) {
        require Test::More;
        Test::More::plan( skip_all => 'Test2::V0 is not installed' );
    }
    Test2::V0->import;
}
use File::Find qw(find);
use FindBin qw($Bin);

# Given the distribution, when loaded, then its package is available.
use Math::RiceMath::EllipticModular ();

my $dist = "$Bin/..";
open my $manifest, '<', "$dist/MANIFEST";
my @listed = map { chomp; $_ } <$manifest>;
close $manifest;
my @files;
find(
    {
        no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist\E/}{};
            push @files, $name;
        },
    },
    $dist,
);

# Given all distribution files, when compared, then MANIFEST is exact.
is [ sort @listed ], [ sort @files ], 'MANIFEST lists every distribution file exactly once';
for my $name (@listed) {
    ok -f "$dist/$name", "MANIFEST entry exists: $name";
}

# Given Cargo package metadata, when loaded, then the Perl version agrees.
open my $cargo, '<', "$dist/../Cargo.toml";
my $in_package = 0;
my $version;
while ( my $line = <$cargo> ) {
    if ( $line =~ /\A\[(.+)\]/ ) {
        $in_package = $1 eq 'package';
    }
    if ( $in_package && $line =~ /\Aversion\s*=\s*"([^"]+)"/ ) {
        $version = $1;
        last;
    }
}
close $cargo;
ok defined $version, 'Cargo package version exists';
is $Math::RiceMath::EllipticModular::VERSION, $version, 'Perl version matches Cargo package';

done_testing;
