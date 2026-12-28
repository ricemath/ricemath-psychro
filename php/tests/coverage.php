<?php

declare(strict_types=1);

// Each C function of the headers has a call in a wrapper or a line with a reason in
// php/not-in-this-package.tsv. Usage: php coverage.php ROOT

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});

/**
 * Return the names that have no call in the text and no reason.
 *
 * @param list<string> $names
 * @param array<string, string> $reasons
 * @return list<string>
 */
function missing(array $names, string $wrappers, array $reasons): array
{
    $bad = [];
    foreach ($names as $n) {
        $called = preg_match('/\b' . preg_quote($n, '/') . '\b/', $wrappers) === 1;
        if (!$called && trim($reasons[$n] ?? '') === '') {
            $bad[] = $n;
        }
    }
    return $bad;
}

$root = $argv[1] ?? '.';
$headers = [
    'ricemath_psychro.h', 'ricemath_psychro_comfort.h', 'ricemath_psychro_comfort_uncertain.h',
    'ricemath_psychro_uncertain.h', 'ricemath_psychro_whole_task.h',
];
$names = [];
foreach ($headers as $h) {
    $text = file_get_contents("$root/capi/generated/$h");
    preg_match_all('/\b(rm_psychro\w*)\s*\(/', (string) $text, $m);
    $names = array_merge($names, $m[1]);
}
$names = array_values(array_unique($names));
sort($names);
if ($names === []) {
    fwrite(STDERR, "coverage: no function name was found in the C headers\n");
    exit(1);
}
$wrappers = '';
foreach (glob("$root/php/src/*.php") ?: [] as $file) {
    $wrappers .= file_get_contents($file) . "\n";
}
$reasons = [];
foreach (file("$root/php/not-in-this-package.tsv", FILE_IGNORE_NEW_LINES) ?: [] as $line) {
    if (trim($line) !== '') {
        $p = explode("\t", $line);
        $reasons[$p[0]] = $p[1] ?? '';
    }
}

// The check must fail for a function with no call and no reason, and name it.
$probe = missing(['rm_psychro_function_with_no_wrapper'], $wrappers, $reasons);
if ($probe !== ['rm_psychro_function_with_no_wrapper']) {
    fwrite(STDERR, "coverage: the check does not find a function with no wrapper\n");
    exit(1);
}

$bad = missing($names, $wrappers, $reasons);
if ($bad !== []) {
    fwrite(STDERR, 'coverage: no wrapper and no reason for: ' . implode(', ', $bad) . "\n");
    exit(1);
}
$unknown = array_values(array_diff(array_keys($reasons), $names));
if ($unknown !== []) {
    fwrite(STDERR, 'coverage: the tsv file names no C function: ' . implode(', ', $unknown) . "\n");
    exit(1);
}
$count = count($names);
$with = $count - count($reasons);
echo "coverage: $with of $count functions have a wrapper call, " . count($reasons) . " have a reason\n";
