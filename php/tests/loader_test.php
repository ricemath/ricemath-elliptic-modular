<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\EllipticModular\EllipticException;
use RiceMath\EllipticModular\ErrorKind;
use RiceMath\EllipticModular\Loader;

$real = getenv(Loader::ENV);
check(is_string($real) && is_file($real), 'the test needs ' . Loader::ENV);
// 1. The variable wins.
check(Loader::load($real, '/nonexistent-folder') instanceof FFI, 'the variable did not load');
// 2. A folder with the library file is used when the variable is unset.
$dir = sys_get_temp_dir() . '/php-elliptic-loader-' . getmypid();
mkdir($dir);
copy($real, $dir . '/' . basename($real));
$name = 'libricemath_elliptic_modular_capi.so';
if (PHP_OS_FAMILY === 'Linux') {
    rename($dir . '/' . basename($real), $dir . '/' . $name);
    check(Loader::load(null, $dir) instanceof FFI, 'the folder did not load');
    unlink($dir . '/' . $name);
}
// 3. Nothing found: the exception names what was tried.
try {
    Loader::load('/nonexistent/lib.so', $dir);
    fail('no exception');
} catch (EllipticException $e) {
    check($e->kind === ErrorKind::LibraryNotFound, 'kind');
    foreach (['/nonexistent/lib.so', $dir, Loader::ENV, 'system search'] as $text) {
        check(str_contains($e->getMessage(), $text), "message lacks '{$text}': " . $e->getMessage());
    }
}
rmdir($dir);
echo "loader ok\n";
