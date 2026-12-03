package main;

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use Config                          qw(%Config);
use Cwd                             qw(abs_path getcwd);
use File::Copy                      qw(copy);
use File::Find                      qw(find);
use File::Path                      qw(make_path);
use File::Spec                      ();
use File::Temp                      qw(tempdir tempfile);
use FindBin                         qw($Bin);
use Math::RiceMath::EllipticModular ();

my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, $Config{make} ) } File::Spec->path;
plan skip_all => 'make is not installed; distribution build unavailable' if !defined $make;

my $source = abs_path("$Bin/..");
my $temp   = tempdir( CLEANUP => 1, TMPDIR => 1 );
my $dist   = "$temp/perl";

# Given the distribution, when packaged, then all writes occur in an external temporary copy.
find(
    {   no_chdir => 1,
        wanted   => sub {
            my $relative = File::Spec->abs2rel( $File::Find::name, $source );
            my $target   = File::Spec->catfile( $dist, $relative );
            if ( -d $File::Find::name ) {
                make_path($target);
            }
            elsif ( -f $File::Find::name ) {
                copy( $File::Find::name, $target ) or die "copy failed: $!";
            }
            return;
        },
    },
    $source,
);

sub run_command {
    my (@command) = @_;
    my ( $output, $path ) = tempfile( DIR => $temp );
    my $child = fork;
    die "fork failed: $!" if !defined $child;
    if ( !$child ) {
        open STDOUT, '>&', $output;
        open STDERR, '>&', $output;
        exec { $command[0] } @command or die "exec failed: $!";
    }
    waitpid $child, 0;
    my $status = $?;
    seek $output, 0, 0;
    my @output = <$output>;
    close $output;
    is $status, 0, "@command exits successfully";
    diag @output if $status;
    return join q{}, @output;
}

my $original = getcwd;
chdir $dist;
run_command( $^X, 'Makefile.PL' );
my $check = run_command( $make, 'distcheck' );
unlike $check, qr/(?:Not[ ]in[ ]MANIFEST|No[ ]such[ ]file)/x, 'distcheck has no missing files';
run_command( $make, 'dist' );
my $archive
    = 'Math-RiceMath-EllipticModular-' . $Math::RiceMath::EllipticModular::VERSION . '.tar.gz';
ok -s $archive, 'distribution tarball exists and is nonempty';
chdir $original;

done_testing;

1;
