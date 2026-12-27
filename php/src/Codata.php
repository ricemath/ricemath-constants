<?php

declare(strict_types=1);

namespace RiceMath\Constants;

/** The CODATA constants. All members are static. A constant is an int index. */
final class Codata
{
    private function __construct()
    {
    }

    /**
     * Call a C function with a detail struct as its last argument.
     *
     * @param list<mixed> $args
     * @return array{int, \FFI\CData}
     */
    private static function invoke(string $function, array $args): array
    {
        $ffi = Loader::ffi();
        $detail = $ffi->new('rm_constants_detail');
        $args[] = \FFI::addr($detail);
        $status = $ffi->$function(...$args);
        return [(int) $status, $detail];
    }

    private static function fail(int $status, \FFI\CData $detail): ConstantsException
    {
        $kind = $status === 0 ? ErrorKind::Internal : ErrorKind::fromStatus($status);
        return new ConstantsException(
            $kind,
            \FFI::string($detail->argument),
            \FFI::string($detail->reason),
        );
    }

    /** @param list<mixed> $args */
    private static function check(string $function, array $args): void
    {
        [$status, $detail] = self::invoke($function, $args);
        if ($status !== 0) {
            throw self::fail($status, $detail);
        }
    }

    private static function index(int $c): int
    {
        if ($c < 0 || $c > 4294967295) {
            throw new ConstantsException(ErrorKind::InvalidInput, 'c', 'a constant index is a whole number from 0 to 4294967295');
        }
        return $c;
    }

    private static function year(int $year, string $argument): int
    {
        if ($year < 0 || $year > 65535) {
            throw new ConstantsException(ErrorKind::InvalidInput, $argument, 'a year is a whole number from 0 to 65535');
        }
        return $year;
    }

    /** @param list<mixed> $args */
    private static function number(string $function, array $args = []): float
    {
        $out = Loader::ffi()->new('double');
        self::check($function, [...$args, \FFI::addr($out)]);
        return (float) $out->cdata;
    }

    /** @param list<mixed> $args */
    private static function pair(string $function, array $args = []): Measurement
    {
        $ffi = Loader::ffi();
        $value = $ffi->new('double');
        $std = $ffi->new('double');
        self::check($function, [...$args, \FFI::addr($value), \FFI::addr($std)]);
        return new Measurement((float) $value->cdata, (float) $std->cdata);
    }

    /** @param list<mixed> $args */
    private static function flag(string $function, array $args): bool
    {
        $out = Loader::ffi()->new('int32_t');
        self::check($function, [...$args, \FFI::addr($out)]);
        return $out->cdata !== 0;
    }

    private static function text(string $function, int $c): string
    {
        $ffi = Loader::ffi();
        $size = 256;
        for ($attempt = 0; $attempt < 2; ++$attempt) {
            $buffer = $ffi->new("char[$size]");
            $needed = $ffi->new('size_t');
            [$status, $detail] = self::invoke($function, [self::index($c), $buffer, $size, \FFI::addr($needed)]);
            if ($status === 0) {
                return \FFI::string($buffer, (int) $needed->cdata - 1);
            }
            if ($status !== 2 || $attempt === 1) {
                throw self::fail($status, $detail);
            }
            $size = (int) $needed->cdata;
        }
        throw new ConstantsException(ErrorKind::Internal, 'text', 'unreachable');
    }

    private static function findIndex(string $function, string $text): int
    {
        $out = Loader::ffi()->new('uint32_t');
        self::check($function, [$text, strlen($text), \FFI::addr($out)]);
        return (int) $out->cdata;
    }

    /** Give the count that a list function reports when it gets no buffer. */
    private static function count(string $function): int
    {
        $needed = Loader::ffi()->new('size_t');
        [$status, $detail] = self::invoke($function, [null, 0, \FFI::addr($needed)]);
        if ($status !== 0 && $status !== 2) {
            throw self::fail($status, $detail);
        }
        return (int) $needed->cdata;
    }

    /** Give the value of constant `$c`, in its unit (see `unit`). */
    public static function value(int $c): float
    {
        return self::number('rm_constants_value', [self::index($c)]);
    }

    /** Give the standard uncertainty of `$c`. It is 0.0 for an exact constant. */
    public static function uncertainty(int $c): float
    {
        return self::number('rm_constants_uncertainty', [self::index($c)]);
    }

    /** Give the relative standard uncertainty of `$c`. It has no unit. */
    public static function relativeUncertainty(int $c): float
    {
        return self::number('rm_constants_relative_uncertainty', [self::index($c)]);
    }

    /** Tell if `$c` is exact. */
    public static function isExact(int $c): bool
    {
        return self::flag('rm_constants_is_exact', [self::index($c)]);
    }

    /** Give the value and the standard uncertainty of `$c`. */
    public static function measured(int $c): Measurement
    {
        return self::pair('rm_constants_measured', [self::index($c)]);
    }

    /** Give the unit of `$c` as text. A number with no unit gives `1`. */
    public static function unit(int $c): string
    {
        return self::text('rm_constants_unit', $c);
    }

    /** Give the name of `$c` in plain words. */
    public static function name(int $c): string
    {
        return self::text('rm_constants_name', $c);
    }

    /** Give the key of `$c` in snake case. */
    public static function key(int $c): string
    {
        return self::text('rm_constants_key', $c);
    }

    /** Find a constant by key, symbol or name. */
    public static function find(string $text): int
    {
        return self::findIndex('rm_constants_find', $text);
    }

    /** Find a constant by its exact key (case-sensitive). */
    public static function fromKey(string $key): int
    {
        return self::findIndex('rm_constants_from_key', $key);
    }

    /**
     * Give the indexes of the constants that match the text. An empty text matches all.
     *
     * @return list<int>
     */
    public static function search(string $text): array
    {
        $total = count(self::list());
        $ffi = Loader::ffi();
        $out = $ffi->new('uint32_t[' . max(1, $total) . ']');
        $n = $ffi->new('size_t');
        self::check('rm_constants_search', [$text, strlen($text), $out, $total, \FFI::addr($n)]);
        $result = [];
        for ($i = 0; $i < (int) $n->cdata; ++$i) {
            $result[] = (int) $out[$i];
        }
        return $result;
    }

    /**
     * Give the indexes of all constants, in the order of the table.
     *
     * @return list<int>
     */
    public static function list(): array
    {
        $total = self::count('rm_constants_list');
        $ffi = Loader::ffi();
        $out = $ffi->new('uint32_t[' . max(1, $total) . ']');
        $n = $ffi->new('size_t');
        self::check('rm_constants_list', [$out, $total, \FFI::addr($n)]);
        $result = [];
        for ($i = 0; $i < (int) $n->cdata; ++$i) {
            $result[] = (int) $out[$i];
        }
        return $result;
    }

    /** Give the year of the CODATA adjustment of the main table. */
    public static function codataYear(): int
    {
        $out = Loader::ffi()->new('uint16_t');
        self::check('rm_constants_codata_year', [\FFI::addr($out)]);
        return (int) $out->cdata;
    }

    /**
     * Give the years of the adjustments that the library has, from the oldest.
     *
     * @return list<int>
     */
    public static function years(): array
    {
        $total = self::count('rm_constants_years');
        $ffi = Loader::ffi();
        $out = $ffi->new('uint16_t[' . max(1, $total) . ']');
        $n = $ffi->new('size_t');
        self::check('rm_constants_years', [$out, $total, \FFI::addr($n)]);
        $result = [];
        for ($i = 0; $i < (int) $n->cdata; ++$i) {
            $result[] = (int) $out[$i];
        }
        return $result;
    }

    /** Give the value of `$c` in the adjustment of `$year`. */
    public static function valueIn(int $c, int $year): float
    {
        return self::number('rm_constants_value_in', [self::index($c), self::year($year, 'year')]);
    }

    /** Give the value and the standard uncertainty of `$c` in the adjustment of `$year`. */
    public static function measuredIn(int $c, int $year): Measurement
    {
        return self::pair('rm_constants_measured_in', [self::index($c), self::year($year, 'year')]);
    }

    /** Tell if `$c` is exact in the adjustment of `$year`. */
    public static function isExactIn(int $c, int $year): bool
    {
        return self::flag('rm_constants_is_exact_in', [self::index($c), self::year($year, 'year')]);
    }

    /** Give the change of `$c` between two adjustments, in units of the earlier standard uncertainty. */
    public static function changeInSigma(int $c, int $fromYear, int $toYear): float
    {
        return self::number('rm_constants_change_in_sigma', [
            self::index($c),
            self::year($fromYear, 'from_year'),
            self::year($toYear, 'to_year'),
        ]);
    }

    /** Give the value of the constant `speed_of_light`. */
    public static function speedOfLight(): float
    {
        return self::number('rm_constants_speed_of_light');
    }

    /** Give the value and the standard uncertainty of the constant `speed_of_light`. */
    public static function speedOfLightU(): Measurement
    {
        return self::pair('rm_constants_speed_of_light_u');
    }

    /** Give the value of the constant `planck`. */
    public static function planck(): float
    {
        return self::number('rm_constants_planck');
    }

    /** Give the value and the standard uncertainty of the constant `planck`. */
    public static function planckU(): Measurement
    {
        return self::pair('rm_constants_planck_u');
    }

    /** Give the value of the constant `reduced_planck`. */
    public static function reducedPlanck(): float
    {
        return self::number('rm_constants_reduced_planck');
    }

    /** Give the value and the standard uncertainty of the constant `reduced_planck`. */
    public static function reducedPlanckU(): Measurement
    {
        return self::pair('rm_constants_reduced_planck_u');
    }

    /** Give the value of the constant `elementary_charge`. */
    public static function elementaryCharge(): float
    {
        return self::number('rm_constants_elementary_charge');
    }

    /** Give the value and the standard uncertainty of the constant `elementary_charge`. */
    public static function elementaryChargeU(): Measurement
    {
        return self::pair('rm_constants_elementary_charge_u');
    }

    /** Give the value of the constant `boltzmann`. */
    public static function boltzmann(): float
    {
        return self::number('rm_constants_boltzmann');
    }

    /** Give the value and the standard uncertainty of the constant `boltzmann`. */
    public static function boltzmannU(): Measurement
    {
        return self::pair('rm_constants_boltzmann_u');
    }

    /** Give the value of the constant `avogadro`. */
    public static function avogadro(): float
    {
        return self::number('rm_constants_avogadro');
    }

    /** Give the value and the standard uncertainty of the constant `avogadro`. */
    public static function avogadroU(): Measurement
    {
        return self::pair('rm_constants_avogadro_u');
    }

    /** Give the value of the constant `gas_constant`. */
    public static function gasConstant(): float
    {
        return self::number('rm_constants_gas_constant');
    }

    /** Give the value and the standard uncertainty of the constant `gas_constant`. */
    public static function gasConstantU(): Measurement
    {
        return self::pair('rm_constants_gas_constant_u');
    }

    /** Give the value of the constant `gravitation`. */
    public static function gravitation(): float
    {
        return self::number('rm_constants_gravitation');
    }

    /** Give the value and the standard uncertainty of the constant `gravitation`. */
    public static function gravitationU(): Measurement
    {
        return self::pair('rm_constants_gravitation_u');
    }

    /** Give the value of the constant `electron_mass`. */
    public static function electronMass(): float
    {
        return self::number('rm_constants_electron_mass');
    }

    /** Give the value and the standard uncertainty of the constant `electron_mass`. */
    public static function electronMassU(): Measurement
    {
        return self::pair('rm_constants_electron_mass_u');
    }

    /** Give the value of the constant `proton_mass`. */
    public static function protonMass(): float
    {
        return self::number('rm_constants_proton_mass');
    }

    /** Give the value and the standard uncertainty of the constant `proton_mass`. */
    public static function protonMassU(): Measurement
    {
        return self::pair('rm_constants_proton_mass_u');
    }

    /** Give the value of the constant `neutron_mass`. */
    public static function neutronMass(): float
    {
        return self::number('rm_constants_neutron_mass');
    }

    /** Give the value and the standard uncertainty of the constant `neutron_mass`. */
    public static function neutronMassU(): Measurement
    {
        return self::pair('rm_constants_neutron_mass_u');
    }

    /** Give the value of the constant `atomic_mass_constant`. */
    public static function atomicMassConstant(): float
    {
        return self::number('rm_constants_atomic_mass_constant');
    }

    /** Give the value and the standard uncertainty of the constant `atomic_mass_constant`. */
    public static function atomicMassConstantU(): Measurement
    {
        return self::pair('rm_constants_atomic_mass_constant_u');
    }

    /** Give the value of the constant `fine_structure`. */
    public static function fineStructure(): float
    {
        return self::number('rm_constants_fine_structure');
    }

    /** Give the value and the standard uncertainty of the constant `fine_structure`. */
    public static function fineStructureU(): Measurement
    {
        return self::pair('rm_constants_fine_structure_u');
    }

    /** Give the value of the constant `vacuum_permittivity`. */
    public static function vacuumPermittivity(): float
    {
        return self::number('rm_constants_vacuum_permittivity');
    }

    /** Give the value and the standard uncertainty of the constant `vacuum_permittivity`. */
    public static function vacuumPermittivityU(): Measurement
    {
        return self::pair('rm_constants_vacuum_permittivity_u');
    }

    /** Give the value of the constant `vacuum_permeability`. */
    public static function vacuumPermeability(): float
    {
        return self::number('rm_constants_vacuum_permeability');
    }

    /** Give the value and the standard uncertainty of the constant `vacuum_permeability`. */
    public static function vacuumPermeabilityU(): Measurement
    {
        return self::pair('rm_constants_vacuum_permeability_u');
    }

    /** Give the value of the constant `stefan_boltzmann`. */
    public static function stefanBoltzmann(): float
    {
        return self::number('rm_constants_stefan_boltzmann');
    }

    /** Give the value and the standard uncertainty of the constant `stefan_boltzmann`. */
    public static function stefanBoltzmannU(): Measurement
    {
        return self::pair('rm_constants_stefan_boltzmann_u');
    }

    /** Give the value of the constant `rydberg`. */
    public static function rydberg(): float
    {
        return self::number('rm_constants_rydberg');
    }

    /** Give the value and the standard uncertainty of the constant `rydberg`. */
    public static function rydbergU(): Measurement
    {
        return self::pair('rm_constants_rydberg_u');
    }

    /** Give the value of the constant `bohr_radius`. */
    public static function bohrRadius(): float
    {
        return self::number('rm_constants_bohr_radius');
    }

    /** Give the value and the standard uncertainty of the constant `bohr_radius`. */
    public static function bohrRadiusU(): Measurement
    {
        return self::pair('rm_constants_bohr_radius_u');
    }

    /** Give the value of the constant `bohr_magneton`. */
    public static function bohrMagneton(): float
    {
        return self::number('rm_constants_bohr_magneton');
    }

    /** Give the value and the standard uncertainty of the constant `bohr_magneton`. */
    public static function bohrMagnetonU(): Measurement
    {
        return self::pair('rm_constants_bohr_magneton_u');
    }

    /** Give the value of the constant `faraday`. */
    public static function faraday(): float
    {
        return self::number('rm_constants_faraday');
    }

    /** Give the value and the standard uncertainty of the constant `faraday`. */
    public static function faradayU(): Measurement
    {
        return self::pair('rm_constants_faraday_u');
    }
}
