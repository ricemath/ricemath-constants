<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\Constants\Codata;
use RiceMath\Constants\ConstantsException;
use RiceMath\Constants\ErrorKind;

function rejected(callable $f, string $argument, string $what): ?ConstantsException
{
    try {
        $f();
    } catch (ConstantsException $e) {
        T::check($e->argument === $argument, "$what: argument '{$e->argument}' != '$argument'");
        T::check($e->reason !== '', "$what: reason");
        T::check(str_contains($e->getMessage(), $argument), "$what: message");
        return $e;
    }
    T::check(false, "$what throws");
    return null;
}

$e = rejected(static fn () => Codata::value(100000), 'c', 'value(100000)');
T::check($e?->kind === ErrorKind::InvalidInput, 'kind InvalidInput');
rejected(static fn () => Codata::value(-1), 'c', 'value(-1)');
$e = rejected(static fn () => Codata::valueIn(0, 2018), 'year', 'value_in 2018');
T::check($e?->reason === 'the library has no adjustment of this year, see `years()`', 'reason text of the page');
rejected(static fn () => Codata::valueIn(0, 65536), 'year', 'value_in 65536');
rejected(static fn () => Codata::valueIn(0, -1), 'year', 'value_in -1');
rejected(static fn () => Codata::changeInSigma(0, 2022, 2014), 'from_year', 'sigma from');
rejected(static fn () => Codata::changeInSigma(0, 2014, 2018), 'to_year', 'sigma to');
rejected(static fn () => Codata::find('no such constant'), 'text', 'find');
rejected(static fn () => Codata::fromKey('Planck'), 'text', 'from_key case');
rejected(static fn () => Codata::find(str_repeat('x', 300)), 'text', 'find long');
for ($n = 0; $n < 2000; ++$n) {
    try {
        Codata::find('nope');
        T::check(false, 'find nope');
    } catch (ConstantsException) {
        T::check(true, 'find nope');
    }
}
T::check(Codata::value(Codata::fromKey('speed_of_light')) === 299792458.0, 'works after errors');
T::check(count(Codata::search('')) === count(Codata::list()), 'search empty matches all');
T::check(in_array(Codata::fromKey('planck'), Codata::search('planck'), true), 'search planck');
T::check(Codata::speedOfLightU() == new RiceMath\Constants\Measurement(299792458.0, 0.0), 'equality');
T::check(sprintf('%.10E', Codata::measured(Codata::fromKey('electron_mass'))->value) === '9.1093837139E-31', 'page example');
$longest = '';
foreach (Codata::list() as $i) {
    $name = Codata::name($i);
    $longest = strlen($name) > strlen($longest) ? $name : $longest;
}
T::check($longest !== '', 'names');
T::finish('errors');
