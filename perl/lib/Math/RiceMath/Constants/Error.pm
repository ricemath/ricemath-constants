package Math::RiceMath::Constants::Error;
use strict;
use warnings;
use overload '""' => \&message, 'bool' => sub { 1 }, fallback => 1;

our $VERSION = '0.1.0';

sub new {
    my ( $class, %arg ) = @_;
    return bless { kind => $arg{kind}, name => $arg{name}, reason => $arg{reason} }, $class;
}

sub throw {
    my ( $class, %arg ) = @_;
    die $class->new(%arg);
}

sub kind   { return $_[0]{kind} }
sub name   { return $_[0]{name} }
sub reason { return $_[0]{reason} }

sub message {
    my ($self) = @_;
    return "$self->{name}: $self->{reason} ($self->{kind})\n";
}

1;

__END__

=head1 NAME

Math::RiceMath::Constants::Error - the exception of Math::RiceMath::Constants

=head1 SYNOPSIS

    use Math::RiceMath::Constants qw(value_in);
    eval { value_in( 'planck', 2018 ) };
    if ( ref $@ && $@->isa('Math::RiceMath::Constants::Error') ) {
        print $@->kind, ' ', $@->name, ' ', $@->reason, "\n";
    }

=head1 DESCRIPTION

A function of the library dies with an object of this class when it rejects an input.
The object gives its text when you print it.

=head1 METHODS

=head2 new

Makes an error from the named arguments C<kind>, C<name> and C<reason>.

=head2 throw

Dies with a new error. It takes the same arguments as C<new>.

=head2 kind

The kind of the error: C<invalid_input>, C<length>, C<overflow>, C<null_pointer> or C<internal>.

=head2 name

The name of the argument that the library rejects, for example C<year>.

=head2 reason

The rule that failed, in plain words.

=head2 message

The text C<name: reason (kind)> with a new line at the end.

=cut
