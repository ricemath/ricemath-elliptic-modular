package main;

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use File::Temp                      ();
use FindBin                         qw($Bin);
use Math::RiceMath::EllipticModular ();

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path;
    local $/ = undef;
    my $text = <$file>;
    close $file;
    return $text;
}

my $doc_path = "$Bin/../../docs/perl.md";

# Given the checkout, when the guide is read, then it must exist.
ok -f $doc_path, 'Perl guide exists' or bail_out('missing docs/perl.md');
my $doc = read_text($doc_path);
my ($script) = substr( $doc, index $doc, '## Quick start' ) =~ / ^ ```perl \n (.*?) ^ ``` $ /xms;

# Given the guide, when its Perl block is read, then it equals the runnable example.
is $script, read_text("$Bin/../examples/example.pl"), 'documented script equals example';

my $marker = '<!-- expected output of perl/examples/example.pl -->';
my $start  = index $doc, $marker;
ok $start >= 0, 'expected output marker exists' or bail_out('missing output marker');
my $after_marker = substr $doc, $start + length $marker;
my ($expected)   = $after_marker =~ / \A \n ```text \n (.*?) ^ ``` $ /xms;
ok defined $expected, 'expected output marker and text block exist'
    or bail_out('missing example output block');
open my $example, '-|', $^X, "-I$Bin/../lib", "$Bin/../examples/example.pl";
my @actual = <$example>;
close $example;
is $?, 0, 'example exits successfully';
my @expected = split /\n/x, $expected;
is scalar @actual, scalar @expected, 'example output line count';
my $prefix     = substr $doc, 0, index $doc, $expected;
my $first_line = 1 + ( $prefix =~ tr/\n/\n/ );

# Given a changed output line, when compared, then the failure names its document line.
for my $index ( 0 .. $#expected ) {
    is $actual[$index], "$expected[$index]\n",
        'docs/perl.md line ' . ( $first_line + $index ) . ': example output';
}

# Given every optional export, when the API table is read, then its name is present.
for my $name (@Math::RiceMath::EllipticModular::EXPORT_OK) {
    like $doc, qr/^\|[ ](?:\[)?`\Q$name\E`/xm, "API table documents $name";
}

# Given each Perl example block after the quick start, when it runs, then its output equals the text block after it.
my $count      = 0;
my $body       = qr/ (?: (?! ^ ``` ) . )* /xms;
my $perl_block = qr/ ^ ```perl \n ( $body ) ^ ``` \n \n+ /xms;
my $note       = qr/ (?: <!--[^\n]*--> \n )? (?: Output: \n \n )? /xms;
my $text_block = qr/ ```text \n ( $body ) ^ ``` $ /xms;
while ( $doc =~ /$perl_block $note $text_block/xmsg ) {
    my ( $code, $want ) = ( $1, $2 );
    my $line = 1 + ( substr( $doc, 0, $-[0] ) =~ tr/\n/\n/ );
    $count++;
    my $tmp = File::Temp->new( SUFFIX => '.pl' );
    print {$tmp} $code;
    close $tmp;
    open my $run, '-|', $^X, "-I$Bin/../lib", $tmp->filename;
    my $got = do { local $/ = undef; <$run> };
    { no autodie qw(close); close $run; }
    is $got, $want, "docs/perl.md line $line: example output";
}
my $sections = () = $doc =~ /^ \*\*Example:\*\* $/xmsg;
is $count, $sections + 2,
    'one run for each function example, the quick start and the error program';

done_testing;

1;
