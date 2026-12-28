<?php

declare(strict_types=1);

namespace RiceMath\Psychro;

/** Finds and loads the C library. */
final class Library
{
    public const ENV = 'RICEMATH_PSYCHRO_LIB';
    private const BASE = 'ricemath_psychro_capi';

    /** Return the file name of the library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Windows' => self::BASE . '.dll',
            'Darwin' => 'lib' . self::BASE . '.dylib',
            default => 'lib' . self::BASE . '.so',
        };
    }

    /**
     * Return the places that the loader tries, in order: the variable RICEMATH_PSYCHRO_LIB,
     * the folder php/lib/ of this package, then the search of the system.
     *
     * @return list<string>
     */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv(self::ENV);
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . '/lib/' . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** Load the C library and declare its functions. */
    public static function open(): \FFI
    {
        if (!extension_loaded('ffi')) {
            throw new PsychroException(
                ErrorKind::LibraryNotFound,
                'the PHP extension ffi is not loaded (set ffi.enable=1 and load ext-ffi)',
            );
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        if ($declarations === false) {
            throw new PsychroException(ErrorKind::LibraryNotFound, 'declarations.h is not readable');
        }
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, '/') && !is_file($path)) {
                $tried[] = "$path (no such file)";
                continue;
            }
            try {
                return \FFI::cdef($declarations, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = "$path (" . $e->getMessage() . ')';
            }
        }
        $text = 'the C library ' . self::fileName() . ' was not found; tried: ' . implode('; ', $tried);
        throw new PsychroException(ErrorKind::LibraryNotFound, $text);
    }

    /** Return the version text of the C library. */
    public static function version(): string
    {
        $text = Native::ffi()->rm_psychro_version();
        return is_string($text) ? $text : '';
    }
}
