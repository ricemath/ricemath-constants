# Written by tools/gen_perl.py from spec/constants.tsv. Do not edit by hand.
package Math::RiceMath::Constants::Named;
use strict;
use warnings;

our $VERSION = '0.1.0';

our @FUNCTIONS = qw(
    speed_of_light
    planck
    reduced_planck
    elementary_charge
    boltzmann
    avogadro
    gas_constant
    gravitation
    electron_mass
    proton_mass
    neutron_mass
    atomic_mass_constant
    fine_structure
    vacuum_permittivity
    vacuum_permeability
    stefan_boltzmann
    rydberg
    bohr_radius
    bohr_magneton
    faraday
);

1;

__END__

=head1 NAME

Math::RiceMath::Constants::Named - the named functions of Math::RiceMath::Constants

=head1 DESCRIPTION

Each function below is in L<Math::RiceMath::Constants>. It takes no argument.
The plain form gives the value. The form with C<_u> gives a hash reference with the keys
C<value> and C<std_dev>. A constant with no unit has the unit C<1>.

=head1 FUNCTIONS

=head2 speed_of_light

    my $v = speed_of_light();

The value of the speed of light in vacuum, in m s-1.

=head2 speed_of_light_u

    my $m = speed_of_light_u();

The value and standard uncertainty of the speed of light in vacuum, both in m s-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 planck

    my $v = planck();

The value of the Planck constant, in J Hz-1.

=head2 planck_u

    my $m = planck_u();

The value and standard uncertainty of the Planck constant, both in J Hz-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 reduced_planck

    my $v = reduced_planck();

The value of the reduced Planck constant, in Js.

=head2 reduced_planck_u

    my $m = reduced_planck_u();

The value and standard uncertainty of the reduced Planck constant, both in Js. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 elementary_charge

    my $v = elementary_charge();

The value of the elementary charge, in C.

=head2 elementary_charge_u

    my $m = elementary_charge_u();

The value and standard uncertainty of the elementary charge, both in C. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 boltzmann

    my $v = boltzmann();

The value of the Boltzmann constant, in J K-1.

=head2 boltzmann_u

    my $m = boltzmann_u();

The value and standard uncertainty of the Boltzmann constant, both in J K-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 avogadro

    my $v = avogadro();

The value of the Avogadro constant, in mol-1.

=head2 avogadro_u

    my $m = avogadro_u();

The value and standard uncertainty of the Avogadro constant, both in mol-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 gas_constant

    my $v = gas_constant();

The value of the molar gas constant, in J mol-1 K-1.

=head2 gas_constant_u

    my $m = gas_constant_u();

The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 gravitation

    my $v = gravitation();

The value of the Newtonian constant of gravitation, in m3 kg-1 s-2.

=head2 gravitation_u

    my $m = gravitation_u();

The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 electron_mass

    my $v = electron_mass();

The value of the electron mass, in kg.

=head2 electron_mass_u

    my $m = electron_mass_u();

The value and standard uncertainty of the electron mass, both in kg. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 proton_mass

    my $v = proton_mass();

The value of the proton mass, in kg.

=head2 proton_mass_u

    my $m = proton_mass_u();

The value and standard uncertainty of the proton mass, both in kg. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 neutron_mass

    my $v = neutron_mass();

The value of the neutron mass, in kg.

=head2 neutron_mass_u

    my $m = neutron_mass_u();

The value and standard uncertainty of the neutron mass, both in kg. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 atomic_mass_constant

    my $v = atomic_mass_constant();

The value of the atomic mass constant, in kg.

=head2 atomic_mass_constant_u

    my $m = atomic_mass_constant_u();

The value and standard uncertainty of the atomic mass constant, both in kg. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 fine_structure

    my $v = fine_structure();

The value of the fine-structure constant, in 1.

=head2 fine_structure_u

    my $m = fine_structure_u();

The value and standard uncertainty of the fine-structure constant, both in 1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 vacuum_permittivity

    my $v = vacuum_permittivity();

The value of the vacuum electric permittivity, in F m-1.

=head2 vacuum_permittivity_u

    my $m = vacuum_permittivity_u();

The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 vacuum_permeability

    my $v = vacuum_permeability();

The value of the vacuum magnetic permeability, in N A-2.

=head2 vacuum_permeability_u

    my $m = vacuum_permeability_u();

The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 stefan_boltzmann

    my $v = stefan_boltzmann();

The value of the Stefan-Boltzmann constant, in W m-2 K-4.

=head2 stefan_boltzmann_u

    my $m = stefan_boltzmann_u();

The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 rydberg

    my $v = rydberg();

The value of the Rydberg constant, in m-1.

=head2 rydberg_u

    my $m = rydberg_u();

The value and standard uncertainty of the Rydberg constant, both in m-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 bohr_radius

    my $v = bohr_radius();

The value of the Bohr radius, in m.

=head2 bohr_radius_u

    my $m = bohr_radius_u();

The value and standard uncertainty of the Bohr radius, both in m. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 bohr_magneton

    my $v = bohr_magneton();

The value of the Bohr magneton, in J T-1.

=head2 bohr_magneton_u

    my $m = bohr_magneton_u();

The value and standard uncertainty of the Bohr magneton, both in J T-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=head2 faraday

    my $v = faraday();

The value of the Faraday constant, in C mol-1.

=head2 faraday_u

    my $m = faraday_u();

The value and standard uncertainty of the Faraday constant, both in C mol-1. The result is C<{ value =E<gt> ..., std_dev =E<gt> ... }>.

=cut
