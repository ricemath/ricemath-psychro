package main;

use strict;
use warnings;
use FindBin qw($Bin);
use Test2::V0;
use lib "$Bin/lib", 'perl/lib', 'lib';

BEGIN {
    my $root = -d 'perl' ? 'perl' : '.';
    skip_all('repository checkout or RICEMATH_PSYCHRO_RESULTS required')
        if !defined $ENV{RICEMATH_PSYCHRO_RESULTS} && !-e "$root/../.git";
}
use Math::RiceMath::Psychro ();
use Replay                  qw(read_results replay_line function_name);

my $path = $ENV{RICEMATH_PSYCHRO_RESULTS};
die "RICEMATH_PSYCHRO_RESULTS is not set: name the fixture results file\n" if !defined $path;

my ( $lines, $end ) = read_results($path);
my ( %seen, @diff );
for my $line ( @{$lines} ) {
    $seen{ function_name($line) }++;
    my ( $code, $bits, $detail, $kind ) = replay_line($line);
    my $want = join q{,}, @{ $line->{out} };
    my $got  = join q{,}, @{$bits};
    my @bad;
    if ( $code != $line->{code} ) {
        push @bad, "code $code vs $line->{code}";
    }
    if ( $got ne $want ) {
        push @bad, "bits $got vs $want";
    }
    if ( $detail ne $line->{detail} ) {
        push @bad, "detail $detail vs $line->{detail}";
    }
    if ( $code && $kind ne $line->{kind} ) {
        push @bad, "kind $kind vs $line->{kind}";
    }
    push @diff, "line $line->{no} " . function_name($line) . ": @bad" if @bad;
}

is( scalar @{$lines}, $end, 'the line count equals END' );
my @missing = grep { !$seen{$_} } @Math::RiceMath::Psychro::EXPORT_OK;
is( \@missing, [], 'every function has a line' );
note 'replayed lines: ', scalar @{$lines}, ', differences: ', scalar @diff;
note $_ for @diff[ 0 .. ( @diff > 10 ? 9 : $#diff ) ];
is( \@diff, [], 'every line has the same code, bits and detail' );

done_testing;

1;
