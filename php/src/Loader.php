<?php

declare(strict_types=1);

namespace RiceMath\EllipticModular;

/** Finds and loads the C library: the environment variable, then php/lib/, then the system search. */
final class Loader
{
    public const ENV = 'RICEMATH_ELLIPTIC_MODULAR_LIB';
    private static ?\FFI $ffi = null;

    /** Give the FFI object of the C library. It loads the library on the first call. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load(getenv(self::ENV) ?: null, dirname(__DIR__) . '/lib');
    }

    /** Load the library: the file named by $env, then a file in $libDir, then the system search. */
    public static function load(?string $env, string $libDir): \FFI
    {
        $header = file_get_contents(__DIR__ . '/declarations.h');
        if ($header === false) {
            throw EllipticException::notFound('The file declarations.h of the package cannot be read.');
        }
        $names = self::fileNames();
        $tried = [];
        $candidates = [];
        if ($env !== null) {
            $candidates[] = $env;
        }
        foreach ($names as $name) {
            $candidates[] = $libDir . '/' . $name;
        }
        foreach ($names as $name) {
            $candidates[] = $name;
        }
        foreach ($candidates as $path) {
            try {
                if (str_contains($path, '/') && !is_file($path)) {
                    $tried[] = $path . ' (no such file)';
                    continue;
                }
                return \FFI::cdef($header, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw EllipticException::notFound(
            'The C library was not found. Tried, in order: the variable ' . self::ENV
            . ($env === null ? ' (not set)' : '') . ', the folder ' . $libDir . ', the system search. Tried: '
            . implode('; ', $tried)
        );
    }

    /** @return list<string> */
    private static function fileNames(): array
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => ['libricemath_elliptic_modular_capi.dylib'],
            'Windows' => ['ricemath_elliptic_modular_capi.dll'],
            default => ['libricemath_elliptic_modular_capi.so'],
        };
    }
}
