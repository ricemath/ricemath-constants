# Each public function has a Perl function with POD, or a documented scalar alternative.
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

my $page = slurp("$root/docs/language-coverage.md");
my $readme = slurp('README.md');
my $batch_omitted = $page =~ /^\|\s*perl\s*\|\s*`\*_batch`\s*\|\s*\S[^|]*\|\s*$/m;

# A documented batch omission needs the scalar function and its POD, too.
sub batch_alternative {
    my ( $function, $policy, $page_text, $have_scalar, $scalar_pod ) = @_;
    return 0 unless $policy && $function =~ /\A(\w+)_batch\z/;
    my $scalar = $1;
    return 0 unless $have_scalar && $scalar_pod;
    return $page_text =~ /^- `\Q$function\E`: [^\n]*Perl loop[^\n]*`\Q$scalar\E`[^\n]*\S/m ? 1 : 0;
}

subtest 'batch omissions require a documented working scalar alternative' => sub {
    my $reason = '- `value_batch`: Use a Perl loop over `value` to fill the output array.';
    ok( batch_alternative( 'value_batch', 1, $reason, 1, 1 ), 'documented alternative accepted' );
    ok( !batch_alternative( 'value_batch', 0, $reason, 1, 1 ), 'policy required' );
    ok( !batch_alternative( 'value_batch', 1, '', 1, 1 ), 'reason required' );
    ok( !batch_alternative( 'value_batch', 1, $reason, 0, 1 ), 'scalar function required' );
    ok( !batch_alternative( 'value_batch', 1, $reason, 1, 0 ), 'scalar POD required' );
    ok( !batch_alternative( 'value', 1, $reason, 1, 1 ), 'scalar cannot be omitted' );
    ok( !batch_alternative( 'unknown_batch', 1, $reason, 1, 1 ), 'unknown batch cannot be omitted' );
    ok( !batch_alternative( 'uncertainty_batch', 1,
        '- `uncertainty_batch`: Use a Perl loop over `value` to fill the output array.', 1, 1 ),
        'different scalar cannot stand in for the matching function' );
};

my $pod = slurp('lib/Math/RiceMath/Constants.pm') . slurp('lib/Math/RiceMath/Constants/Named.pm');
for my $function ( sort keys %rust ) {
    ( my $scalar = $function ) =~ s/_batch\z//;
    if ( batch_alternative( $function, $batch_omitted, $readme,
        defined &{"Math::RiceMath::Constants::$scalar"}, $pod =~ /^=head2 \Q$scalar\E$/m ) ) {
        pass("$function has a documented scalar alternative with POD");
        next;
    }
    ok( defined &{"Math::RiceMath::Constants::$function"}, "$function is a Perl function" );
    like( $pod, qr/^=head2 \Q$function\E$/m, "$function has POD" );
}

my $header = slurp("$root/capi/include/ricemath_constants.h");
my $code   = slurp('lib/Math/RiceMath/Constants.pm') . slurp('lib/Math/RiceMath/Constants/Named.pm');
my %c      = map { $_ => 1 } $header =~ /\b(rm_constants_\w+)\(/g;
my $float_omitted = $page =~ /^\|\s*perl\s*\|\s*`\*_f32`\s*\|\s*\S[^|]*\|\s*$/m;
for my $c_name ( sort keys %c ) {
    ( my $plain = $c_name ) =~ s/_f32\z//;
    # Only a documented float form with an existing plain function is omitted.
    next if $float_omitted && $plain ne $c_name && $c{$plain};
    ( my $perl_name = $c_name ) =~ s/\Arm_constants_//;
    ( my $scalar = $perl_name ) =~ s/_batch\z//;
    if ( batch_alternative( $perl_name, $batch_omitted, $readme,
        defined &{"Math::RiceMath::Constants::$scalar"}, $pod =~ /^=head2 \Q$scalar\E$/m ) ) {
        pass("$c_name has a documented scalar alternative with POD");
        next;
    }
    ok( defined &{"Math::RiceMath::Constants::$perl_name"}, "$c_name has the Perl function $perl_name" );
}
done_testing;
