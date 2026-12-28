<?php

declare(strict_types=1);

// The page php/README.md: no preparation marker, each public method is named in the table,
// and the page makes no claim about a package index. Usage: php page.php ROOT

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});

$root = $argv[1] ?? '.';
$page = (string) file_get_contents("$root/php/README.md");
$failed = [];
if (str_contains($page, '<!-- package: in preparation -->')) {
    $failed[] = 'the page still has the preparation marker';
}
foreach (['## Release notes', '## Install', '## Example', '## How to read an error'] as $h) {
    if (!str_contains($page, "\n$h")) {
        $failed[] = "the page has no section $h";
    }
}
foreach (['Maven Central', 'Packagist', 'NuGet', 'Swift package index', 'composer require ricemath/'] as $w) {
    if (str_contains($page, $w)) {
        $failed[] = "the page says '$w'";
    }
}
$table = explode('<!-- functions:end -->', explode('<!-- functions:begin', $page)[1] ?? '')[0];
$methods = [];
foreach (['Psychro', 'PsychroUncertain', 'Comfort', 'ComfortUncertain'] as $c) {
    preg_match_all('/public static function (\w+)\(/', (string) file_get_contents("$root/php/src/$c.php"), $m);
    foreach ($m[1] as $name) {
        $methods["$c::$name"] = $name;
    }
}
if ($methods === []) {
    $failed[] = 'no public method was found';
}
foreach ($methods as $key => $name) {
    if (!str_contains($table, "`$name`")) {
        $failed[] = "the table does not name $key";
    }
}
if ($failed !== []) {
    fwrite(STDERR, "page FAILED:\n  " . implode("\n  ", array_slice($failed, 0, 20)) . "\n");
    exit(1);
}
echo 'page: ok, ' . count($methods) . " methods are in the table\n";
