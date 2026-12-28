<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\EllipticModular\Complex;
use RiceMath\EllipticModular\Elliptic;
use RiceMath\EllipticModular\EllipticException;
use RiceMath\EllipticModular\ErrorKind;
use RiceMath\EllipticModular\Measured;

function expect_error(callable $call, ErrorKind $kind, ?string $field, string $label): EllipticException
{
    try {
        $call();
    } catch (EllipticException $e) {
        check($e->kind === $kind, "{$label}: kind {$e->kind->name}");
        check($field === null || $e->field === $field, "{$label}: field '{$e->field}'");
        return $e;
    }
    fail("{$label}: no error");
}

$e = expect_error(static fn () => Elliptic::ellipk(2.0), ErrorKind::InvalidInput, 'm', 'ellipk');
check($e->position === 0 && $e->status === 1 + 256, 'position and status of ellipk');
expect_error(static fn () => Elliptic::jacobiSn(0.5, NAN), ErrorKind::InvalidInput, 'm', 'sn nan');
expect_error(static fn () => Elliptic::ellipkU(new Measured(0.5, -1.0)), ErrorKind::BadStdDev, 'std_dev', 'bad std_dev');
expect_error(static fn () => Elliptic::lCoefficients([1, 2], [0]), ErrorKind::InvalidInput, 'bad', 'short list');
expect_error(static fn () => Elliptic::ellipkPropagate([0.5], [0.1, 0.2]), ErrorKind::InvalidInput, 'std_dev', 'short std_dev');
check(ErrorKind::fromCode(3 + 256 * 2) === ErrorKind::NoValue, 'fromCode keeps the low byte');
check(ErrorKind::fromCode(99) === ErrorKind::UnknownError, 'unknown code');
check(Elliptic::errorKindName(3) === 'no_value', 'errorKindName');
check(Elliptic::version() !== '', 'version');
$ok = Elliptic::reduceTau(new Complex(0.3, 0.2));
check($ok->a * $ok->d - $ok->b * $ok->c === 1, 'reduceTau determinant');
echo "errors ok\n";
