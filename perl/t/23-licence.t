package main;

use strict;
use warnings;
use Test2::V0;

# The distribution's LICENSE must carry the full Apache-2.0 text, not a pointer to it.
my $root = -d 'perl' ? 'perl' : '.';
my $file = "$root/LICENSE";
ok( -f $file, 'LICENSE is in the distribution' ) or bail_out('no LICENSE');

open my $fh, '<', $file or bail_out("cannot read $file: $!");
my $text = do { local $/ = undef; <$fh> };
close $fh;

my $apache_heading = qr/^TERMS\s AND\s CONDITIONS\s FOR\s USE,\s REPRODUCTION,\s AND\s DISTRIBUTION$/xms;
my $mit_permission = qr/^Permission\s is\s hereby\s granted,\s free\s of\s charge,/xms;

like( $text, $apache_heading, 'LICENSE has the Apache-2.0 terms heading' );
like( $text, $mit_permission, 'LICENSE has the MIT permission text' );

done_testing;

1;
