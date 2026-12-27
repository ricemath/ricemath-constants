<?php

declare(strict_types=1);

// Replay of the data that the Java tests replay: the output of the Rust example rust_results
// (argument 1, compared bit for bit) and the fixtures of tests/data (same tolerances as Java).
// The library has no float functions, so there is no float replay.
require __DIR__ . '/bootstrap.php';

use RiceMath\Constants\Codata;
use RiceMath\Constants\ConstantsException;

function throws(callable $f): bool
{
    try {
        $f();
    } catch (ConstantsException) {
        return true;
    }
    return false;
}

function table(string $name): array
{
    $lines = file(T::root() . '/tests/data/' . $name, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);
    $head = explode("\t", (string) array_shift($lines));
    return array_map(static fn (string $l): array => array_combine($head, explode("\t", $l)), $lines);
}

$path = $argv[1] ?? '';
T::check(is_file($path), 'argument 1 is the file of rust_results');
$rows = [];
foreach (file($path, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $rows[] = explode("\t", $line);
}
foreach ($rows as $r) {
    switch ($r[0]) {
        case 'constant':
            $i = (int) $r[1];
            $m = Codata::measured($i);
            T::check(T::bits($m->value) === $r[3] && T::bits($m->stdDev) === $r[4], "measured $r[2]");
            T::check(T::bits(Codata::value($i)) === $r[3], "value $r[2]");
            T::check(T::bits(Codata::uncertainty($i)) === $r[4], "uncertainty $r[2]");
            T::check(T::bits(Codata::relativeUncertainty($i)) === $r[5], "relative $r[2]");
            T::check(Codata::isExact($i) === ($r[6] === '1'), "exact $r[2]");
            T::check(Codata::unit($i) === $r[7], "unit $r[2]");
            T::check(Codata::name($i) === $r[8], "name $r[2]");
            T::check(Codata::key($i) === $r[2], "key $r[2]");
            T::check(Codata::fromKey($r[2]) === $i, "from_key $r[2]");
            T::check(Codata::find($r[2]) === $i, "find $r[2]");
            break;
        case 'year':
            $i = (int) $r[1];
            $y = (int) $r[2];
            if ($r[3] === 'err') {
                T::check(throws(static fn () => Codata::valueIn($i, $y)), "year err $r[1]");
                T::check(throws(static fn () => Codata::measuredIn($i, $y)), "year err $r[1]");
                T::check(throws(static fn () => Codata::isExactIn($i, $y)), "year err $r[1]");
            } else {
                $m = Codata::measuredIn($i, $y);
                T::check(T::bits($m->value) === $r[3] && T::bits($m->stdDev) === $r[4], "measured_in $r[1] $r[2]");
                T::check(T::bits(Codata::valueIn($i, $y)) === $r[3], "value_in $r[1] $r[2]");
                T::check(Codata::isExactIn($i, $y) === ($r[5] === '1'), "is_exact_in $r[1] $r[2]");
            }
            break;
        case 'sigma':
            [$i, $a, $b] = [(int) $r[1], (int) $r[2], (int) $r[3]];
            if ($r[4] === 'err') {
                T::check(throws(static fn () => Codata::changeInSigma($i, $a, $b)), 'sigma err');
            } else {
                T::check(T::bits(Codata::changeInSigma($i, $a, $b)) === $r[4], "sigma $r[1] $r[2] $r[3]");
            }
            break;
        case 'named':
            $plain = Codata::{T::camel($r[1])}();
            $u = Codata::{T::camel($r[1]) . 'U'}();
            T::check(T::bits($plain) === $r[2], $r[1]);
            T::check(T::bits($u->value) === $r[2] && T::bits($u->stdDev) === $r[3], $r[1] . '_u');
            break;
        case 'year_main':
            T::check(Codata::codataYear() === (int) $r[1], 'codata_year');
            break;
        case 'years':
            T::check(str_replace(' ', '', json_encode(Codata::years())) === str_replace(' ', '', $r[1]), 'years');
            break;
        default:
            break;
    }
}
T::check(count($rows) > 1000, 'enough rows replayed');

foreach (table('named_constants.tsv') as $row) {
    $want = (float) $row['expected'];
    $got = Codata::{T::camel($row['function'])}();
    T::check(abs($got - $want) <= 1e-15 * abs($want), $row['function']);
    T::check(Codata::measured(Codata::fromKey($row['key']))->stdDev === (float) $row['uncertainty'], 'uncertainty ' . $row['key']);
}
foreach (table('earlier_years.tsv') as $row) {
    $want = (float) $row['expected'];
    $year = (int) $row['year'];
    $c = Codata::fromKey($row['key']);
    if ($row['kind'] === 'value') {
        T::check(abs(Codata::valueIn($c, $year) - $want) <= 1e-15 * abs($want), 'value_in ' . $row['key']);
    } else {
        $from = (int) $row['from_year'];
        $m = Codata::measuredIn($c, $from);
        $tol = 3e-16 * abs($m->value) / $m->stdDev + 1e-12 * abs($want);
        T::check(abs(Codata::changeInSigma($c, $from, $year) - $want) <= $tol, 'change_in_sigma ' . $row['key']);
    }
}
foreach (table('codata_relations.tsv') as $row) {
    T::check(Codata::key(Codata::fromKey($row['key'])) === $row['key'], 'relation ' . $row['key']);
}
echo "no float forms: the C library has no float function, so nothing is replayed in float\n";
T::finish('replay');
