package main;

use strict;
use warnings;
use Carp qw(croak);
use Config;
use File::Temp qw(tempdir);
use Test2::V0;

my $root = -d 'perl' ? 'perl' : '.';
skip_all('repository checkout required') if !-e "$root/../.git";

# make is needed for the dist steps.
my $make = $Config{make} || 'make';
my $have = system("$make --version >/dev/null 2>&1") == 0;
skip_all("$make is not installed") if !$have;

# Work in a temporary copy outside the tree: the tree stays clean.
my $tmp  = tempdir( CLEANUP => 1 );
my $copy = "$tmp/perl";
system( "cp", "-R", $root, $copy ) == 0 or croak "copy failed";

sub run_in {
    my ( $dir, @cmd ) = @_;
    my $pid = fork;
    croak "fork: $!" if !defined $pid;
    if ( !$pid ) {
        chdir $dir or croak "chdir: $!";
        open STDOUT, '>',  "$tmp/out.log" or croak "log: $!";
        open STDERR, '>&', \*STDOUT       or croak "log: $!";
        exec @cmd or croak "exec: $!";
    }
    waitpid $pid, 0;
    return $? >> 8;
}

is( run_in( $copy, $^X,   'Makefile.PL' ), 0, 'perl Makefile.PL works' );
is( run_in( $copy, $make, 'distcheck' ),   0, 'make distcheck works' );
is( run_in( $copy, $make, 'dist' ),        0, 'make dist works' );
my @tar = glob "$copy/*.tar.gz";
is( [ map { ( split m{/}x )[-1] } @tar ],
    ['Math-RiceMath-Psychro-v0.1.2.tar.gz'],
    'make dist made the tarball'
);

done_testing;

1;
