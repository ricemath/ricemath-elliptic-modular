<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

$page = file_get_contents(__DIR__ . '/../README.md');
check(!str_contains($page, 'package: in preparation'), 'the page still says: in preparation');
check(preg_match('/^## Release notes$/m', $page) === 1, 'no Release notes');
// Each method of the wrapper has a line in the table.
$source = file_get_contents(__DIR__ . '/../src/Elliptic.php');
preg_match_all('/public static function (\w+)\(/', $source, $methods);
$missing = [];
foreach ($methods[1] as $method) {
    if (!str_contains($page, '`' . $method . '`') && !str_contains($page, '`Elliptic::' . $method . '`')) {
        $missing[] = $method;
    }
}
check($missing === [], 'not on the page: ' . implode(', ', $missing));
// Run the example of the page and compare its output.
preg_match('/^## Example$.*?```php\n(.*?)```.*?```text\n(.*?)```/ms', $page, $m);
check(isset($m[2]), 'the page has no example with output');
$code = str_replace("require 'vendor/autoload.php';", "require '" . realpath(__DIR__ . '/../src/autoload.php') . "';", $m[1]);
$file = sys_get_temp_dir() . '/php-elliptic-example-' . getmypid() . '.php';
file_put_contents($file, $code);
$cmd = escapeshellarg(PHP_BINARY) . ' -d ffi.enable=1 -d error_reporting=-1 ' . escapeshellarg($file) . ' 2>&1';
$output = shell_exec($cmd);
unlink($file);
check($output === $m[2], "the example prints:\n{$output}\nbut the page says:\n{$m[2]}");
echo "page ok\n";
