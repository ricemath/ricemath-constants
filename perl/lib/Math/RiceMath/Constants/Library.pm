package Math::RiceMath::Constants::Library;
use strict;
use warnings;
use Carp ();
use File::Basename qw(dirname);
use File::Spec ();
use FFI::CheckLib ();

our $VERSION = '0.1.0';

sub _repository_library {
    my $root = File::Spec->catdir( dirname(__FILE__), ( File::Spec->updir ) x 5 );
    my @names = qw(libricemath_constants_capi.so libricemath_constants_capi.dylib ricemath_constants_capi.dll);
    for my $profile (qw(release debug)) {
        for my $name (@names) {
            my $path = File::Spec->catfile( $root, 'target', $profile, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub find {
    my $path = $ENV{RICEMATH_CONSTANTS_LIB};
    return $path if defined $path && length $path && -f $path;
    if ( eval { require Alien::RiceMath; 1 } ) {
        my @libs = eval { Alien::RiceMath->dynamic_libs() };
        for my $lib (@libs) {
            return $lib if defined $lib && -f $lib;
        }
    }
    $path = FFI::CheckLib::find_lib( lib => 'ricemath_constants_capi' );
    return $path if $path;
    $path = _repository_library();
    return $path if $path;
    Carp::croak('Math::RiceMath::Constants: install the ricemath-constants C library or Alien::RiceMath; set RICEMATH_CONSTANTS_LIB to the full library path (.so, .dylib or .dll)');
}

1;

__END__

=head1 NAME

Math::RiceMath::Constants::Library - C library discovery

=head1 DESCRIPTION

Used by Math::RiceMath::Constants to find its C library. See that module for installation.

=cut
