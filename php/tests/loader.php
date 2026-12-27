<?php

declare(strict_types=1);

// The loader order: RICEMATH_CONSTANTS_LIB, then php/lib/, then the system search. The test runs
// small PHP programs in child processes, because the loader keeps the library for the process.
require __DIR__ . '/bootstrap.php';

function child(array $env): array
{
    $code = 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';'
        . 'try { echo RiceMath\Constants\Codata::speedOfLight(); }'
        . ' catch (RiceMath\Constants\ConstantsException $e) { echo "ERR " . $e->getMessage(); }';
    $cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -r ' . escapeshellarg($code) . ' 2>&1';
    $vars = '';
    foreach ($env as $k => $v) {
        $vars .= $k . '=' . escapeshellarg($v) . ' ';
    }
    $out = shell_exec('env -u RICEMATH_CONSTANTS_LIB ' . $vars . $cmd);
    return [(string) $out];
}

$lib = getenv('RICEMATH_CONSTANTS_LIB') ?: '';
T::check($lib !== '' && is_file($lib), 'RICEMATH_CONSTANTS_LIB names the built library');
[$out] = child(['RICEMATH_CONSTANTS_LIB' => $lib]);
T::check($out === '299792458', "env variable loads the library: $out");
[$out] = child(['RICEMATH_CONSTANTS_LIB' => '/nonexistent/libx.so']);
T::check(str_starts_with($out, 'ERR '), 'a bad path fails');
T::check(str_contains($out, 'RICEMATH_CONSTANTS_LIB') && str_contains($out, '/nonexistent/libx.so'), 'the error names the variable and the path');
T::check(str_contains($out, 'php/lib') && str_contains($out, 'system search'), 'the error names the other places that were tried');
T::finish('loader');
