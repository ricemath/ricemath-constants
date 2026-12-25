# An input that the library rejects dies with an error object with kind, name and reason.
use strict;
use warnings;
use Test::More;
use lib 'lib';
use Math::RiceMath::Constants qw(:all);

sub error_of {
    my ($code) = @_;
    my $ok = eval { $code->(); 1 };
    ok( !$ok, 'the call dies' );
    isa_ok( $@, 'Math::RiceMath::Constants::Error' );
    return $@;
}

my @cases = (
    [ 'index outside the table',  sub { value(100000) },                     'c',         'invalid_input' ],
    [ 'index too large',          sub { value( 2**40 ) },                    'c',         'overflow' ],
    [ 'negative index',           sub { value(-1) },                         'c',         'invalid_input' ],
    [ 'fraction as index',        sub { value(1.5) },                        'c',         'invalid_input' ],
    [ 'undef as constant',        sub { value(undef) },                      'c',         'invalid_input' ],
    [ 'year not in the library',  sub { value_in( 0, 2018 ) },               'year',      'invalid_input' ],
    [ 'year too large',           sub { value_in( 0, 70000 ) },              'year',      'overflow' ],
    [ 'text as year',             sub { value_in( 0, 'abc' ) },              'year',      'invalid_input' ],
    [ 'from_year not in library', sub { change_in_sigma( 'planck', 2022, 2014 ) }, 'from_year', 'invalid_input' ],
    [ 'to_year not in library',   sub { change_in_sigma( 'planck', 2014, 2018 ) },  'to_year',   'invalid_input' ],
    [ 'unknown text',             sub { find('no such constant') },          'text',      'invalid_input' ],
    [ 'key with wrong case',      sub { from_key('Planck') },                'text',      'invalid_input' ],
    [ 'text too long',            sub { find( 'x' x 300 ) },                 'text',      'invalid_input' ],
);
for my $case (@cases) {
    my ( $label, $code, $argument, $kind ) = @{$case};
    subtest $label => sub {
        my $e = error_of($code);
        is( $e->name, $argument, 'the argument name' );
        ok( length $e->reason, 'the reason' );
        is( $e->kind, $kind, 'the kind' );
        like( "$e", qr/\Q$argument\E/, 'the text names the argument' );
    };
}

for my $n ( 0 .. 999 ) {
    eval { find('nope') };
    name( $n % 200 );
}
is( value('speed_of_light'), 299792458, 'the library works after errors' );
done_testing;
