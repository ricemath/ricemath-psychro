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
use Math::RiceMath::Psychro::FFI;
my $found = eval { Math::RiceMath::Psychro::FFI::library_path() };
skip_all('no native library is installed') if !$found;
use Math::RiceMath::Psychro::Uncertain ();

my $root = -d 'perl' ? q{.} : q{..};
my $unc  = 'Math::RiceMath::Psychro::Uncertain';

# Read one file whole as a list of lines.
sub read_lines {
    my ($path) = @_;
    open my $fh, '<', $path or croak "$path: $!";
    my @lines = <$fh>;
    close $fh or croak "close: $!";
    return @lines;
}

# Names (with the variant and the f32 suffix) of every propagate export of the C header.
sub header_names {
    my $text = join q{}, read_lines("$root/capi/generated/ricemath_psychro_uncertain.h");
    return [ $text =~ m/int32_t\s+rm_psychro_(\w+)_propagate\(/gx ];
}

# Names of the header that the package $have does not offer as NAME_u.
sub missing_names {
    my ( $names, $have ) = @_;
    return [ grep { !$have->can("${_}_u") } @{$names} ];
}

subtest 'every function of the C header has a form with an uncertainty' => sub {
    my $names = header_names();
    ok( @{$names} >= 60, 'the header lists at least 60 functions' );
    is( missing_names( $names, $unc ),             [],                 'none is missing' );
    is( [ sort map { $_->[0] } @{ $unc->table } ], [ sort @{$names} ], 'the table is the header' );
};

subtest 'a copy without one function fails and names it' => sub {
    my $names = header_names();
    my $gone  = 'sat_vap_pres_si';
    my @kept  = grep { $_ ne $gone } @{$names};
    {

        package Math::RiceMath::Psychro::Test::Copy;    ## no critic (Modules::ProhibitMultiplePackages) -- test double
        for my $n (@kept) {
            no strict 'refs';                           ## no critic (TestingAndDebugging::ProhibitNoStrict) -- test double
            *{"${n}_u"} = sub {return};
        }
    }
    is( missing_names( $names, 'Math::RiceMath::Psychro::Test::Copy' ),
        [$gone], 'names the function' );
};

# Reference gradients: rows of tests/data/uncertain_reference.tsv (made by tools/oracle).
subtest 'reference gradients at 1e-9 relative' => sub {
    my ( $rows, @bad ) = ( 0, () );
    my %seen;
    for my $line ( read_lines("$root/tests/data/uncertain_reference.tsv") ) {
        chomp $line;
        next if $line =~ m/^\#/x;
        my ( $unit, $name, $out, $raw, $grad ) = split /\t/x, $line;
        my @in   = split /,/x, $raw;
        my @want = split /,/x, $grad;
        my $r    = $unc->can("${name}_${unit}_u")->( map { [ $_, 1e-6 ] } @in )->{$out};
        my $sd   = 0;
        $sd += $_**2 for @want;
        $sd = sqrt($sd) * 1e-6;
        my $tol = 1e-9 * ( abs($sd) > 1e-300 ? abs($sd) : 1 );
        push @bad, "$name $unit $out sd" if abs( $r->{std_dev} - $sd ) > $tol + 1e-300;

        for my $i ( 0 .. $#want ) {
            my $scale = abs( $want[$i] ) > 1e-12 ? abs( $want[$i] ) : 1e-12;
            push @bad, "$name $unit $out g$i"
                if abs( $r->{gradient}[$i] - $want[$i] ) > 1e-9 * $scale + 1e-12;
        }
        $rows++;
        $seen{"${name}_$unit"}++;
    }
    is( \@bad, [], 'no row differs' );
    ok( $rows > 300,      "rows read: $rows" );
    ok( keys %seen >= 30, 'at least 30 functions have rows' );
};

subtest 'the value is the plain value' => sub {
    require Math::RiceMath::Psychro;
    my $r = Math::RiceMath::Psychro::sat_vap_pres_si(25);
    my $u = $unc->can('sat_vap_pres_si_u')->(25);
    is( $u->{sat_vap_pres}{value},   $r, 'same bits' );
    is( $u->{sat_vap_pres}{std_dev}, 0,  'an exact input has no deviation' );
    my $m = $unc->can('sat_vap_pres_si_u')->( [ 25, 0.1 ] );
    ok( $m->{sat_vap_pres}{std_dev} > 0, 'a measured input has a deviation' );
    my $c = $unc->can('t_celsius_from_t_kelvin_si_u')->( [ 300, 0.5 ] );
    is( $c->{t_celsius}{std_dev}, 0.5, 'a shift keeps the deviation' );
};

subtest 'a bad input throws the error of the folder' => sub {
    my $f = $unc->can('sat_vap_pres_si_u');
    my $e = dies { $f->(500) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::OutOfRange' );
    is( $e->field, 't_dry_bulb', 'names the input' );
    my $b = dies { $f->( [ 25, -1 ] ) };
    isa_ok( $b, 'Math::RiceMath::Psychro::Error' );
    like( $b->kind_name,        qr/std_dev/x,             'bad standard deviation' );
    like( dies { $f->() },      qr/needs\s1\sinputs/x,    'a missing input' );
    like( dies { $f->( [1] ) }, qr/must\sbe\sa\snumber/x, 'a bad pair' );
};

subtest 'near a limit the note is set' => sub {
    my $r = $unc->can('sat_vap_pres_si_u')->( [ 199.9, 0.1 ] );
    is( $r->{sat_vap_pres}{near_limit}, 1,            'near_limit' );
    is( $r->{sat_vap_pres}{source},     't_dry_bulb', 'source' );
};

ok( time - $^T < 60, 'the test runs in under a minute' );
done_testing;

1;
