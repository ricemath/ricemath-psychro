package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;

my $root  = -d 'perl'                ? 'perl'                : '.';
my $cargo = -f "$root/../Cargo.toml" ? "$root/../Cargo.toml" : 'Cargo.toml';

my %listed;
open my $mh, '<', "$root/MANIFEST" or croak "MANIFEST: $!";
while ( my $l = <$mh> ) {
    chomp $l;
    next if $l eq q{};
    $listed{$l} = 1;
    ok( -f "$root/$l", "MANIFEST line exists: $l" );
}
close $mh or croak "close: $!";

my @files;
find( { no_chdir => 1, wanted => sub { push @files, $File::Find::name if -f $_ } }, $root );
for my $f (@files) {
    ( my $rel = $f ) =~ s{^\Q$root\E/}{}x;
    ok( $listed{$rel}, "in MANIFEST: $rel" );
}

open my $ch, '<', $cargo or croak "Cargo.toml: $!";
my $version;
while ( my $l = <$ch> ) {
    if ( $l =~ /^version\s*=\s*"([^"]+)"/x ) { $version = $1; last }
}
close $ch or croak "close: $!";

use lib 'perl/lib', 'lib';
ok( lives { require Math::RiceMath::Psychro }, 'module loads' );
is( $Math::RiceMath::Psychro::VERSION, $version, 'VERSION equals Cargo.toml' );

done_testing;

1;
