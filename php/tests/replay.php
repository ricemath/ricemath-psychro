<?php

declare(strict_types=1);

// Replay the rows of the C replay table (V rows: values, E rows: errors) through the PHP
// methods, with the tolerances of the Java test. Usage: php replay.php table.txt

use RiceMath\Psychro\ErrorKind;
use RiceMath\Psychro\Psychro;
use RiceMath\Psychro\PsychroException;

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

function camel(string $s): string
{
    $p = explode('_', $s);
    return $p[0] . implode('', array_map('ucfirst', array_slice($p, 1)));
}

/** Read a number as the C library writes it: also inf, -inf and nan. */
function num(string $t): float
{
    return match (strtolower($t)) {
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        'nan', '+nan', '-nan' => NAN,
        default => (float) $t,
    };
}

function to_f32(float $x): float
{
    $unpacked = unpack('f', pack('f', $x));
    return $unpacked[1];
}

/** @return list<float> */
function outputs(mixed $r): array
{
    if (is_int($r) || is_float($r)) {
        return [(float) $r];
    }
    return array_map(static fn($v): float => (float) $v, array_values(get_object_vars($r)));
}

$failures = [];
$values = 0;
$errors = 0;
$skipped = 0;
$replayed = [];
$lines = file($argv[1], FILE_IGNORE_NEW_LINES);
if ($lines === false) {
    fwrite(STDERR, "replay: cannot read {$argv[1]}\n");
    exit(1);
}
foreach ($lines as $line) {
    $t = preg_split('/\s+/', trim($line));
    if (count($t) < 5 || !($t[0] === 'V' || $t[0] === 'E')) {
        $skipped++;
        continue;
    }
    $f32 = $t[4] === 'f32';
    $name = camel($t[2] . '_' . $t[3]);
    $method = $name . ($f32 ? 'F32' : '');
    if (!method_exists(Psychro::class, $method)) {
        $failures[] = "{$t[1]}: no method $method";
        continue;
    }
    $replayed[$method] = true;
    $nin = (new ReflectionMethod(Psychro::class, $method))->getNumberOfParameters();
    $in = [];
    for ($i = 0; $i < $nin; $i++) {
        $in[] = num($t[5 + $i]);
    }
    try {
        $r = Psychro::$method(...$in);
    } catch (PsychroException $e) {
        if ($t[0] === 'V') {
            $failures[] = "{$t[1]}: unexpected {$e->getMessage()}";
            continue;
        }
        $code = (int) $t[5 + $nin];
        $want = ErrorKind::from($code & 0xff);
        $idx = $code >= 256 ? intdiv($code, 256) - 1 : -1;
        if ($e->kind !== $want || $e->inputIndex !== $idx || $e->statusCode !== $code) {
            $failures[] = "{$t[1]}: error {$e->kind->name}/{$e->inputIndex} want {$want->name}/$idx";
        }
        $errors++;
        continue;
    }
    if ($t[0] === 'E') {
        $failures[] = "{$t[1]}: expected an error, got a value";
        continue;
    }
    $got = outputs($r);
    $tol = num($t[5 + $nin]);
    $n = (int) $t[6 + $nin];
    for ($j = 0; $j < $n; $j++) {
        $k = (int) $t[7 + $nin + 4 * $j];
        $want = num($t[8 + $nin + 4 * $j]);
        $a = num($t[9 + $nin + 4 * $j]);
        $s = num($t[10 + $nin + 4 * $j]);
        $den = $a * abs($want) + $s;
        $g = $got[$k];
        if ($f32) {
            $want = to_f32($want);
            $g = to_f32($g);
        }
        $d = abs($g - $want);
        $e = $den > 0 ? $d / $den : $d;
        if (!($e <= $tol)) {
            $failures[] = "{$t[1]} $method output $k: got $g want $want";
        }
    }
    $values++;
}
echo "replay: $values value rows, $errors error rows, $skipped other rows skipped\n";

// A function with no replay data is named here with the reason. It is not a failure.
$none = [];
foreach ((new ReflectionClass(Psychro::class))->getMethods(ReflectionMethod::IS_STATIC) as $m) {
    $n = $m->getName();
    if (isset($replayed[$n])) {
        continue;
    }
    $why = str_contains($n, 'Batch')
        ? 'a call for a column; the table has rows of single calls only'
        : 'the replay table has no row for this function';
    $none[$why][] = $n;
}
foreach ($none as $why => $names) {
    echo 'replay: no replay data (' . $why . '): ' . implode(', ', $names) . "\n";
}

if ($failures !== [] || $values === 0) {
    foreach (array_slice($failures, 0, 20) as $f) {
        fwrite(STDERR, "$f\n");
    }
    fwrite(STDERR, 'replay FAILED: ' . count($failures) . "\n");
    exit(1);
}
