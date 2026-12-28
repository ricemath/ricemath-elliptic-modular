<?php

declare(strict_types=1);

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require_once __DIR__ . '/../src/autoload.php';

/** Fail the test program with a message. */
function fail(string $message): never
{
    fwrite(STDERR, "FAILED: {$message}\n");
    exit(1);
}

/** Check a condition. */
function check(bool $ok, string $message): void
{
    if (!$ok) {
        fail($message);
    }
}

/** Give the camel case form of a snake case name, as the generator does. */
function camel(string $name): string
{
    $parts = explode('_', $name);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

/** Give the C function names that the two headers declare. */
function header_functions(): array
{
    $names = [];
    foreach (['ricemath_elliptic.h', 'ricemath_elliptic_uncertain.h'] as $file) {
        $text = file_get_contents(__DIR__ . '/../../capi/include/' . $file);
        preg_match_all('/^[\w ]+ \**(rm_elliptic_\w+)\(/m', $text, $found);
        foreach ($found[1] as $name) {
            $names[$name] = true;
        }
    }
    return array_keys($names);
}
