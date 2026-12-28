<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$names = header_functions();
check(count($names) > 0, 'the headers have no function');
$source = file_get_contents(__DIR__ . '/../src/Elliptic.php');
$left = [];
foreach (file(__DIR__ . '/../not-in-this-package.tsv', FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES) as $line) {
    if (str_starts_with($line, '#')) {
        continue;
    }
    $cols = explode("\t", $line);
    check(count($cols) === 2 && trim($cols[1]) !== '', "bad line in not-in-this-package.tsv: {$line}");
    $left[$cols[0]] = true;
}
$missing = [];
foreach ($names as $name) {
    if (!str_contains($source, '->' . $name . '(') && !isset($left[$name])) {
        $missing[] = $name;
    }
}
check($missing === [], 'no PHP call and no line in not-in-this-package.tsv for: ' . implode(', ', $missing));
foreach ($names as $name) {
    $method = camel(substr($name, strlen('rm_elliptic_')));
    if (!isset($left[$name])) {
        check(method_exists(RiceMath\EllipticModular\Elliptic::class, $method), "no method {$method}");
    }
}
echo 'coverage ok: ' . count($names) . ' functions, ' . count($left) . " left out\n";
