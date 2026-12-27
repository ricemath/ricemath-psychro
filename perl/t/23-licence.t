package main;

use strict;
use warnings;
use Test2::V0;

# The distribution's LICENSE must carry the full Apache-2.0 text, not a pointer to it.
my $root = -d 'perl' ? 'perl' : '.';
my $file = "$root/LICENSE";
ok( -f $file, 'LICENSE is in the distribution' ) or bail_out('no LICENSE');

open my $fh, '<', $file or bail_out("cannot read $file: $!");
my @lines = <$fh>;
close $fh;
chomp @lines;

my $apache_heading = 'TERMS AND CONDITIONS FOR USE, REPRODUCTION, AND DISTRIBUTION';
my $mit_permission = qr/\A Permission \s is \s hereby \s granted, \s free \s of \s charge,/x;

ok( ( grep { $_ eq $apache_heading } @lines ) ? 1 : 0, 'LICENSE has the Apache-2.0 terms heading' );
ok( ( grep { $_ =~ $mit_permission } @lines ) ? 1 : 0, 'LICENSE has the MIT permission text' );

done_testing;

1;
