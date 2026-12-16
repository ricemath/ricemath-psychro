package main;

use strict;
use warnings;
use Carp       qw(croak);
use File::Find ();
use File::Spec;
use File::Temp qw(tempfile);
use FindBin    qw($Bin);
use Pod::Checker;
use Test2::V0;

my $root = File::Spec->catdir( $Bin,  File::Spec->updir );
my $lib  = File::Spec->catdir( $root, 'lib' );
my $main = File::Spec->catfile( $lib, qw(Math RiceMath Psychro.pm) );

sub slurp {
    my ($path) = @_;
    open my $fh, '<', $path or croak "cannot read $path: $!";
    local $/ = undef;
    my $content = <$fh>;
    close $fh or croak "close $path: $!";
    return $content;
}

# Every module has clean POD.
my @pms;
File::Find::find( sub { push @pms, $File::Find::name if /[.]pm\z/x }, $lib );
ok( scalar @pms, 'found modules under lib' );
for my $pm ( sort @pms ) {
    my $checker = Pod::Checker->new( -warnings => 2 );
    open my $null, '>', File::Spec->devnull or croak "devnull: $!";
    $checker->parse_from_file( $pm, $null );
    close $null or croak "close: $!";
    is( [ $checker->num_errors, $checker->num_warnings ], [ 0, 0 ], "podchecker clean: $pm" );
}

# Required sections.
my $text     = slurp($main);
my @sections = $text =~ /^=head1[ ](.+?)\s*$/gmx;
is( \@sections,
    [   'NAME',                      'VERSION',  'SYNOPSIS',  'DESCRIPTION',
        'INSTALLATION',              'EXPORTS',  'FUNCTIONS', 'ERRORS',
        'NUMBER TYPES AND ACCURACY', 'SEE ALSO', 'SUPPORT',   'AUTHOR',
        'COPYRIGHT AND LICENSE',
    ],
    'all 13 head1 sections, in order'
);
like( $text, qr{https://justanyone[.]com}x, 'author site is named' );

# POD coverage of every exported function.
use lib File::Spec->catdir( $Bin, File::Spec->updir, 'lib' );
my $loaded = eval { require Math::RiceMath::Psychro; 1 };
my %documented;
while ( $text =~ /^=head2[ ](\S+)[ \t]*\n(.*?)(?=^=head|\z)/gmsx ) {
    $documented{$1} = $2;
}
my @undocumented = grep { !defined $documented{$_} || $documented{$_} !~ /\S/x }
    @Math::RiceMath::Psychro::EXPORT_OK;
SKIP: {
    skip( 'module cannot load: no FFI::Platypus', 2 ) if !$loaded;
    ok( scalar @Math::RiceMath::Psychro::EXPORT_OK, 'EXPORT_OK is not empty' );
    is( \@undocumented, [], 'every exported function has non-empty head2 POD' );
}

# The SYNOPSIS runs.
my ($synopsis) = $text                =~ /^=head1[ ]SYNOPSIS\s*\n(.*?)^=head1[ ]/msx;
my ($code)     = ( $synopsis // q{} ) =~ /\A\s*((?:^[ \t]+\S.*?\n|^[ \t]*\n)+)/mx;
$code //= q{};
like( $code, qr/use[ ]Math::RiceMath::Psychro/x, 'SYNOPSIS has a code block' );
unlike( $code, qr/print\w*\s+\$(?:\w+::)*VERSION/x, 'SYNOPSIS does not only print VERSION' );
$code =~ s/^[ ][ ]//gmx;

my $have_lib = $loaded && eval { Math::RiceMath::Psychro::sat_vap_pres_ip(70); 1 };
SKIP: {
    skip( 'no native library present', 2 ) if !$have_lib;
    my ( $fh, $file ) = tempfile( 'synopsis-XXXXXX', SUFFIX => '.pl', TMPDIR => 1, UNLINK => 1 );
    print {$fh} $code or croak "write: $!";
    close $fh         or croak "close: $!";
    open my $run, q{-|}, $^X, "-I$lib", $file or croak "run SYNOPSIS: $!";
    my $out    = do { local $/ = undef; <$run> };
    my $closed = close $run;
    ok( $closed, 'SYNOPSIS exits 0' );
    like( $out, qr/\S/x, 'SYNOPSIS prints output' );
}

# Changes mentions the version.
my $changes = File::Spec->catfile( $root, 'Changes' );
ok( -e $changes, 'Changes exists' );
my ($v) = $text =~ /^our[ ]\$VERSION\s*=\s*'v?([^']+)'/mx;
$v //= q{};
ok( length $v, 'version is found in the module' );
like( slurp($changes), qr/\Q$v\E/x, 'Changes mentions the version' );

done_testing;

1;
