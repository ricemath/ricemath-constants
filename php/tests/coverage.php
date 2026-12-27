<?php

declare(strict_types=1);

// Each function of the C header needs a method of Codata and a line on the page, or a line in
// php/not-in-this-package.tsv. RICEMATH_HEADER may name another header (the gate uses this to
// prove that a function with no method fails).
require __DIR__ . '/bootstrap.php';

use RiceMath\Constants\Codata;

$header = getenv('RICEMATH_HEADER') ?: T::root() . '/capi/include/ricemath_constants.h';
$readme = (string) file_get_contents(dirname(__DIR__) . '/README.md');
$skipped = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) ?: [] as $line) {
    $parts = explode("\t", $line, 2);
    T::check(count($parts) === 2 && trim($parts[1]) !== '', "not-in-this-package.tsv line needs a reason: $line");
    $skipped[$parts[0]] = $parts[1] ?? '';
}
$names = T::headerFunctions($header);
T::check($names !== [], 'the header has no functions');
foreach ($names as $name) {
    $method = T::camel($name);
    if (isset($skipped[$name])) {
        T::check(str_contains($readme, $name), "the page lacks the reason for $name");
        echo "not in this package: $name: {$skipped[$name]}\n";
        continue;
    }
    T::check(method_exists(Codata::class, $method), "no method Codata::$method for rm_constants_$name");
    T::check(str_contains($readme, "`Codata::$method("), "the page lacks a line for Codata::$method");
}
echo count($names) . " header functions read\n";
T::finish('coverage');
