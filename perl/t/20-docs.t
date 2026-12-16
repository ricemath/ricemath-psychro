package main;

use strict;
use warnings;
use Carp qw(croak);
use Config;
use Test2::V0;

my $root = -d 'perl' ? 'perl' : '.';
skip_all('repository checkout required') if !-e "$root/../.git";
my $doc  = "$root/../docs/perl.md";
$doc = 'docs/perl.md' if !-f $doc;
my $script = "$root/examples/example.pl";
$script = 'perl/examples/example.pl' if !-f $script;

sub slurp {
    my ($file) = @_;
    open my $fh, '<', $file or croak "$file: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

my $text   = slurp($doc);
my $source = slurp($script);

# The block after the marker.
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $text =~ m/\Q$marker\E\n```text\n(.*?)```/sx;
ok( defined $expected, 'the document has the marker and a text block' )
    or bail_out('no expected block');

# Run the example with the same perl and the same library path.
my @inc = map {"-I$_"} grep { -d $_ } 'perl/lib', "$root/lib";
open my $run, '-|', $Config{perlpath}, @inc, $script or croak "run: $!";
my @got    = <$run>;
my $closed = close $run;
chomp @got;
ok( $closed, 'the example exits 0' );

my @want = split /\n/x, $expected;
for my $i ( 0 .. ( @got > @want ? $#got : $#want ) ) {
    my $g = $got[$i]  // '(no line)';
    my $w = $want[$i] // '(no line)';
    is( $g, $w, 'output line ' . ( $i + 1 ) . " equals the document: $w" );
}

# The perl block equals the script.
my ($block) = $text =~ m/example\.pl`:\n\n```perl\n(.*?)```\n/sx;
is( $block, $source, 'the perl block equals perl/examples/example.pl' );

# The document names every exported name.
require Math::RiceMath::Psychro;
my @names = @Math::RiceMath::Psychro::EXPORT_OK;
ok( scalar @names, 'EXPORT_OK has names' );
my @missing = grep { index( $text, "`$_`" ) < 0 } @names;
is( \@missing, [], 'the document names every name of EXPORT_OK' );

done_testing;

1;
