package main;

use strict;
use warnings;
use Test2::V0;

# The distribution's LICENSE must carry the full Apache-2.0 text, not a pointer to it.
my $root = -d 'perl' ? 'perl' : '.';
my $file = "$root/LICENSE";
ok( -f $file, 'LICENSE is in the distribution' ) or bail_out('no LICENSE');

open my $fh, '<', $file or bail_out("cannot read $file: $!");
my $text = do { local $/; <$fh> };
close $fh;

like( $text, qr/^TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION$/m,
    'LICENSE has the Apache-2.0 terms heading' );
like( $text, qr/^Permission is hereby granted, free of charge,/m,
    'LICENSE has the MIT permission text' );

done_testing;

1;
