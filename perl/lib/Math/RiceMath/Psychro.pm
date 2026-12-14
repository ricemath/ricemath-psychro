package Math::RiceMath::Psychro;

use strict;
use warnings;

our $VERSION   = '0.1.1';
our @EXPORT_OK = ();

1;

__END__

=head1 NAME

Math::RiceMath::Psychro - psychrometric functions over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::Psychro ();
    print $Math::RiceMath::Psychro::VERSION, "\n";

=head1 DESCRIPTION

This module binds the C library of ricemath-psychro with FFI::Platypus.
Later versions add the functions.

=head1 LICENSE

MIT OR Apache-2.0

=cut
