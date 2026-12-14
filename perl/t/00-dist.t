package main;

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
use FindBin    qw($Bin);

# Given the distribution, when loaded, then its package is available.
use Math::RiceMath::EllipticModular ();

my $dist = "$Bin/..";
open my $manifest, '<', "$dist/MANIFEST";
my @listed = <$manifest>;
close $manifest;
chomp @listed;
s{\s.*\z}{}x for @listed;

# Generated build and metadata files are not part of the check.
my $meta_files  = qr{(?:MY)?META[.](?:yml|json)}x;
my $build_files = qr{Makefile(?:[.]old)?|pm_to_blib|blib/.*}x;
my $generated   = qr{\A(?:$meta_files|$build_files)\z}x;
@listed = grep { !/$generated/x } @listed;
my @files;
find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $name = $File::Find::name;
            $name =~ s{\A\Q$dist\E/}{}x;
            return if $name =~ /$generated/x;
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

# Given a repository checkout, when Cargo package metadata is loaded, then the Perl version agrees.
if ( -f "$dist/../Cargo.toml" ) {
    open my $cargo, '<', "$dist/../Cargo.toml";
    my @cargo = <$cargo>;
    close $cargo;
    my $in_package = 0;
    my $version;
    for my $line (@cargo) {
        if ( $line =~ /\A\[(.+)\]/x ) {
            $in_package = $1 eq 'package';
        }
        if ( $in_package && $line =~ /\Aversion\s*=\s*"([^"]+)"/x ) {
            $version = $1;
            last;
        }
    }
    ok defined $version, 'Cargo package version exists';
    my $perl_version = $Math::RiceMath::EllipticModular::VERSION;
    $perl_version =~ s/\Av//x;
    is $perl_version, $version, 'Perl version matches Cargo package';
}

# Given the strict CPAN version rule, when the version is checked, then it is strict.
require version;
ok version::is_strict($Math::RiceMath::EllipticModular::VERSION), 'VERSION is a strict version';

# Given a repository checkout, when bundled fixtures are compared, then each equals its source.
my @sources = grep {-d} ( "$dist/../tests/fixtures", "$dist/../tests/data" );
if (@sources) {
    opendir my $dh, "$dist/t/fixtures";
    my @bundled = grep { !/\A\./x } readdir $dh;
    closedir $dh;
    for my $name ( sort @bundled ) {
        my ($source) = grep { -f "$_/$name" } @sources;
        ok defined $source, "fixture has a source: $name" or next;
        is slurp_raw("$dist/t/fixtures/$name"), slurp_raw("$source/$name"),
            "fixture is byte-equal: $name";
    }
}

sub slurp_raw {
    my ($path) = @_;
    open my $fh, '<:raw', $path;
    local $/ = undef;
    my $text = <$fh>;
    close $fh;
    return $text;
}

done_testing;

1;
