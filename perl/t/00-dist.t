package main;

use strict;
use warnings;
use Carp qw(croak);
use Test2::V0;
use File::Find;

my $root  = -d 'perl' ? 'perl' : '.';
my $cargo = "$root/../Cargo.toml";

check_manifest($root);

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

check_cpan_workflow("$root/../.github/workflows/cpan.yml") if -e "$root/../.git";

done_testing;

# Every line of MANIFEST names a file, and every file of the dist is listed.
sub check_manifest {
    my ($dir) = @_;
    my %listed;

    # Files that the build of an unpacked tarball makes.
    my %generated = map { $_ => 1 }
        qw(pm_to_blib Makefile Makefile.old MYMETA.yml MYMETA.json META.yml META.json);
    open my $mh, '<', "$dir/MANIFEST" or croak "MANIFEST: $!";
    while ( my $l = <$mh> ) {
        chomp $l;
        ($l) = split ' ', $l;    # make dist adds a comment after some names
        next if !defined $l;
        $listed{$l} = 1;
        ok( -f "$dir/$l", "MANIFEST line exists: $l" );
    }
    close $mh or croak "close: $!";

    my @files;
    find( { no_chdir => 1, wanted => sub { push @files, $File::Find::name if -f $_ } }, $dir );
    for my $f (@files) {
        ( my $rel = $f ) =~ s{^\Q$dir\E/}{}x;
        $rel             =~ s{^[.]/}{}x;
        next if $rel     =~ m{^blib/}x || $generated{$rel};
        ok( $listed{$rel}, "in MANIFEST: $rel" );
    }
    return;
}

# Checks of the CPAN publish workflow. This check runs in the repository only.
sub check_cpan_workflow {
    my ($wf_file) = @_;
    open my $wh, '<', $wf_file or croak "$wf_file: $!";
    local $/ = undef;
    my $wf = <$wh>;
    close $wh or croak "close: $!";
    ok( -f $wf_file, 'cpan.yml exists' );
    like( $wf, qr/^\s*-\s*'v\*'$/mx,         'cpan.yml triggers on v* tags' );
    like( $wf, qr/^\s*-\s*'perl-v\*'$/mx,    'cpan.yml triggers on perl-v* tags' );
    like( $wf, qr/^\s*workflow_dispatch:/mx, 'cpan.yml has workflow_dispatch' );
    like( $wf, qr/ricemath-psychro-capi/x,   'cpan.yml builds ricemath-psychro-capi' );
    like( $wf, qr/RICEMATH_PSYCHRO_LIB/x,  'cpan.yml tests the tarball against the built library' );
    like( $wf, qr/environment:\s*cpan\b/x, 'cpan.yml uses environment cpan' );
    like(
        $wf,
        qr{fastapi[.]metacpan[.]org/v1/release/}x,
        'cpan.yml checks MetaCPAN for duplicates'
    );
    like(
        $wf,
        qr/startsWith\(github[.]ref,\s*'refs\/tags\/v'\)/x,
        'cpan.yml gates the upload on v tags'
    );
    like( $wf, qr/github[.]event_name\s*==\s*'push'/x, 'cpan.yml gates the upload on push events' );
    like( $wf, qr/cpan-upload\s+-u\s+"\$PAUSE_USER"/x, 'cpan.yml uploads with cpan-upload' );
    my @secrets = $wf =~ /secrets[.]([A-Za-z_]+)/gx;
    is( [ sort @secrets ],
        [ 'PAUSE_PASSWORD', 'PAUSE_USER' ],
        'cpan.yml uses only the two PAUSE secrets'
    );
    return;
}

1;
