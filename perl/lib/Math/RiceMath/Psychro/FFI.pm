package Math::RiceMath::Psychro::FFI;

use strict;
use warnings;
use Cwd            qw(abs_path);
use File::Basename qw(dirname);
use File::Spec;
use FFI::Platypus 2.00;
use Math::RiceMath::Psychro::Error;

our $VERSION = '0.1.1';

my $ffi;

# Path of the C library: RICEMATH_PSYCHRO_LIB, else target/release under the repository root.
sub library_path {
    my ($given_root) = @_;                           # optional repository root, for tests
    my $env = $ENV{RICEMATH_PSYCHRO_LIB};
    return $env if defined $env && -f $env;
    my $ext  = $^O eq 'darwin' ? 'dylib' : 'so';
    my $up   = File::Spec->catdir( ( File::Spec->updir ) x 5 );
    my $root = $given_root // abs_path( File::Spec->catdir( dirname( abs_path(__FILE__) ), $up ) );
    my $file = File::Spec->catfile( $root, 'target', 'release', "libricemath_psychro_capi.$ext" );
    return $file if -f $file;
    my $tried = defined $env ? "RICEMATH_PSYCHRO_LIB=$env" : 'RICEMATH_PSYCHRO_LIB (not set)';
    return Math::RiceMath::Psychro::Error::LibraryNotFound->throw(
        message => "C library not found: tried $tried and $file" );
}

sub ffi {
    return $ffi //= FFI::Platypus->new( api => 2, lib => library_path() );
}

sub kind_name {
    my ($status) = @_;
    my $f = ffi()->function( 'rm_psychro_error_kind_name' => ['sint32'] => 'string' );
    return $f->call($status);
}

# Attach one export: takes the inputs, gives ($status, @outputs).
sub attach {
    my ( $c_name, $n_in, $n_out, $type ) = @_;
    $type //= 'double';                              # 'float' for the _f32 exports
    my $f = ffi()->function( $c_name => [ ($type) x $n_in, ("$type*") x $n_out ] => 'sint32' );
    return sub {
        my @out    = (0) x $n_out;
        my $status = $f->call( @_[ 0 .. $n_in - 1 ], map { \$_ } @out );
        return ( $status, @out );
    };
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro::FFI - internal FFI::Platypus plumbing

=head1 DESCRIPTION

Internal: finds the C library and attaches its exports.

=cut
