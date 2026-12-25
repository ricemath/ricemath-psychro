use strict;
use warnings;
use FindBin qw($Bin);
use Test2::V0;
use lib 'perl/lib', 'lib';

BEGIN {
    my $root = -d 'perl' ? 'perl' : '.';
    skip_all('repository checkout required') if !-e "$root/../.git";
}
use Math::RiceMath::Psychro::Comfort ();

my $root  = -d 'perl' ? q{.} : q{..};
my $start = time;

# Coverage: every function of the C header is exported and defined.
open my $hh, '<', "$root/capi/generated/ricemath_psychro_comfort.h" or die "header: $!";
my $text = do { local $/ = undef; <$hh> };
close $hh or die "close: $!";
my %args;
while ( $text =~ m/int32_t\s+rm_psychro_(\w+)\(([^)]*)\)/gx ) {
    my ( $fname, $plist ) = ( $1, $2 );
    $args{$fname} = [ map { ( split q{ } )[-1] } grep { !m/[*]/x } split /,/x, $plist ];
}
ok( scalar keys %args >= 40, 'the header lists the functions' );
my %export = map { $_ => 1 } @Math::RiceMath::Psychro::Comfort::EXPORT_OK;
is( [ grep { !$export{$_} || !Math::RiceMath::Psychro::Comfort->can($_) } sort keys %args ],
    [], 'every function is bound' );

# Plain comfort rows, 1e-9 relative.
my %count;
open my $fh, '<', "$root/tests/fixtures/comfort/comfort.tsv" or die "fixture: $!";
my @bad;
while ( my $line = <$fh> ) {
    chomp $line;
    next if $line =~ m/^\#/x;
    my ( $name, $x, $y, $want ) = split /\t/x, $line;
    next if $name !~ m/\A(?:heat_index_[fc]|wind_chill_[fc]|humidex)\z/x;
    my $got   = Math::RiceMath::Psychro::Comfort->can($name)->( $x, $y );
    my $scale = abs($want) > 1e-3 ? abs($want) : 1e-3;
    push @bad, $line if abs( $got - $want ) > 1e-9 * $scale;
    $count{$name}++;
}
close $fh or die "close: $!";
is( \@bad,              [], 'comfort rows equal the reference' );
is( scalar keys %count, 5,  'five comfort functions replayed' );
ok( ( !grep { $count{$_} < 200 } keys %count ), '200 rows each' );

# SI process rows, 1e-9 scaled. Each row is one JSON object per line.
open my $ph, '<', "$root/tests/fixtures/process/si_process.jsonl" or die "fixture: $!";
<$ph>;
my ( $rows, @pbad ) = (0);
while ( my $line = <$ph> ) {
    my ($fn)  = $line =~ m/"function":\s*"(\w+)"/x;
    my ($ins) = $line =~ m/"inputs":\s*\{([^{}]*)\}/x;
    my ($exp) = $line =~ m/"expected":\s*\{([^{}]*)\}/x;
    my %in    = $ins  =~ m/"(\w+)":\s*([-0-9.e+]+)/gx;
    my %want  = $exp  =~ m/"(\w+)":\s*([-0-9.e+]+|true|false)/gx;
    my $name  = "${fn}_si";
    my $got   = Math::RiceMath::Psychro::Comfort->can($name)->( map { $in{$_} } @{ $args{$name} } );
    $got = { ( keys %want )[0] => $got } if !ref $got;

    for my $k ( keys %want ) {
        if ( $want{$k} =~ m/true|false/x ) {
            push @pbad, "$fn $k" if ( $got->{$k} ? 'true' : 'false' ) ne $want{$k};
            next;
        }
        my $scale = abs $got->{$k} > abs $want{$k} ? abs $got->{$k} : abs $want{$k};
        $scale = 1 if $scale < 1;
        push @pbad, "$fn $k $got->{$k} vs $want{$k}"
            if abs( $got->{$k} - $want{$k} ) > 1e-9 * $scale;
    }
    $rows++;
}
close $ph or die "close: $!";
is( \@pbad, [], 'process rows equal the reference' );
ok( $rows >= 50, 'at least 50 process rows' );

# Invalid input throws the library error; the band function gives an integer.
ok( dies { Math::RiceMath::Psychro::Comfort::heat_index_f( 'nan', 0.5 ) }, 'NaN input dies' );
is( Math::RiceMath::Psychro::Comfort::humidex_band(33.0), 2, 'humidex band' );
ok( time - $start < 60, 'under one minute' );

done_testing;
