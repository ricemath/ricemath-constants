<?php

declare(strict_types=1);

// Run the example of php/README.md and compare its output with the output block of the page.
// Argument 1: the folder for the files of this test (under target/).
require __DIR__ . '/bootstrap.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
T::check(!str_contains($page, '<!-- package: in preparation -->'), 'the page is not "in preparation"');
T::check(preg_match('/^## Example\n.*?```php\n(.*?)```.*?\nOutput:\n\n```text\n(.*?)```/ms', $page, $m) === 1, 'the page has an example and its output');
$dir = $argv[1] ?? sys_get_temp_dir();
if (!is_dir($dir)) {
    mkdir($dir, 0o777, true);
}
$code = str_replace("require 'vendor/autoload.php';", 'require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';', $m[1] ?? '');
T::check($code !== ($m[1] ?? ''), 'the example loads vendor/autoload.php');
file_put_contents("$dir/example.php", $code);
$out = shell_exec(escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg("$dir/example.php") . ' 2>&1');
T::check($out === ($m[2] ?? null), "the example output is the output of the page:\n" . $out);
T::finish('page');
