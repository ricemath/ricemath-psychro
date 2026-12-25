package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use lib 'perl/lib', 'lib';

BEGIN {
    my $root = -d 'perl' ? 'perl' : '.';
    skip_all('repository checkout required') if !-e "$root/../.git";
}
use Math::RiceMath::Psychro::Comfort ();

my $root  = -d 'perl' ? q{.} : q{..};
my $start = time;
my $cmf   = 'Math::RiceMath::Psychro::Comfort';

# Read one file whole as a list of lines.
sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    return @lines;
}

# Argument names of every function of the C header.
sub header_args {
    my $text = join q{}, read_lines("$root/capi/generated/ricemath_psychro_comfort.h");
    my %args;
    while ( $text =~ m/int32_t\s+rm_psychro_(\w+)\(([^)]*)\)/gx ) {
        my ( $fname, $plist ) = ( $1, $2 );
        $args{$fname} = [ map { ( split q{ } )[-1] } grep { !m/[*]/x } split /,/x, $plist ];
    }
    return \%args;
}

# Plain comfort rows, 1e-9 relative. Returns the bad rows and the row count per function.
sub check_comfort_rows {
    my ( %count, @bad );
    for my $line ( read_lines("$root/tests/fixtures/comfort/comfort.tsv") ) {
        chomp $line;
        next if $line =~ m/^\#/x;
        my ( $name, $x, $y, $want ) = split /\t/x, $line;
        next if $name !~ m/\A(?:heat_index_[fc]|wind_chill_[fc]|humidex)\z/x;
        my $got   = $cmf->can($name)->( $x, $y );
        my $scale = abs($want) > 1e-3 ? abs($want) : 1e-3;
        push @bad, $line if abs( $got - $want ) > 1e-9 * $scale;
        $count{$name}++;
    }
    return ( \@bad, \%count );
}

# Compare one result field with the wanted text; return a message or undef.
sub field_diff {
    my ( $fn, $k, $got, $want ) = @_;
    if ( $want =~ m/true|false/x ) {
        return ( $got ? 'true' : 'false' ) ne $want ? "$fn $k" : undef;
    }
    my $scale = abs $got > abs $want ? abs $got : abs $want;
    $scale = 1 if $scale < 1;
    return abs( $got - $want ) > 1e-9 * $scale ? "$fn $k $got vs $want" : undef;
}

# SI process rows, 1e-9 scaled. Each row is one JSON object per line.
sub check_process_rows {
    my ($args) = @_;
    my @lines = read_lines("$root/tests/fixtures/process/si_process.jsonl");
    shift @lines;
    my @pbad;
    for my $line (@lines) {
        my ($fn)  = $line =~ m/"function":\s*"(\w+)"/x;
        my ($ins) = $line =~ m/"inputs":\s*\{([^{}]*)\}/x;
        my ($exp) = $line =~ m/"expected":\s*\{([^{}]*)\}/x;
        my %in    = $ins  =~ m/"(\w+)":\s*([-0-9.e+]+)/gx;
        my %want  = $exp  =~ m/"(\w+)":\s*([-0-9.e+]+|true|false)/gx;
        my $name  = "${fn}_si";
        my $got   = $cmf->can($name)->( map { $in{$_} } @{ $args->{$name} } );
        $got = { ( keys %want )[0] => $got } if !ref $got;
        push @pbad, grep {defined} map { field_diff( $fn, $_, $got->{$_}, $want{$_} ) } keys %want;
    }
    return ( \@pbad, scalar @lines );
}

my $args = header_args();
ok( scalar keys %{$args} >= 40, 'the header lists the functions' );
my %export = map { $_ => 1 } @Math::RiceMath::Psychro::Comfort::EXPORT_OK;
is( [ grep { !$export{$_} || !$cmf->can($_) } sort keys %{$args} ], [], 'every function is bound' );

my ( $bad, $count ) = check_comfort_rows();
is( $bad,                  [], 'comfort rows equal the reference' );
is( scalar keys %{$count}, 5,  'five comfort functions replayed' );
ok( ( !grep { $count->{$_} < 200 } keys %{$count} ), '200 rows each' );

my ( $pbad, $rows ) = check_process_rows($args);
is( $pbad, [], 'process rows equal the reference' );
ok( $rows >= 50, 'at least 50 process rows' );

# Invalid input throws the library error; the band function gives an integer.
ok( dies { Math::RiceMath::Psychro::Comfort::heat_index_f( 'nan', 0.5 ) }, 'NaN input dies' );
is( Math::RiceMath::Psychro::Comfort::humidex_band(33.0), 2, 'humidex band' );
ok( time - $start < 60, 'under one minute' );

done_testing;

1;
