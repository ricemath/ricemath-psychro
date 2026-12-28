<?php

declare(strict_types=1);

// Load the package without Composer: require this file.
foreach (
    [
        'ErrorKind', 'PsychroException', 'Types', 'Library', 'Native', 'Results',
        'Psychro', 'PsychroUncertain', 'Comfort', 'ComfortUncertain',
    ] as $file
) {
    require_once __DIR__ . '/' . $file . '.php';
}
