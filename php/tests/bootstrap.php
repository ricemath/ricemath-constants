<?php

declare(strict_types=1);

// Shared by the tests: every warning and deprecation is an error, and check() counts failures.
error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

final class T
{
    public static int $checks = 0;
    public static int $failures = 0;

    public static function check(bool $ok, string $what): void
    {
        ++self::$checks;
        if (!$ok) {
            ++self::$failures;
            if (self::$failures <= 20) {
                fwrite(STDERR, "FAIL: $what\n");
            }
        }
    }

    public static function root(): string
    {
        return dirname(__DIR__, 2);
    }

    public static function bits(float $v): string
    {
        return bin2hex(pack('E', $v));
    }

    public static function camel(string $snake): string
    {
        return lcfirst(str_replace('_', '', ucwords($snake, '_')));
    }

    /** Names (without the prefix) of the functions in a C header. */
    public static function headerFunctions(string $header): array
    {
        preg_match_all('/^int32_t rm_constants_(\w+)\(/m', (string) file_get_contents($header), $m);
        return $m[1];
    }

    public static function finish(string $name): never
    {
        echo $name . ': ' . self::$checks . ' checks, ' . self::$failures . " failures\n";
        exit(self::$failures === 0 ? 0 : 1);
    }
}
