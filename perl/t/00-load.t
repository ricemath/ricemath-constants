use strict;
use warnings;
use Test::More tests => 3;
use lib 'lib';

use_ok('Math::RiceMath::Constants');
use_ok('Math::RiceMath::Constants::Error');
is( Math::RiceMath::Constants::speed_of_light(), 299792458, 'the speed of light is exact' );
