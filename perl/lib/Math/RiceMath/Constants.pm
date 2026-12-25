package Math::RiceMath::Constants;
use strict;
use warnings;
use Carp ();
use Scalar::Util ();
use Exporter 'import';
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::Constants::Error;

our $VERSION = '0.1.0';

our @EXPORT_OK;
our %EXPORT_TAGS;

my @GENERAL = qw(
    value uncertainty relative_uncertainty unit is_exact measured name key find from_key
    search list codata_year years value_in measured_in is_exact_in change_in_sigma
);

my %KIND = ( 1 => 'invalid_input', 2 => 'length', 3 => 'overflow', 4 => 'null_pointer', 5 => 'internal' );
my ( $DETAIL_SIZE, $TEXT_START ) = ( 132, 36 );

# The C library is found by the variable RICEMATH_CONSTANTS_LIB, or by its name in the library path.
sub _library {
    return $ENV{RICEMATH_CONSTANTS_LIB} if $ENV{RICEMATH_CONSTANTS_LIB};
    require FFI::CheckLib;
    my $path = FFI::CheckLib::find_lib( lib => 'ricemath_constants_capi' );
    Carp::croak('Math::RiceMath::Constants: the C library ricemath_constants_capi is not found; set RICEMATH_CONSTANTS_LIB')
        unless $path;
    return $path;
}

my $ffi = FFI::Platypus->new( api => 2, lib => [ _library() ] );
my %function;

sub _function {
    my ( $c_name, @types ) = @_;
    return $function{$c_name} ||=
        $ffi->function( $c_name => [ @types, 'opaque' ] => 'sint32' ) || Carp::croak("$c_name is not in the C library");
}

sub _fail {
    my ( $kind, $name, $reason ) = @_;
    Math::RiceMath::Constants::Error->throw( kind => $kind, name => $name, reason => $reason );
}

# Calls a C function with the arguments and a detail buffer; dies with the error of the detail.
sub _call {
    my ( $c_name, $types, @values ) = @_;
    my $detail = "\0" x $DETAIL_SIZE;
    my ( $pointer ) = scalar_to_buffer($detail);
    my $status = _function( $c_name, @{$types} )->call( @values, $pointer );
    return if $status == 0;
    my ( $argument, $reason ) = unpack 'Z32 Z96', substr( $detail, 4 );
    _fail( $KIND{$status} // 'internal', $argument, $reason );
}

sub _integer {
    my ( $argument, $v, $high ) = @_;
    _fail( 'invalid_input', $argument, 'must be an integer' )
        unless defined $v && !ref $v && $v =~ /\A[0-9]+\z/;
    _fail( 'overflow', $argument, "must be in 0..$high" ) if length $v > 10 || $v > $high;
    return 0 + $v;
}

sub _text {
    my ( $argument, $s ) = @_;
    _fail( 'invalid_input', $argument, 'must be text' ) unless defined $s && !ref $s;
    utf8::encode( my $bytes = $s );
    return $bytes;
}

sub _index {
    my ($c) = @_;
    return find($c) if defined $c && !ref $c && !Scalar::Util::looks_like_number($c);
    return _integer( 'c', $c, 0xFFFFFFFF );
}

sub _double {
    my ( $c_name, $c ) = @_;
    my $out = 0.0;
    _call( $c_name, [ 'uint32', 'double*' ], _index($c), \$out );
    return $out;
}

sub _text_of {
    my ( $c_name, $c ) = @_;
    my $index = _index($c);
    my $size  = 256;
    while (1) {
        my $buffer = "\0" x $size;
        my ( $pointer ) = scalar_to_buffer($buffer);
        my $needed = 0;
        my $detail = "\0" x $DETAIL_SIZE;
        my ( $detail_pointer ) = scalar_to_buffer($detail);
        my $status = _function( $c_name, 'uint32', 'opaque', 'size_t', 'size_t*' )
            ->call( $index, $pointer, $size, \$needed, $detail_pointer );
        if ( $status == 2 && $needed + 1 > $size ) {
            $size = $needed + 1;
            next;
        }
        _call_status( $status, $detail );
        my ( $text ) = unpack 'Z*', $buffer;
        utf8::decode($text);
        return $text;
    }
}

sub _call_status {
    my ( $status, $detail ) = @_;
    return if $status == 0;
    my ( $argument, $reason ) = unpack 'Z32 Z96', substr( $detail, 4 );
    _fail( $KIND{$status} // 'internal', $argument, $reason );
}

sub _find {
    my ( $c_name, $text ) = @_;
    my $bytes = _text( 'text', $text );
    my $out   = 0;
    _call( $c_name, [ 'string', 'size_t', 'uint32*' ], $bytes, length $bytes, \$out );
    return $out;
}

# The list of numbers that a C function writes into a buffer: `$type` is the pack code of one number.
sub _numbers {
    my ( $c_name, $pack, $width ) = @_;
    my $size = 64;
    while (1) {
        my $buffer = "\0" x ( $size * $width );
        my ( $pointer ) = scalar_to_buffer($buffer);
        my $count  = 0;
        my $detail = "\0" x $DETAIL_SIZE;
        my ( $detail_pointer ) = scalar_to_buffer($detail);
        my $status = _function( $c_name, 'opaque', 'size_t', 'size_t*' )->call( $pointer, $size, \$count, $detail_pointer );
        if ( $status == 2 && $count > $size ) {
            $size = $count;
            next;
        }
        _call_status( $status, $detail );
        return [ unpack "$pack$count", $buffer ];
    }
}

sub value               { return _double( 'rm_constants_value',                $_[0] ) }
sub uncertainty         { return _double( 'rm_constants_uncertainty',          $_[0] ) }
sub relative_uncertainty { return _double( 'rm_constants_relative_uncertainty', $_[0] ) }
sub name                { return _text_of( 'rm_constants_name', $_[0] ) }
sub key                 { return _text_of( 'rm_constants_key',  $_[0] ) }
sub unit                { return _text_of( 'rm_constants_unit', $_[0] ) }

sub is_exact {
    my $out = 0;
    _call( 'rm_constants_is_exact', [ 'uint32', 'sint32*' ], _index( $_[0] ), \$out );
    return $out ? 1 : 0;
}

sub measured {
    my ( $value, $std_dev ) = ( 0.0, 0.0 );
    _call( 'rm_constants_measured', [ 'uint32', 'double*', 'double*' ], _index( $_[0] ), \$value, \$std_dev );
    return { value => $value, std_dev => $std_dev };
}

sub find     { return _find( 'rm_constants_find',     $_[0] ) }
sub from_key { return _find( 'rm_constants_from_key', $_[0] ) }

sub search {
    my ($text) = @_;
    my $bytes = _text( 'text', $text );
    my $total = scalar @{ list() };
    my $buffer = "\0" x ( 4 * ( $total || 1 ) );
    my ( $pointer ) = scalar_to_buffer($buffer);
    my $count = 0;
    _call( 'rm_constants_search', [ 'string', 'size_t', 'opaque', 'size_t', 'size_t*' ],
        $bytes, length $bytes, $pointer, $total, \$count );
    $count = $total if $count > $total;
    return [ unpack "L<$count", $buffer ];
}

sub list { return _numbers( 'rm_constants_list', 'L<', 4 ) }

sub codata_year {
    my $out = 0;
    _call( 'rm_constants_codata_year', ['uint16*'], \$out );
    return $out;
}

sub years { return _numbers( 'rm_constants_years', 'S<', 2 ) }

sub value_in {
    my ( $c, $year ) = @_;
    my $out = 0.0;
    _call( 'rm_constants_value_in', [ 'uint32', 'uint16', 'double*' ], _index($c), _integer( 'year', $year, 0xFFFF ), \$out );
    return $out;
}

sub measured_in {
    my ( $c, $year ) = @_;
    my ( $value, $std_dev ) = ( 0.0, 0.0 );
    _call( 'rm_constants_measured_in', [ 'uint32', 'uint16', 'double*', 'double*' ],
        _index($c), _integer( 'year', $year, 0xFFFF ), \$value, \$std_dev );
    return { value => $value, std_dev => $std_dev };
}

sub is_exact_in {
    my ( $c, $year ) = @_;
    my $out = 0;
    _call( 'rm_constants_is_exact_in', [ 'uint32', 'uint16', 'sint32*' ], _index($c), _integer( 'year', $year, 0xFFFF ), \$out );
    return $out ? 1 : 0;
}

sub change_in_sigma {
    my ( $c, $from_year, $to_year ) = @_;
    my $out = 0.0;
    _call( 'rm_constants_change_in_sigma', [ 'uint32', 'uint16', 'uint16', 'double*' ],
        _index($c), _integer( 'from_year', $from_year, 0xFFFF ), _integer( 'to_year', $to_year, 0xFFFF ), \$out );
    return $out;
}

# The named functions (speed_of_light, planck, ...) and their `_u` forms are written by tools/gen_perl.py.
sub _named {
    my ($function) = @_;
    my $c_name = "rm_constants_$function";
    my $plain = sub { my $out = 0.0; _call( $c_name, ['double*'], \$out ); return $out };
    my $pair  = sub {
        my ( $value, $std_dev ) = ( 0.0, 0.0 );
        _call( "${c_name}_u", [ 'double*', 'double*' ], \$value, \$std_dev );
        return { value => $value, std_dev => $std_dev };
    };
    no strict 'refs';    ## no critic (TestingAndDebugging::ProhibitNoStrict)
    *{$function}       = $plain;
    *{"${function}_u"} = $pair;
    return;
}

use Math::RiceMath::Constants::Named ();
_named($_) for @Math::RiceMath::Constants::Named::FUNCTIONS;

@EXPORT_OK = ( @GENERAL, map { ( $_, "${_}_u" ) } @Math::RiceMath::Constants::Named::FUNCTIONS );
%EXPORT_TAGS = ( all => [@EXPORT_OK] );

1;

__END__

=head1 NAME

Math::RiceMath::Constants - the CODATA physical constants with their standard uncertainty

=head1 SYNOPSIS

    use Math::RiceMath::Constants qw(speed_of_light measured unit);

    print speed_of_light(), "\n";                      # 299792458
    my $m = measured('electron_mass');
    print "$m->{value} +- $m->{std_dev} ", unit('electron_mass'), "\n";

=head1 DESCRIPTION

The library gives the recommended values of the fundamental physical constants (CODATA).
Each constant has a value, a standard uncertainty, a unit and a flag that says if it is exact.
The functions call the ricemath-constants C library through L<FFI::Platypus>.

A constant C<$c> is an index (a whole number) or a text: a key such as C<planck>, a symbol or a name.
A function that returns a value with its uncertainty returns a hash reference with the keys
C<value> and C<std_dev>, both in the unit of the constant.

The C library is found by the environment variable C<RICEMATH_CONSTANTS_LIB> (the path of the file),
or else by its name C<ricemath_constants_capi> in the library path.

=head1 ERRORS

A function dies with a L<Math::RiceMath::Constants::Error> when it rejects an input.
The object has the methods C<kind>, C<name> (the argument) and C<reason>.

=head1 FUNCTIONS

=head2 value

    my $v = value($c);

The value of C<$c>, in its unit (see C<unit>).

=head2 uncertainty

    my $u = uncertainty($c);

The standard uncertainty of C<$c>, in its unit. It is 0 for an exact constant.

=head2 relative_uncertainty

    my $r = relative_uncertainty($c);

The relative standard uncertainty of C<$c>. It has no unit.

=head2 unit

    my $text = unit($c);

The unit of C<$c> as text, for example C<m s-1>. A number with no unit gives C<1>.

=head2 is_exact

    my $yes = is_exact($c);

1 when C<$c> is exact, else 0.

=head2 measured

    my $m = measured($c);

The value and the standard uncertainty of C<$c>, as C<{ value =E<gt> ..., std_dev =E<gt> ... }>, in its unit.

=head2 name

    my $text = name($c);

The name of C<$c> in plain words.

=head2 key

    my $text = key($c);

The key of C<$c> in snake case.

=head2 find

    my $index = find($text);

The index of the constant that matches C<$text> (key, symbol or name).
It dies with the argument C<text> when no constant matches.

=head2 from_key

    my $index = from_key($text);

The index of the constant with this exact key (case-sensitive).

=head2 search

    my $indexes = search($text);

An array reference with the indexes of the constants that match C<$text>. An empty text matches all.

=head2 list

    my $indexes = list();

An array reference with the indexes of all constants, in the order of the table.

=head2 codata_year

    my $year = codata_year();

The year of the CODATA adjustment of the main table.

=head2 years

    my $years = years();

An array reference with the years of the adjustments that the library has, from the oldest.

=head2 value_in

    my $v = value_in( $c, $year );

The value of C<$c> in the adjustment of C<$year>, in its unit.

=head2 measured_in

    my $m = measured_in( $c, $year );

The value and the standard uncertainty of C<$c> in the adjustment of C<$year>.

=head2 is_exact_in

    my $yes = is_exact_in( $c, $year );

1 when C<$c> is exact in the adjustment of C<$year>, else 0.

=head2 change_in_sigma

    my $sigma = change_in_sigma( $c, $from_year, $to_year );

The change of C<$c> between two adjustments, in units of the earlier standard uncertainty.

=head1 NAMED FUNCTIONS

See L<Math::RiceMath::Constants::Named>.

=head1 LICENCE

MIT OR Apache-2.0. Copyright (c) 2026 Kevin J. Rice.

=cut
