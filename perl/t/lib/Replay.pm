package Replay;

use strict;
use warnings;
no warnings 'portable';    ## no critic (TestingAndDebugging::ProhibitNoWarnings) -- hex of 64-bit values
use Carp qw(croak);
use Exporter 'import';
use Math::RiceMath::Psychro ();

our $VERSION   = 'v0.1.1';
our @EXPORT_OK = qw(read_results bits_of value_of replay_line function_name);

# The fields of the Rust state of calc_from_*, in the order of the results file.
my @STATE = qw(hum_ratio t_wet_bulb t_dew_point rel_hum vap_pres
    moist_air_enthalpy moist_air_volume degree_of_saturation);

# Bit helpers: the hex text is the big-endian bits; $width is 16 (f64) or 8 (f32).
sub value_of {
    my ( $hex, $width ) = @_;
    return $width == 16
        ? unpack( 'd<', pack 'Q<', hex $hex )
        : unpack( 'f<', pack 'L<', hex $hex );
}

sub bits_of {
    my ( $value, $width ) = @_;
    my $hex;
    if ( $width == 16 ) {
        $hex = sprintf '%016x', unpack 'Q<', pack 'd<', $value;
    }
    else {
        $hex = sprintf '%08x', unpack 'L<', pack 'f<', $value;
    }
    return $hex;
}

# Parse the results file: returns ( \@lines, $end_count ).
sub read_results {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot open $path: $!";
    my @text = <$fh>;
    close $fh or croak "cannot close $path: $!";
    my ( @lines, $end );
    my $num = 0;
    for my $text (@text) {
        $num++;
        chomp $text;
        my @f = split ' ', $text;
        next if !@f;
        if ( $f[0] eq 'END' ) { $end = $f[1]; next }
        croak "bad line $num: $text" if @f != 8 || $f[0] !~ m/\A F(?:64|32) \z/x;
        my ( $prec, $name, $variant, $in, $code, $out, $kind, $detail ) = @f;
        push @lines,
            {
            no      => $num,
            prec    => $prec,
            width   => $prec eq 'F64' ? 16 : 8,
            name    => $name,
            variant => $variant,
            in      => [ split /,/x, $in ],
            code    => $code,
            out     => $out eq q{-} ? [] : [ split /,/x, $out ],
            kind    => $kind,
            detail  => $detail,
            };
    }
    return ( \@lines, $end );
}

# Name of the public sub for a line.
sub function_name {
    my ($line) = @_;
    return "$line->{name}_$line->{variant}" . ( $line->{prec} eq 'F32' ? '32' : q{} );
}

# Call the public sub; returns ( $code, \@out_bits, $detail, $kind_name ).
sub replay_line {
    my ($line) = @_;
    my $sub = Math::RiceMath::Psychro->can( function_name($line) )
        or croak 'no public sub ' . function_name($line);
    my @args = map { value_of( $_, $line->{width} ) } @{ $line->{in} };
    my $res  = eval { $sub->(@args) };
    if ( my $err = $@ ) {
        croak "$err" if !ref $err || !$err->can('status');
        return ( $err->kind, [], $err->field // q{-}, $err->kind_name );
    }
    my @vals = ref $res ? _ordered( $line, $res, \@args ) : ($res);
    return ( 0, [ map { bits_of( $_, $line->{width} ) } @vals ], q{-}, q{-} );
}

# The outputs of a hash result in the order of the results file. The C export of
# calc_from_<given> does not repeat the given value, so it is the second argument.
sub _ordered {
    my ( $line, $res, $args ) = @_;
    if ( $line->{name} =~ m/\A calc_from_ (\w+) \z/x ) {
        my $given = $1;
        return map { $_ eq $given ? $args->[1] : $res->{$_} } @STATE;
    }
    my ($row) = grep { $_->[0] eq $line->{name} } @Math::RiceMath::Psychro::TABLE_SI,
        @Math::RiceMath::Psychro::TABLE;
    return map { $res->{$_} } @{ $row->[2] };
}

1;

__END__

=head1 NAME

Replay - helpers of the fixture replay test of Math::RiceMath::Psychro

=head1 DESCRIPTION

Reads the results file of the Rust core and calls the public subs with the same bits.

=cut
