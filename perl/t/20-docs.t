package main;

use strict;
use warnings;
use Carp qw(croak);
use Config;
use File::Temp qw(tempfile);
use Test2::V0;

my $root = -d 'perl' ? 'perl' : '.';
skip_all('repository checkout required') if !-e "$root/../.git";
my $doc = "$root/../docs/perl.md";
$doc = 'docs/perl.md' if !-f $doc;
my $script = "$root/examples/example.pl";
$script = 'perl/examples/example.pl' if !-f $script;
my @inc = map {"-I$_"} grep { -d $_ } 'perl/lib', "$root/lib";

sub slurp {
    my ($file) = @_;
    open my $fh, '<', $file or croak "$file: $!";
    local $/ = undef;
    my $text = <$fh>;
    close $fh or croak "close: $!";
    return $text;
}

# Run a script with the same perl and library path; give its output.
sub run_script {
    my ($file) = @_;
    open my $run, '-|', $Config{perlpath}, @inc, $file or croak "run: $!";
    local $/ = undef;
    my $out = <$run> // q{};
    close $run or return "the script failed: $file";
    return $out;
}

sub run_code {
    my ($code) = @_;
    my ( $fh, $file ) = tempfile( SUFFIX => '.pl', UNLINK => 1 );
    print {$fh} $code or croak "print: $!";
    close $fh         or croak "close: $!";
    return run_script($file);
}

my $text   = slurp($doc);
my $source = slurp($script);

# The quick start block equals the script, and its output equals the run.
my ($block) = $text =~ m/example\.pl`:\n\n```perl\n(.*?)```\n/sx;
is( $block, $source, 'the perl block equals perl/examples/example.pl' );
my $marker = '<!-- expected output of perl/examples/example.pl -->';
my ($expected) = $text =~ m/\Q$marker\E\n```text\n(.*?)```/sx;
is( $expected, run_script($script), 'the output block equals a run of the script' );

# Every other "perl block, Output, text block" gives the printed output.
my @pairs = $text =~ m/```perl\n((?:(?!```).)*)```\n\nOutput:\n\n```text\n(.*?)```/gsx;
ok( @pairs >= 2, 'the document has examples with output' );
while ( my ( $code, $out ) = splice @pairs, 0, 2 ) {
    my ($use) = $code =~ m/Psychro[ ]qw\(([^)]*)\)/x;
    is( run_code($code), $out, "the example of $use prints the document output" );
}

# Every exported function has its own section with all 7 fields.
require Math::RiceMath::Psychro;
my @names = @Math::RiceMath::Psychro::EXPORT_OK;
ok( scalar @names, 'EXPORT_OK has names' );
my %section = $text =~ m/^\#\#\#[ ]`(\w+)`\n(.*?)(?=^\#\#)/gmsx;
my @fields  = ( 'In plain words', qw(Call Inputs Result Errors Example Method) );
my @faults;
for my $name (@names) {
    my $base = $name =~ s/_(?:si|ip)(?:32)?\z//rx;
    my $body = $section{$base};
    if ( !defined $body ) {
        push @faults, "$name: no section";
        next;
    }
    push @faults, map {"$name: no $_"} grep { index( $body, "**$_:**" ) < 0 } @fields;
    push @faults, "$name: not in Call"
        if $body !~ m/\*\*Call:\*\*(?:(?!\*\*Inputs).)*::$name\(/sx;
    push @faults, "$name: no inputs table"
        if index( $body, '| Name | Type | Unit | Meaning | Limits |' ) < 0;
    push @faults, "$name: no runnable example"
        if $body !~ m/\*\*Example:\*\*\n\n```perl\n.*?\nOutput:\n\n```text\n/sx;
}
is( \@faults, [], 'every exported function has a complete section' );

# Page frame and banned words.
like( $text, qr/\A\#[ ][^\n]+\n\n\*\*Languages:\*\*/x,          'title, then the Languages bar' );
like( $text, qr/justanyone\.com.*<!--[ ]user-page[ ]-->\n\z/sx, 'footer and user-page marker' );
my @order = map { index $text, "\n## $_\n" } (
    'Install',      'Quick start', 'Functions',     'Errors',
    'Number types', 'Accuracy',    'Release notes', 'Help',
    'Technical notes'
);
ok( $order[0] > 0, 'the page has an Install section' );
is( \@order, [ sort { $a <=> $b } @order ], 'the sections are in order' );
my @banned = (
    '## Status',
    '## Why this route',
    '## Lint and tests',
    'PLAN.md',
    'dev-0',
    'mutants',
    'fixture',
    'route O',
    'route X',
    'names no overlap'
);
is( [ grep { index( $text, $_ ) >= 0 } @banned ], [], 'no internal terms' );

done_testing;

1;
