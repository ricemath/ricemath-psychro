<?php

declare(strict_types=1);

namespace RiceMath\Psychro;

/**
 * The one exception of the package.
 *
 * `kind` is the kind of the error, `code` is the status code of the C library (0 when the
 * error did not come from the C library), `inputIndex` is the place of the input that caused
 * the error (0 is the first input; -1 when no input is named) and `function` is the C function.
 */
final class PsychroException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly int $statusCode = 0,
        public readonly int $inputIndex = -1,
        public readonly string $function = '',
    ) {
        parent::__construct($message, $statusCode);
    }

    /** Make the exception for a status code of a C function. */
    public static function fromCode(int $code, string $function): self
    {
        $kind = ErrorKind::fromCode($code);
        $index = $code >= 256 ? intdiv($code, 256) - 1 : -1;
        $name = Native::ffi()->rm_psychro_error_kind_name($code);
        $text = $name === null ? 'unknown' : \FFI::string($name);
        $where = $index >= 0 ? ", input $index" : '';
        return new self($kind, "$function: $text (code $code$where)", $code, $index, $function);
    }

    /** Make the exception for an argument that PHP cannot pass to the C library. */
    public static function badArgument(string $function, string $reason): self
    {
        return new self(ErrorKind::BadArgument, "$function: $reason", 0, -1, $function);
    }
}
