package Math::RiceMath::Psychro::Error;

use strict;
use warnings;

our $VERSION = '0.1.1';

use overload
    q{""}    => sub { my ($self) = @_; return $self->message },
    fallback => 1;

# Kind number of the C status code (kind + 256 * (input index + 1)) to class.
my %CLASS = (
    1 => 'OutOfRange',
    2 => 'InconsistentInputs',
    3 => 'NoConvergence',
    4 => 'NonFinite',
    5 => 'NullPointer',
);

sub new {
    my ( $class, %arg ) = @_;
    return bless {%arg}, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);
}

# Build the error of a non-zero status. $kind_name comes from the C library;
# $names are the input names of the function, in order.
sub from_status {
    my ( $class, $status, $kind_name, $names ) = @_;
    my $kind  = $status % 256;
    my $input = int( $status / 256 );
    my $pos   = $input > 0 ? $input - 1 : undef;
    my $field = defined $pos ? $names->[$pos] : undef;
    my $sub   = $CLASS{$kind};
    my $cls   = defined $sub ? "${class}::$sub" : $class;
    return $cls->throw(
        status    => $status,
        kind      => $kind,
        kind_name => $kind_name,
        field     => $field,
        position  => $pos,
    );
}

sub status {
    my ($self) = @_;
    return $self->{status};
}
sub kind {
    my ($self) = @_;
    return $self->{kind};
}
sub kind_name {
    my ($self) = @_;
    return $self->{kind_name};
}
sub field {
    my ($self) = @_;
    return $self->{field};
}
sub position {
    my ($self) = @_;
    return $self->{position};
}

sub message {
    my ($self) = @_;
    return $self->{message} if defined $self->{message};
    my $text = 'psychro error ' . ( $self->{kind_name} // 'unknown' ) . " (status $self->{status})";
    $text .= " at input $self->{field}" if defined $self->{field};
    return $text;
}

package Math::RiceMath::Psychro::Error::OutOfRange {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

package Math::RiceMath::Psychro::Error::InconsistentInputs {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

package Math::RiceMath::Psychro::Error::NoConvergence {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

package Math::RiceMath::Psychro::Error::NonFinite {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

package Math::RiceMath::Psychro::Error::NullPointer {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

package Math::RiceMath::Psychro::Error::LibraryNotFound {
    use parent -norequire, 'Math::RiceMath::Psychro::Error';
}

1;

__END__

=head1 NAME

Math::RiceMath::Psychro::Error - errors of Math::RiceMath::Psychro

=head1 DESCRIPTION

The base class holds the error information that the C status gives: C<status>,
C<kind>, C<kind_name>, C<field> and C<position>. The object stringifies to the
message. One subclass exists for each C kind (OutOfRange, InconsistentInputs,
NoConvergence, NonFinite, NullPointer) and one for LibraryNotFound.

=cut
