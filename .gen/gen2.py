import json

d = json.load(open('.gen/fns.json'))
fns, V = d['fns'], d['V']
bits = {}
for line in open('.gen/out.txt'):
    p = line.split()
    bits.setdefault(p[0], {})[int(p[1])] = p[2:]

rows = []
for n, ins, outs in fns:
    rows.append("    [ '%s', [qw(%s)], [qw(%s)] ]," % (n, ' '.join(ins), ' '.join(outs)))
items = []
for n, ins, outs in fns:
    items.append('=item B<%s_ip>(%s)\n' % (n, ', '.join(ins)))

pm = '''package Math::RiceMath::Psychro;

use strict;
use warnings;
use Exporter 'import';
use Math::RiceMath::Psychro::Error;
use Math::RiceMath::Psychro::FFI;

our $VERSION = '0.1.1';

# One line per function: name, input names, output names of the C export rm_psychro_<name>_ip.
our @TABLE = (
%s
);

our @EXPORT_OK = map { "$_->[0]_ip" } @TABLE;

sub _make {
    my ( $name, $in, $out ) = @_;
    my $call = Math::RiceMath::Psychro::FFI::attach( "rm_psychro_${name}_ip", scalar @{$in}, scalar @{$out} );
    return sub {
        my ( $status, @val ) = $call->(@_);
        if ($status) {
            my $kn = Math::RiceMath::Psychro::FFI::kind_name($status);
            Math::RiceMath::Psychro::Error->from_status( $status, $kn, $in );
        }
        return $val[0] if @{$out} == 1;
        my %%res;
        @res{ @{$out} } = @val;
        return \\%%res;
    };
}

my $stash = \\%%Math::RiceMath::Psychro::;
for my $row (@TABLE) {
    $stash->{"$row->[0]_ip"} = _make( @{$row} );
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro - psychrometric functions over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Psychro qw(sat_vap_pres_ip);
    my $pressure = sat_vap_pres_ip(70.0);

=head1 DESCRIPTION

This module binds the C library of ricemath-psychro with FFI::Platypus.
Each function takes numbers in IP units and returns a number, or a hash
reference when the C function has more than one output.

=head1 FUNCTIONS

=over 4

%s
=back

=head1 ERRORS

A non-zero C status throws an object of Math::RiceMath::Psychro::Error or of
one subclass (OutOfRange, InconsistentInputs, NoConvergence, NonFinite,
NullPointer). It has C<status>, C<kind>, C<kind_name>, C<field> and C<position>.
A missing C library throws Math::RiceMath::Psychro::Error::LibraryNotFound.

=head1 LICENSE

MIT OR Apache-2.0

=cut
''' % ('\n'.join(rows), '\n'.join(items))
pm = pm.replace('%%', '%')
open('perl/lib/Math/RiceMath/Psychro.pm', 'w').write(pm)

b = []
for n, ins, outs in fns:
    sets = ', '.join('[qw(%s)]' % ' '.join(bits[n][s]) for s in (0, 1))
    b.append("    %s => [%s]," % (n, sets))
vl = ', '.join("%s => [%s, %s]" % (k, v[0], v[1]) for k, v in V.items())
t = '''package main;

use strict;
use warnings;
use Test2::V0;
use lib 'perl/lib', 'lib';
use Math::RiceMath::Psychro qw();

my %%IN = (%s);

# Expected bits: one run of the Rust function ricemath_psychro::ip::<name> on the same inputs
# (the bits of each f64, big-endian hex, in the order of the C outputs).
my %%BITS = (
%s
);

sub bits { return unpack 'H16', pack 'd>', $_[0] }

for my $row (@Math::RiceMath::Psychro::TABLE) {
    my ( $name, $in, $out ) = @{$row};
    subtest "$name" => sub {
        my $f = Math::RiceMath::Psychro->can("${name}_ip");
        for my $s ( 0, 1 ) {
            my $got = $f->( map { $IN{$_}[$s] } @{$in} );
            my @got = @{$out} == 1 ? ($got) : @{$got}{ @{$out} };
            is( [ map { bits($_) } @got ], $BITS{$name}[$s], "inputs $s" );
        }
    };
}

subtest 'error out_of_range' => sub {
    my $e = dies { Math::RiceMath::Psychro::sat_vap_pres_ip(500.0) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::OutOfRange' );
    is(
        { map { $_ => $e->$_ } qw(status kind kind_name field position) },
        { status => 257, kind => 1, kind_name => 'out_of_range', field => 't_dry_bulb', position => 0 },
        'fields',
    );
    like( "$e", qr/out_of_range/, 'stringifies to the message' );
};

subtest 'error non_finite' => sub {
    my $e = dies { Math::RiceMath::Psychro::dry_air_volume_ip( 70.0, 9**9**9 / 9**9**9 ) };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::NonFinite' );
    is( [ $e->kind, $e->kind_name, $e->field, $e->position ], [ 4, 'non_finite', 'pressure', 1 ], 'fields' );
};

subtest 'library not found' => sub {
    local $ENV{RICEMATH_PSYCHRO_LIB} = '/nonexistent/lib.so';
    my $e = dies { Math::RiceMath::Psychro::FFI::library_path() };
    isa_ok( $e, 'Math::RiceMath::Psychro::Error::LibraryNotFound' );
    like( "$e", qr{RICEMATH_PSYCHRO_LIB=/nonexistent/lib.so.*target/release}, 'names both places' );
};

subtest 'POD of every export' => sub {
    open my $fh, '<', 'perl/lib/Math/RiceMath/Psychro.pm' or open $fh, '<', 'lib/Math/RiceMath/Psychro.pm' or die "pm: $!";
    my $text = do { local $/ = undef; <$fh> };
    close $fh or die "close: $!";
    for my $n (@Math::RiceMath::Psychro::EXPORT_OK) {
        like( $text, qr/^=item B<\\Q$n\\E>/m, "POD for $n" );
    }
    is( scalar @Math::RiceMath::Psychro::EXPORT_OK, 43, '43 exports' );
};

done_testing;

1;
''' % (vl, '\n'.join(b))
t = t.replace('%%', '%')
open('perl/t/02-part2.t', 'w').write(t)
