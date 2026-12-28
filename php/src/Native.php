<?php

declare(strict_types=1);

namespace RiceMath\Psychro;

/** The calls to the C library. The generated classes use only this class. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** Return the loaded C library. */
    public static function ffi(): \FFI
    {
        return self::$ffi ??= Library::open();
    }

    /** Return the text of a note of the C library (the empty text when it has none). */
    public static function noteText(int $note): string
    {
        $text = self::ffi()->rm_psychro_note_text($note);
        return is_string($text) ? $text : '';
    }

    /** Return the name of a status code of the C library. */
    public static function kindName(int $code): string
    {
        $text = self::ffi()->rm_psychro_error_kind_name($code);
        return is_string($text) ? $text : 'unknown';
    }

    /**
     * Call a C function with scalar inputs and give back the outputs.
     *
     * An output type of double, float or int32_t gives a PHP number, rm_measured_out and
     * rm_measured_out_f32 give a MeasuredOut, any other type gives the C structure.
     *
     * @param list<mixed> $args
     * @param list<string> $outs
     * @return list<mixed>
     */
    public static function call(string $function, array $args, array $outs): array
    {
        $ffi = self::ffi();
        $cells = [];
        $pointers = [];
        foreach ($outs as $type) {
            $cell = $ffi->new($type);
            $cells[] = $cell;
            $pointers[] = \FFI::addr($cell);
        }
        $code = $ffi->$function(...$args, ...$pointers);
        if ($code !== 0) {
            throw PsychroException::fromCode($code, $function);
        }
        $result = [];
        foreach ($outs as $i => $type) {
            $result[] = match ($type) {
                'double', 'float', 'int32_t' => $cells[$i]->cdata,
                'rm_measured_out', 'rm_measured_out_f32' => MeasuredOut::fromC($cells[$i]),
                default => $cells[$i],
            };
        }
        return $result;
    }

    /**
     * Call a propagate function.
     *
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<list<float>>|null $corr the matrix of correlations, or null for independent inputs
     * @param list<string> $names the names of the outputs
     */
    public static function propagate(
        string $function,
        string $type,
        array $values,
        array $stdDevs,
        ?array $corr,
        array $names,
    ): PropagateResult {
        $ffi = self::ffi();
        $n = count($values);
        $m = count($names);
        if (count($stdDevs) !== $n) {
            throw PsychroException::badArgument($function, 'values and stdDevs differ in length');
        }
        $v = $ffi->new("{$type}[$n]");
        $s = $ffi->new("{$type}[$n]");
        for ($i = 0; $i < $n; $i++) {
            $v[$i] = (float) $values[$i];
            $s[$i] = (float) $stdDevs[$i];
        }
        $c = null;
        if ($corr !== null) {
            if (count($corr) !== $n) {
                throw PsychroException::badArgument($function, 'corr must have one row for each input');
            }
            $c = $ffi->new("{$type}[" . ($n * $n) . ']');
            for ($i = 0; $i < $n; $i++) {
                if (count($corr[$i]) !== $n) {
                    throw PsychroException::badArgument($function, 'corr must be square');
                }
                for ($j = 0; $j < $n; $j++) {
                    $c[$i * $n + $j] = (float) $corr[$i][$j];
                }
            }
        }
        $ov = $ffi->new("{$type}[$m]");
        $os = $ffi->new("{$type}[$m]");
        $on = $ffi->new("int32_t[$m]");
        $og = $ffi->new("{$type}[" . ($m * $n) . ']');
        $code = $ffi->$function(
            $v,
            $s,
            $c,
            $ov,
            $os,
            $on,
            $og,
        );
        if ($code !== 0) {
            throw PsychroException::fromCode($code, $function);
        }
        $outputs = [];
        $gradient = [];
        for ($k = 0; $k < $m; $k++) {
            $outputs[] = new MeasuredOut(
                (float) $ov[$k],
                (float) $os[$k],
                (int) $on[$k],
                self::noteText((int) $on[$k]),
            );
            $row = [];
            for ($i = 0; $i < $n; $i++) {
                $row[] = (float) $og[$k * $n + $i];
            }
            $gradient[] = $row;
        }
        return new PropagateResult($outputs, $names, $gradient);
    }

    /**
     * Call a batch function.
     *
     * @param list<array<int, float|int>> $inputs one list of numbers for each input
     * @param string $inType double or float
     * @param list<array{string, string}> $outs the name and the C type of each output
     * @param int|null $firstRow the number of the first row for the statistics call, or null
     *     for the call with no statistics
     */
    public static function batch(
        string $function,
        string $inType,
        array $inputs,
        array $outs,
        ?int $firstRow,
    ): BatchResult {
        $ffi = self::ffi();
        $count = count($inputs[0] ?? []);
        $args = [$count];
        foreach ($inputs as $list) {
            if (count($list) !== $count) {
                throw PsychroException::badArgument($function, 'the input lists differ in length');
            }
            $cells = $ffi->new("{$inType}[" . max($count, 1) . ']');
            $i = 0;
            foreach ($list as $x) {
                $cells[$i++] = (float) $x;
            }
            $args[] = $cells;
        }
        $outCells = [];
        foreach ($outs as [, $type]) {
            $cell = $ffi->new("{$type}[" . max($count, 1) . ']');
            $outCells[] = $cell;
            $args[] = $cell;
        }
        $status = $ffi->new('int32_t[' . max($count, 1) . ']');
        $args[] = $status;
        $stats = null;
        if ($firstRow !== null) {
            $stats = $ffi->new('RmBatchStats');
            $ffi->rm_psychro_stats_init(\FFI::addr($stats), \FFI::sizeof($stats));
            $stats->flags = 1;
            $args[] = $firstRow;
            $args[] = \FFI::addr($stats);
        }
        $code = $ffi->$function(...$args);
        if ($code !== 0) {
            throw PsychroException::fromCode($code, $function);
        }
        $named = [];
        foreach ($outs as $k => [$name]) {
            $list = [];
            for ($i = 0; $i < $count; $i++) {
                $list[] = $outCells[$k][$i];
            }
            $named[$name] = $list;
        }
        $codes = [];
        for ($i = 0; $i < $count; $i++) {
            $codes[] = (int) $status[$i];
        }
        $summary = null;
        if ($stats !== null) {
            $s = $stats->summary;
            $summary = [
                'count' => (int) $s->count,
                'failed' => (int) $s->failed,
                'mean' => (float) $s->mean,
                'stdDev' => (float) $s->std_dev,
                'min' => (float) $s->min,
                'minRow' => (int) $s->min_row,
                'max' => (float) $s->max,
                'maxRow' => (int) $s->max_row,
            ];
        }
        return new BatchResult($named, array_values($named)[0] ?? [], $codes, $summary);
    }
}
