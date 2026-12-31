# Each public function of the Rust crate has a Perl function with POD; each C function is bound.
use strict;
use warnings;
use Test::More;
use File::Spec;
use lib 'lib';
use Math::RiceMath::Constants ();

my $root = File::Spec->catdir( 't', File::Spec->updir );
$root = '..';
plan skip_all => 'repository sources are not included in the CPAN archive'
    unless -d "$root/src";

sub slurp {
    my ($path) = @_;
    open my $handle, '<', $path or die "$path: $!";
    local $/;
    return scalar <$handle>;
}

my %skip = map { $_ => 1 } qw(uncertain.rs error.rs table_2022.rs);
my %rust;
for my $path ( glob "$root/src/*.rs" ) {
    my ($file) = $path =~ m{([^/]+)\z};
    next if $skip{$file};
    my $text = slurp($path);
    $rust{$1} = 1 while $text =~ /^pub (?:const )?fn (\w+)/mg;
}
cmp_ok( scalar keys %rust, '>=', 50, 'the crate has at least 50 public functions' );

my $pod = slurp('lib/Math/RiceMath/Constants.pm') . slurp('lib/Math/RiceMath/Constants/Named.pm');
for my $function ( sort keys %rust ) {
    ok( defined &{"Math::RiceMath::Constants::$function"}, "$function is a Perl function" );
    like( $pod, qr/^=head2 \Q$function\E$/m, "$function has POD" );
}

my $header = slurp("$root/capi/include/ricemath_constants.h");
my $code   = slurp('lib/Math/RiceMath/Constants.pm') . slurp('lib/Math/RiceMath/Constants/Named.pm');
my %c      = map { $_ => 1 } $header =~ /\b(rm_constants_\w+)\(/g;
my $page   = slurp("$root/docs/language-coverage.md");
my $float_omitted = $page =~ /^\|\s*perl\s*\|\s*`\*_f32`\s*\|\s*\S[^|]*\|\s*$/m;
for my $c_name ( sort keys %c ) {
    ( my $plain = $c_name ) =~ s/_f32\z//;
    # Only a documented float form with an existing plain function is omitted.
    next if $float_omitted && $plain ne $c_name && $c{$plain};
    ( my $perl_name = $c_name ) =~ s/\Arm_constants_//;
    ok( defined &{"Math::RiceMath::Constants::$perl_name"}, "$c_name has the Perl function $perl_name" );
}
done_testing;
