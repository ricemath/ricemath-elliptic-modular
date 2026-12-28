<?php

declare(strict_types=1);

namespace RiceMath\EllipticModular;

/** Helpers that copy arrays to and from C memory. */
final class Marshal
{
    /**
     * Copy a PHP array to a new C array of the given length.
     *
     * @param array<int|float> $values
     */
    public static function array(\FFI $ffi, string $ctype, array $values, int $length, string $field): \FFI\CData
    {
        if (count($values) !== $length) {
            throw EllipticException::badArgument($field, "the list has " . count($values) . " values, {$length} are needed");
        }
        $buffer = $ffi->new($ctype . '[' . max(1, $length) . ']');
        $i = 0;
        foreach ($values as $value) {
            $buffer[$i++] = $value;
        }
        return $buffer;
    }

    /**
     * Copy the first values of a C array to a PHP list.
     *
     * @return list<int|float>
     */
    public static function list(\FFI\CData $buffer, int $length): array
    {
        $out = [];
        for ($i = 0; $i < $length; $i++) {
            $out[] = $buffer[$i];
        }
        return $out;
    }
}
