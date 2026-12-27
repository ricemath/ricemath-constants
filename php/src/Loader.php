<?php

declare(strict_types=1);

namespace RiceMath\Constants;

/** Finds the C library and makes the FFI object. */
final class Loader
{
    private static ?\FFI $ffi = null;

    /** Give the file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_constants_capi.dylib',
            'Windows' => 'ricemath_constants_capi.dll',
            default => 'libricemath_constants_capi.so',
        };
    }

    /** Give the FFI object. The first call loads the library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ConstantsException(
                ErrorKind::Internal,
                'ffi',
                'the PHP extension ffi is not loaded; enable it and set ffi.enable (see the page)',
            );
        }
        $declarations = (string) file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        $candidates = [];
        $env = getenv('RICEMATH_CONSTANTS_LIB');
        if (is_string($env) && $env !== '') {
            $candidates[] = ['RICEMATH_CONSTANTS_LIB', $env];
        }
        $candidates[] = ['php/lib', dirname(__DIR__) . '/lib/' . self::fileName()];
        $candidates[] = ['system search', self::fileName()];
        foreach ($candidates as [$label, $path]) {
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\Throwable $e) {
                $tried[] = $label . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new ConstantsException(
            ErrorKind::Internal,
            'library',
            'cannot load ' . self::fileName() . '. Tried: ' . implode('; ', $tried),
        );
    }
}
