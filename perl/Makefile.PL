use 5.020;
use strict;
use warnings;
use ExtUtils::MakeMaker;

WriteMakefile(
    NAME         => 'Math::RiceMath::Constants',
    VERSION_FROM => 'lib/Math/RiceMath/Constants.pm',
    ABSTRACT     => 'CODATA physical constants with their standard uncertainty',
    AUTHOR       => 'Kevin J. Rice <info@ricemath.com>',
    LICENSE      => 'mit',
    META_MERGE   => {
        'meta-spec' => { version => 2 },
        # MakeMaker keeps LICENSE and appends this alternative.
        license => ['apache_2_0'],
        resources => {
            homepage => 'https://ricemath.com',
            repository => {
                type => 'git',
                url => 'https://github.com/ricemath/ricemath-constants.git',
                web => 'https://github.com/ricemath/ricemath-constants',
            },
            bugtracker => { web => 'https://github.com/ricemath/ricemath-constants/issues' },
        },
    },
    MIN_PERL_VERSION => '5.020',
    PREREQ_PM    => { 'FFI::Platypus' => '2.00', 'FFI::CheckLib' => '0.28' },
    TEST_REQUIRES => { 'Test::More' => '0.98' },
    test         => { TESTS => 't/*.t' },
);
