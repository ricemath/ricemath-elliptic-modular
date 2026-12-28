<?php

declare(strict_types=1);

namespace RiceMath\EllipticModular;

/** The error of a call. It has the kind, the status code and the fields of the C error detail. */
final class EllipticException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $status = 0,
        public readonly ?int $position = null,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message, $status);
    }

    /** Make the error of a failed call from the status code and the C error detail. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $kind = ErrorKind::fromCode($code);
        $slot = $code >> 8;
        $position = $slot > 0 ? $slot - 1 : null;
        $set = $detail->set;
        $field = \FFI::string($detail->field);
        $reason = \FFI::string($detail->reason);
        $message = $kind->name . ($field !== '' ? " at {$field}" : '') . ($reason !== '' ? ": {$reason}" : '');
        return new self(
            $kind,
            $message,
            $code,
            $position,
            $field,
            $reason,
            ($set & 1) !== 0 ? $detail->expected : null,
            ($set & 2) !== 0 ? $detail->found : null,
            ($set & 4) !== 0 ? $detail->index : null,
            ($set & 8) !== 0 ? $detail->expected_value : null,
            ($set & 16) !== 0 ? $detail->found_value : null,
        );
    }

    /** Make the error of an argument that the package rejects before the call. */
    public static function badArgument(string $field, string $reason): self
    {
        return new self(ErrorKind::InvalidInput, "InvalidInput at {$field}: {$reason}", 1, null, $field, $reason);
    }

    /** Make the error of a library that cannot be loaded. */
    public static function notFound(string $message): self
    {
        return new self(ErrorKind::LibraryNotFound, $message);
    }
}
