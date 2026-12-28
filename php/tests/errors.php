<?php

declare(strict_types=1);

// Errors, notes and argument checks. No PHP message of any level may appear.

use RiceMath\Psychro\Comfort;
use RiceMath\Psychro\ErrorKind;
use RiceMath\Psychro\Measured;
use RiceMath\Psychro\Psychro;
use RiceMath\Psychro\PsychroException;
use RiceMath\Psychro\PsychroUncertain;

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

$failed = [];
function check(bool $ok, string $what): void
{
    global $failed;
    if (!$ok) {
        $failed[] = $what;
    }
}

function thrown(callable $f): ?PsychroException
{
    try {
        $f();
    } catch (PsychroException $e) {
        return $e;
    }
    return null;
}

$e = thrown(static fn() => Psychro::humRatioFromRelHumSi(20.0, 2.0, 101325.0));
check($e !== null && $e->kind === ErrorKind::OutOfRange, 'out of range kind');
check($e !== null && $e->inputIndex === 1, 'input index of rel_hum is 1');
check($e !== null && $e->statusCode === 513, 'status code 513');
check($e !== null && $e->function === 'rm_psychro_hum_ratio_from_rel_hum_si', 'function name');
check($e !== null && str_contains($e->getMessage(), 'out_of_range'), 'message has the kind name');

$e = thrown(static fn() => Psychro::humRatioFromRelHumSi(NAN, 0.5, 101325.0));
check($e !== null && $e->kind === ErrorKind::NonFinite && $e->inputIndex === 0, 'NaN input');

$e = thrown(static fn() => Psychro::humRatioFromRelHumSiF32(20.0, 2.0, 101325.0));
check($e !== null && $e->kind === ErrorKind::OutOfRange, 'float form error');

$e = thrown(static fn() => PsychroUncertain::satVapPresSiU(new Measured(20.0, -1.0)));
check($e !== null && $e->kind === ErrorKind::BadStdDev, 'negative standard deviation');

$e = thrown(static fn() => Comfort::heatIndexF(80.0, 5.0));
check($e !== null && $e->kind === ErrorKind::OutOfRange, 'comfort error');

$e = thrown(static fn() => Psychro::airStateSi(25.0, 7, 0.5, 101325.0));
check($e !== null && $e->kind === ErrorKind::OutOfRange && $e->inputIndex === 1, 'unknown air kind');

// A batch call does not throw for a failed row: the row has a code and NaN.
$b = Psychro::dryAirDensitySiBatch([20.0, -500.0], [101325.0, 101325.0]);
check($b->status[0] === 0 && $b->status[1] !== 0, 'batch status codes');
check(is_nan($b->values[1]), 'a failed row holds NaN');
$b = Psychro::dryAirDensitySiBatchStats([20.0, 30.0], [101325.0, 101325.0], 5);
check($b->summary !== null && $b->summary['count'] === 2, 'batch summary count');
check($b->summary !== null && $b->summary['minRow'] >= 5, 'first row number');

// Arguments that PHP cannot pass.
$e = thrown(static fn() => Psychro::dryAirDensitySiBatch([20.0], [1.0, 2.0]));
check($e !== null && $e->kind === ErrorKind::BadArgument, 'batch lists of different length');
$e = thrown(static fn() => PsychroUncertain::satVapPresSiPropagate([1.0, 2.0], [0.1, 0.1]));
check($e !== null && $e->kind === ErrorKind::BadArgument, 'propagate with a wrong count');
$e = thrown(static fn() => PsychroUncertain::satVapPresSiPropagate([20.0], [0.5], [[1.0, 0.0]]));
check($e !== null && $e->kind === ErrorKind::BadArgument, 'propagate with a matrix that is not square');
$e = thrown(static fn() => PsychroUncertain::satVapPresSiPropagate([20.0], [-1.0]));
check($e !== null && $e->kind === ErrorKind::BadStdDev, 'propagate with a bad standard deviation');

// Results with a standard deviation.
$u = PsychroUncertain::satVapPresSiU(new Measured(20.0, 0.5));
check($u->stdDev > 0.0 && $u->note === 0 && $u->noteText !== '', 'MeasuredOut');
$plain = Psychro::satVapPresSi(20.0);
check(abs($u->value - $plain) <= 1e-9 * abs($plain), 'U form gives the plain value');
$p = PsychroUncertain::satVapPresSiPropagate([20.0], [0.5]);
check(abs($p->outputs[0]->stdDev - $u->stdDev) <= 1e-9 * $u->stdDev, 'propagate agrees with U');
check(count($p->gradient) === 1 && count($p->gradient[0]) === 1, 'gradient shape');
check($p->get($p->names[0]) === $p->outputs[0], 'PropagateResult::get');

foreach ([ErrorKind::fromCode(5), ErrorKind::fromCode(7 + 256), ErrorKind::fromCode(200)] as $i => $k) {
    check($k === [ErrorKind::NullPointer, ErrorKind::BadCorrelation, ErrorKind::Unknown][$i], "fromCode $i");
}

if ($failed !== []) {
    fwrite(STDERR, "errors FAILED:\n  " . implode("\n  ", $failed) . "\n");
    exit(1);
}
echo "errors: all checks passed\n";
