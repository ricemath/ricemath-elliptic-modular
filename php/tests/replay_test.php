<?php

declare(strict_types=1);

require __DIR__ . '/bootstrap.php';

use RiceMath\EllipticModular\Complex;
use RiceMath\EllipticModular\ComplexF32;
use RiceMath\EllipticModular\Elliptic;
use RiceMath\EllipticModular\EllipticException;
use RiceMath\EllipticModular\ErrorKind;
use RiceMath\EllipticModular\Measured;

function num(string $s): float
{
    return match (strtolower($s)) {
        'nan' => NAN,
        'inf' => INF,
        '-inf' => -INF,
        default => (float) $s,
    };
}

function opt(string $s): float
{
    return $s === '-' ? 0.0 : num($s);
}

/** Give the parts of a result: a float or a complex object. */
function parts(mixed $y): array
{
    return is_float($y) ? [$y, 0.0] : [$y->re, $y->im];
}

/** The functions of the fixture tables: name => [argument shape, method]. */
const SHAPES = [
    'ellipk' => 'a', 'ellipe' => 'a', 'nome' => 'a', 'parameter_from_nome' => 'a',
    'jacobi_sn' => 'ab', 'jacobi_cn' => 'ab', 'jacobi_dn' => 'ab', 'jacobi_am' => 'ab',
    'jacobi_sn_complex' => 'zb', 'jacobi_cn_complex' => 'zb', 'jacobi_dn_complex' => 'zb',
    'theta1' => 'zq', 'theta2' => 'zq', 'theta3' => 'zq', 'theta4' => 'zq',
    'dedekind_eta' => 'z', 'eisenstein_e4' => 'z', 'eisenstein_e6' => 'z',
    'modular_discriminant' => 'z', 'klein_j' => 'z',
];

function call(string $f, bool $f32, float $a, float $ai, float $b, float $bi): array
{
    $shape = SHAPES[$f] ?? throw new RuntimeException("unknown fixture function {$f}");
    $method = camel($f) . ($f32 ? 'F32' : '');
    $cls = $f32 ? ComplexF32::class : Complex::class;
    $args = match ($shape) {
        'a' => [$a],
        'ab' => [$a, $b],
        'zb' => [new $cls($a, $ai), $b],
        'zq' => [new $cls($a, $ai), new $cls($b, $bi)],
        'z' => [new $cls($a, $ai)],
    };
    return parts(Elliptic::$method(...$args));
}

function rows(string $file): array
{
    $out = [];
    $header = true;
    foreach (file($file, FILE_IGNORE_NEW_LINES) as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        if ($header) {
            $header = false;
            continue;
        }
        $out[] = explode("\t", $line);
    }
    return $out;
}

function error_matches(EllipticException $e, string $expected): bool
{
    $p = explode(':', $expected, 2);
    $kind = match ($p[0]) {
        'NoValue' => ErrorKind::NoValue,
        'InvalidInput' => ErrorKind::InvalidInput,
        'Unsupported' => ErrorKind::Unsupported,
        default => throw new RuntimeException("unknown error {$expected}"),
    };
    return $e->kind === $kind && (count($p) < 2 || $p[1] === $e->field);
}

function values(string $file, bool $f32, array &$failures): int
{
    $eps = 2.0 ** ($f32 ? -23 : -52);
    $count = 0;
    foreach (rows($file) as $r) {
        $count++;
        $label = basename($file) . ': ' . implode(' ', $r);
        $err = $r[10];
        try {
            $y = call($r[0], $f32, opt($r[1]), opt($r[2]), opt($r[3]), opt($r[4]));
            if ($err !== '-') {
                $failures[] = "{$label} should fail with {$err}";
                continue;
            }
            $dist = hypot($y[0] - num($r[5]), $y[1] - opt($r[6]));
            if (!($dist <= num($r[8]) * $eps * num($r[7]))) {
                $failures[] = "{$label} got {$y[0]} {$y[1]}";
            }
        } catch (EllipticException $e) {
            if ($err === '-' || !error_matches($e, $err)) {
                $failures[] = "{$label} threw " . $e->getMessage();
            }
        }
    }
    return $count;
}

function reductions(string $file, bool $f32, array &$failures): int
{
    $eps = 2.0 ** ($f32 ? -23 : -52);
    $count = 0;
    foreach (rows($file) as $r) {
        $count++;
        $label = basename($file) . ': ' . implode(' ', $r);
        try {
            $tre = num($r[0]);
            $tim = num($r[1]);
            $x = $f32 ? Elliptic::reduceTauF32(new ComplexF32($tre, $tim)) : Elliptic::reduceTau(new Complex($tre, $tim));
            if ($r[12] !== '-') {
                $failures[] = "{$label} should fail with {$r[12]}";
                continue;
            }
            $f = Elliptic::automorphyFactor(new RiceMath\EllipticModular\Reduced(
                new Complex($x->tau->re, $x->tau->im), $x->a, $x->b, $x->c, $x->d, $x->etaRoot
            ), new Complex($tre, $tim));
            if (is_nan($f->re)) {
                $failures[] = "{$label} automorphy factor is NaN";
            }
            if (!$f32) {
                $expect = [$x->c * $tre + $x->d, $x->c * $tim];
                if (hypot($f->re - $expect[0], $f->im - $expect[1]) > 1e-9 * (1 + abs($x->c * $tre))) {
                    $failures[] = "{$label} automorphy factor {$f->re} {$f->im}";
                }
            }
            $dist = hypot($x->tau->re - num($r[2]), $x->tau->im - num($r[3]));
            if (!($dist <= num($r[10]) * $eps * num($r[9]))) {
                $failures[] = "{$label} got {$x->tau->re} {$x->tau->im}";
            }
            if ($x->a * $x->d - $x->b * $x->c !== 1) {
                $failures[] = "{$label} determinant is not 1";
            }
            if ($r[11] === '1' && ([$x->a, $x->b, $x->c, $x->d, $x->etaRoot] !== array_map('intval', array_slice($r, 4, 5)))) {
                $failures[] = "{$label} matrix differs";
            }
        } catch (EllipticException $e) {
            if ($r[12] === '-') {
                $failures[] = "{$label} threw " . $e->getMessage();
            }
        }
    }
    return $count;
}

$dir = __DIR__ . '/../../tests/fixtures';
$failures = [];
$n = values("{$dir}/values.tsv", false, $failures);
$n += values("{$dir}/values_f32.tsv", true, $failures);
$n += reductions("{$dir}/reduce.tsv", false, $failures);
$n += reductions("{$dir}/reduce_f32.tsv", true, $failures);
if ($n < 1000) {
    $failures[] = "too few rows replayed: {$n}";
}
// Functions with no replay data in the tables: smoke checks with a known value.
$noData = [];
$smoke = static function (string $name, bool $ok) use (&$noData, &$failures): void {
    $noData[] = $name;
    if (!$ok) {
        $failures[] = "smoke check failed: {$name}";
    }
};
$smoke('ellipkU', abs(Elliptic::ellipkU(new Measured(0.0, 0.0))->value - M_PI / 2) < 1e-15);
$smoke('curveDiscriminant', ($d = Elliptic::curveDiscriminant(1, 1))->lo === -496 && $d->hi === -1);
$smoke('curveIsPrime', Elliptic::curveIsPrime(7) === 1 && Elliptic::curveIsPrime(9) === 0);
$smoke('curvePointCount', Elliptic::curvePointCount(1, 1, 101) === Elliptic::curvePointCountLegendre(1, 1, 101));
$smoke('jacobiSnCnDn', abs(Elliptic::jacobiSnCnDn(0.5, 0.3)->sn - Elliptic::jacobiSn(0.5, 0.3)) < 1e-15);
if ($failures !== []) {
    fwrite(STDERR, implode("\n", array_slice($failures, 0, 20)) . "\n");
    fwrite(STDERR, 'replay FAILED: ' . count($failures) . " of {$n} rows\n");
    exit(1);
}
echo "replay ok: {$n} rows\n";
$replayed = [];
foreach (array_keys(SHAPES) as $f) {
    $replayed[camel($f)] = true;
    $replayed[camel($f) . 'F32'] = true;
}
$without = array_values(array_filter(
    get_class_methods(Elliptic::class),
    static fn (string $m): bool => !isset($replayed[$m]),
));
echo 'no replay data in the tables (reason: the fixture tables have no rows for them; not a failure; the coverage test and the smoke calls check them): '
    . implode(', ', $without) . "\n";
