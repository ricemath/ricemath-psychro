<?php

declare(strict_types=1);

namespace RiceMath\Psychro;

/** A measured value: the value and its standard deviation, in the unit of the value. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** Make the C structure of this value; `$type` is rm_measured or rm_measured_f32. */
    public function toC(string $type): \FFI\CData
    {
        $c = Native::ffi()->new($type);
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
        return $c;
    }
}

/**
 * A result with a standard deviation. `note` is 0 when there is nothing to say; otherwise
 * `noteText` tells it (for example that an input is near a limit of the equation).
 */
final readonly class MeasuredOut
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public string $noteText,
    ) {
    }

    /** Read the C structure rm_measured_out (or rm_measured_out_f32). */
    public static function fromC(\FFI\CData $c): self
    {
        $text = Native::ffi()->rm_psychro_note_text($c->note);
        return new self(
            (float) $c->value,
            (float) $c->std_dev,
            (int) $c->note,
            $text === null ? '' : \FFI::string($text),
        );
    }
}

/**
 * The result of a propagate call: one MeasuredOut for each output, the names of the outputs
 * and the gradient (one list of derivatives for each output, one number for each input).
 */
final readonly class PropagateResult
{
    /**
     * @param list<MeasuredOut> $outputs
     * @param list<string> $names
     * @param list<list<float>> $gradient
     */
    public function __construct(
        public array $outputs,
        public array $names,
        public array $gradient,
    ) {
    }

    /** Return the output with this name. */
    public function get(string $name): MeasuredOut
    {
        $at = array_search($name, $this->names, true);
        if ($at === false) {
            throw PsychroException::badArgument('PropagateResult::get', "no output named $name");
        }
        return $this->outputs[$at];
    }
}

/**
 * The result of a batch call. `outputs` has a list of values for each output name, `values` is
 * the first of them, `status` has the status code of each row (0 is success; a failed row holds
 * NaN) and `summary` has the statistics when the call asked for them (else null).
 */
final readonly class BatchResult
{
    /**
     * @param array<string, list<float|int>> $outputs
     * @param list<int> $values
     * @param list<int> $status
     * @param array<string, float|int>|null $summary
     */
    public function __construct(
        public array $outputs,
        public array $values,
        public array $status,
        public ?array $summary,
    ) {
    }
}
