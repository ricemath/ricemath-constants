# The results of the Rust crate (RUST_RESULTS) and the oracle fixtures are replayed with equal bits.
use strict;
use warnings;
use Test::More;
use lib 'lib';
use Math::RiceMath::Constants qw(:all);

sub bits { return unpack 'H*', pack 'd>', $_[0] }

sub is_bits {
    my ( $got, $want, $label ) = @_;
    return is( bits($got), $want, $label );
}

plan skip_all => 'repository oracle fixtures are not included in the CPAN archive'
    unless -d '../tests/data';
my $path = $ENV{RUST_RESULTS};
plan skip_all => 'RUST_RESULTS is not set (tools/gate.sh sets it)' unless $path;
open my $handle, '<', $path or die "$path: $!";
my $checks = 0;
while ( my $line = <$handle> ) {
    chomp $line;
    next unless length $line;
    my @r = split /\t/, $line, -1;
    my $kind = $r[0];
    if ( $kind eq 'constant' ) {
        my $i = $r[1];
        my $m = measured($i);
        is_bits( $m->{value},   $r[3], "$r[2] value" );
        is_bits( $m->{std_dev}, $r[4], "$r[2] std_dev" );
        is_bits( value($i),                $r[3], "$r[2] value()" );
        is_bits( uncertainty($i),          $r[4], "$r[2] uncertainty()" );
        is_bits( relative_uncertainty($i), $r[5], "$r[2] relative_uncertainty()" );
        is( is_exact($i), $r[6] + 0, "$r[2] is_exact" );
        is( unit($i),     $r[7],     "$r[2] unit" );
        is( name($i),     $r[8],     "$r[2] name" );
        is( key($i),      $r[2],     "$r[2] key" );
        is( from_key( $r[2] ), $i, "$r[2] from_key" );
        is( find( $r[2] ),     $i, "$r[2] find" );
    }
    elsif ( $kind eq 'year' ) {
        my ( $i, $y ) = @r[ 1, 2 ];
        if ( $r[3] eq 'err' ) {
            ok( !eval { value_in( $i, $y ); 1 }, "year $y of $i is an error" );
            isa_ok( $@, 'Math::RiceMath::Constants::Error' );
        }
        else {
            my $m = measured_in( $i, $y );
            is_bits( $m->{value},      $r[3], "year $y $i value" );
            is_bits( $m->{std_dev},    $r[4], "year $y $i std_dev" );
            is_bits( value_in( $i, $y ), $r[3], "year $y $i value_in" );
            is( is_exact_in( $i, $y ), $r[5] + 0, "year $y $i is_exact_in" );
        }
    }
    elsif ( $kind eq 'sigma' ) {
        my ( $i, $a, $b ) = @r[ 1, 2, 3 ];
        if ( $r[4] eq 'err' ) {
            ok( !eval { change_in_sigma( $i, $a, $b ); 1 }, "sigma $i $a $b is an error" );
        }
        else {
            is_bits( change_in_sigma( $i, $a, $b ), $r[4], "sigma $i $a $b" );
        }
    }
    elsif ( $kind eq 'named' ) {
        my $f = Math::RiceMath::Constants->can( $r[1] );
        my $u = Math::RiceMath::Constants->can("$r[1]_u");
        is_bits( $f->(), $r[2], "$r[1]" );
        my $m = $u->();
        is_bits( $m->{value},   $r[2], "$r[1]_u value" );
        is_bits( $m->{std_dev}, $r[3], "$r[1]_u std_dev" );
    }
    elsif ( $kind eq 'year_main' ) {
        is( codata_year(), $r[1] + 0, 'codata_year' );
    }
    elsif ( $kind eq 'years' ) {
        my @years = split /,/, $r[1] =~ s/[\[\]\s]//gr;
        is_deeply( years(), \@years, 'years' );
    }
    else { next }
    $checks++;
}
close $handle;
cmp_ok( $checks, '>', 1000, 'more than 1000 rows replayed' );

# The oracle fixtures: the tolerance of the other bindings.
sub table {
    my ($name) = @_;
    open my $in, '<', "../tests/data/$name" or die "$name: $!";
    chomp( my $head = <$in> );
    my @names = split /\t/, $head;
    my @rows;
    while ( my $row = <$in> ) {
        chomp $row;
        my %h;
        @h{@names} = split /\t/, $row, -1;
        push @rows, \%h;
    }
    return @rows;
}

for my $row ( table('named_constants.tsv') ) {
    my $got  = Math::RiceMath::Constants->can( $row->{function} )->();
    my $want = $row->{expected} + 0;
    cmp_ok( abs( $got - $want ), '<=', 1e-15 * abs $want, "fixture $row->{function}" );
    is( measured( $row->{key} )->{std_dev}, $row->{uncertainty} + 0, "fixture uncertainty $row->{key}" );
}
for my $row ( table('earlier_years.tsv') ) {
    my $want = $row->{expected} + 0;
    my ( $got, $tolerance );
    if ( $row->{kind} eq 'value' ) {
        $got       = value_in( $row->{key}, $row->{year} );
        $tolerance = 1e-15 * abs $want;
    }
    else {
        $got = change_in_sigma( $row->{key}, $row->{from_year}, $row->{year} );
        my $m = measured_in( $row->{key}, $row->{from_year} );
        $tolerance = 3e-16 * abs( $m->{value} ) / $m->{std_dev} + 1e-12 * abs $want;
    }
    cmp_ok( abs( $got - $want ), '<=', $tolerance, "fixture $row->{key} $row->{year}" );
}
done_testing;
