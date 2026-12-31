use strict;
use warnings;
use Test::More;
use JSON::PP qw(decode_json);
use ExtUtils::Manifest qw(maniread);

sub metadata {
    my ($path) = @_;
    open my $handle, '<', $path or die "$path: $!";
    local $/;
    return decode_json(<$handle>);
}

my $meta = metadata('META.json');
is( $meta->{name}, 'Math-RiceMath-Constants', 'distribution name' );
is_deeply( $meta->{license}, [qw(mit apache_2_0)], 'both licenses' );
is_deeply( $meta->{author}, ['Kevin J. Rice <info@ricemath.com>'], 'author contact' );
is( $meta->{'meta-spec'}->{version}, 2, 'metadata specification version' );
ok( !exists $meta->{prereqs}->{runtime}->{requires}->{'Alien::RiceMath'}, 'Alien is optional' );
my $manifest = maniread();
for my $path ( sort keys %{$manifest} ) {
    ok( -f $path, "archive contains $path" );
}
if ( -f 'MYMETA.json' ) {
    my $configured = metadata('MYMETA.json');
    for my $field (qw(name version author license resources prereqs)) {
        is_deeply( $configured->{$field}, $meta->{$field}, "$field agrees with Makefile.PL" );
    }
}
else {
    note('MYMETA comparison runs after perl Makefile.PL in the archive gate');
}
done_testing;
