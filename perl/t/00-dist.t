package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;

my $root  = -d 'perl'                ? 'perl'                : '.';
my $cargo = "$root/../Cargo.toml";

my %listed;
open my $mh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
while ( my $l = <$mh> ) {
    chomp $l;
    ($l) = split ' ', $l;    # make dist adds a comment after some names
    next if !defined $l;
    $listed{$l} = 1;
    ok( -f "$root/$l", "MANIFEST line exists: $l" );
}
close $mh or croak "close: $!";

my @files;
find( { no_chdir => 1, wanted => sub { push @files, $File::Find::name if -f $_ } }, $root );
for my $f (@files) {
    ( my $rel = $f ) =~ s{^\Q$root\E/}{}x;
    $rel =~ s{^[.]/}{}x;
    next if $rel =~ m{^(?:blib/|pm_to_blib$|Makefile(?:[.]old)?$|MYMETA[.]|META[.](?:yml|json)$)}x;
    ok( $listed{$rel}, "in MANIFEST: $rel" );
}

use lib 'perl/lib', 'lib';
use Math::RiceMath::Psychro::FFI;

# The module attaches the C library when it loads.
if ( $ENV{RICEMATH_PSYCHRO_LIB} || eval { Math::RiceMath::Psychro::FFI::library_path(); 1 } ) {
    ok( lives { require Math::RiceMath::Psychro }, 'module loads' );
}
else {
    note 'no native library is installed: the module is not loaded';
}

if ( -f $cargo ) {
    open my $ch, '<', $cargo or croak "Cargo.toml: $!";
    my $version;
    while ( my $l = <$ch> ) {
        if ( $l =~ /^version\s*=\s*"([^"]+)"/x ) { $version = $1; last }
    }
    close $ch or croak "close: $!";
    ( my $perl_version = $Math::RiceMath::Psychro::FFI::VERSION ) =~ s/^v//x;
    is( $perl_version, $version, 'VERSION equals Cargo.toml' );
}

done_testing;

1;
