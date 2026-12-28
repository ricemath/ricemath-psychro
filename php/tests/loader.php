<?php

declare(strict_types=1);

// The loader order and the error text when no library is found. Usage: php loader.php LIB

use RiceMath\Psychro\ErrorKind;
use RiceMath\Psychro\Library;
use RiceMath\Psychro\PsychroException;

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    throw new ErrorException($text, 0, $no, $file, $line);
});
require dirname(__DIR__) . '/src/autoload.php';

$good = $argv[1] ?? (string) getenv(Library::ENV);
$failed = [];

putenv(Library::ENV . '=/no/such/folder/' . Library::fileName());
$list = Library::candidates();
if (count($list) !== 3 || $list[0] !== '/no/such/folder/' . Library::fileName()
    || !str_ends_with($list[1], '/php/lib/' . Library::fileName()) || $list[2] !== Library::fileName()) {
    $failed[] = 'the order is the variable, php/lib/, then the search of the system';
}

if (!is_file(dirname(__DIR__) . '/lib/' . Library::fileName())) {
    try {
        Library::open();
        $failed[] = 'a missing library gave no exception';
    } catch (PsychroException $e) {
        $m = $e->getMessage();
        if ($e->kind !== ErrorKind::LibraryNotFound) {
            $failed[] = 'the kind of a missing library is LibraryNotFound';
        }
        foreach (['/no/such/folder/', '/lib/', 'tried'] as $part) {
            if (!str_contains($m, $part)) {
                $failed[] = "the message does not name what was tried: $part";
            }
        }
    }
} else {
    echo "loader: php/lib/ has a library, the failure case is skipped\n";
}

putenv(Library::ENV . '=' . $good);
$ffi = Library::open();
if (!$ffi instanceof FFI) {
    $failed[] = 'open gives the FFI object';
}
if (Library::version() === '') {
    $failed[] = 'the library has a version text';
}

if ($failed !== []) {
    fwrite(STDERR, "loader FAILED:\n  " . implode("\n  ", $failed) . "\n");
    exit(1);
}
echo 'loader: ok, library version ' . Library::version() . "\n";
