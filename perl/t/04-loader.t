use strict;
use warnings;
use Test::More;
use File::Temp qw(tempfile);
use Math::RiceMath::Constants::Library ();

# Stubs isolate discovery from the libraries installed on the test machine.
my @alien_libs;
local *Alien::RiceMath::dynamic_libs = sub { return @alien_libs };
local $INC{'Alien/RiceMath.pm'} = __FILE__;
my ( $handle, $file ) = tempfile( UNLINK => 1 );
close $handle;
my @calls;
{
    no warnings 'redefine';
    local *FFI::CheckLib::find_lib = sub { push @calls, 'system'; return 'system-library' };
    local *Math::RiceMath::Constants::Library::_repository_library = sub { push @calls, 'repository'; return 'repository-library' };
    local $ENV{RICEMATH_CONSTANTS_LIB} = $file;
    @alien_libs = ($file);
    is( Math::RiceMath::Constants::Library::find(), $file, 'explicit path has priority' );
    is_deeply( \@calls, [], 'explicit path avoids later searches' );
    delete $ENV{RICEMATH_CONSTANTS_LIB};
    is( Math::RiceMath::Constants::Library::find(), $file, 'optional Alien library found' );
    is_deeply( \@calls, [], 'Alien precedes system search' );
    @alien_libs = ("$file.absent");
    is( Math::RiceMath::Constants::Library::find(), 'system-library', 'system precedes repository' );
    is_deeply( \@calls, ['system'], 'repository not searched after system success' );
    local *FFI::CheckLib::find_lib = sub { return };
    is( Math::RiceMath::Constants::Library::find(), 'repository-library', 'repository fallback' );
    local *Math::RiceMath::Constants::Library::_repository_library = sub { return };
    local $ENV{RICEMATH_CONSTANTS_LIB} = "$file.absent";
    local *Alien::RiceMath::dynamic_libs = sub { die "optional Alien unavailable\n" };
    my $ok = eval { require Math::RiceMath::Constants; 1 };
    ok( !$ok, 'loading the module without a library fails' );
    like( $@, qr/install the ricemath-constants C library or Alien::RiceMath; set RICEMATH_CONSTANTS_LIB/, 'one actionable error names packages and variable' );
}
SKIP: {
    skip 'repository target folder is absent from the CPAN archive', 1 unless -d '../target';
    ok( -f Math::RiceMath::Constants::Library::_repository_library(), 'repository target library is found without the variable' );
}
done_testing;
