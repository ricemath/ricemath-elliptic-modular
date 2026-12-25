"""Write docs/uncertainty-scope.md: every public function, its decision, limits and seams.

Run: python3 tools/oracle/gen_uncertainty_scope.py  (needs mpmath; the gate does not run it).
The function list comes from the `sig` lines of tests/data/plain_api.txt, so a new function
without a decision stops the generator. Steps and slopes are mpmath values at 50 digits
(route O: only the public mpmath functions, no code of the crate).
"""

import re
import sys
from pathlib import Path

import mpmath
from mpmath import mp, mpf

mp.dps = 80
ROOT = Path(__file__).resolve().parents[2]
SIGMA = mpf("1e-3")  # typical std_dev of an output value
H = mpf("1e-20")  # one-sided step of the slopes
RULE = SIGMA / 100  # corner when |step| <= 1 % of std_dev


def slope_left(f, s):
    return (f(s) - f(s - H)) / H


def slope_right(f, s):
    return (f(s + H) - f(s)) / H


def nome_series(m):
    """The branch of `nome` for m <= 1/2, as written in src/nome.rs (series in lambda)."""
    kp = mp.sqrt(1 - m)
    r = mp.sqrt(kp)
    lam = m / (2 * (1 + kp) * (1 + r) ** 2)
    l4 = lam**4
    return lam * (1 + l4 * (2 + l4 * (15 + l4 * (150 + l4 * 1707))))


def sn_(u, m):
    return mp.ellipfun("sn", u, m=m)


def cn_(u, m):
    return mp.ellipfun("cn", u, m=m)


def dn_(u, m):
    return mp.ellipfun("dn", u, m=m)


def am_(u, m):
    return mp.asin(sn_(u, m)) if abs(u) < mp.ellipk(m) else mp.nan


def real(x):
    return mp.re(x)


def seam_row(fn, where, left, right, s, note=""):
    """left, right: callables of the seam variable; the step is right(s) - left(s)."""
    step = right(s) - left(s)
    kind = "corner" if abs(step) <= RULE else "jump"
    return (fn, where, step, slope_left(left, s) if left else 0, slope_right(right, s) if right else 0, kind, note)


E1 = mpf(1) - mpf("1e-40")  # m just below 1: the value limit
ROWS = []


def add(*a, **k):
    ROWS.append(seam_row(*a, **k))


# nome: formula changes at m = 1/2.
add("nome", "m = 1/2: series in lambda below, AGM above", nome_series, lambda m: mp.qfrom(m=m), mpf(1) / 2)
# parameter_from_nome: clamp at q = 0.9.
add("parameter_from_nome", "q = 0.9: theta series below, exact 1 from 0.9", lambda q: mp.mfrom(q=q), lambda q: mpf(1), mpf("0.9"))
# Jacobi at m = 1: closed form (tanh, sech, atan sinh) against the Landen loop; the m-slope of the closed form is 0.
for u in (mpf("0.5"), mpf(2)):
    add("jacobi_sn", f"m = 1 at u = {u}: tanh(u) at m = 1", lambda m, u=u: sn_(u, m), lambda m, u=u: mp.tanh(u), E1)
    add("jacobi_cn", f"m = 1 at u = {u}: sech(u) at m = 1", lambda m, u=u: cn_(u, m), lambda m, u=u: 1 / mp.cosh(u), E1)
    add("jacobi_dn", f"m = 1 at u = {u}: sech(u) at m = 1", lambda m, u=u: dn_(u, m), lambda m, u=u: 1 / mp.cosh(u), E1)
    add("jacobi_am", f"m = 1 at u = {u}: atan(sinh(u)) at m = 1", lambda m, u=u: am_(u, m), lambda m, u=u: mp.atan(mp.sinh(u)), E1)
# Reductions by the period pi: F and E are analytic in phi, so the step is 0.
phi0 = mp.pi / 2
add("ellipf", "phi = pi/2 + k pi (m = 1/2): reduction j changes", lambda p: mp.ellipf(p, mpf(1) / 2), lambda p: mp.ellipf(p, mpf(1) / 2), phi0)
add("ellipe_incomplete", "phi = pi/2 + k pi (m = 1/2): reduction j changes", lambda p: mp.ellipe(p, mpf(1) / 2), lambda p: mp.ellipe(p, mpf(1) / 2), phi0)
# m = 0 shortcut (returns phi): checked at the point; the left side is the Carlson branch.
add("ellipf", "m = 0 (phi = 1): shortcut returns phi, m-slope 0", lambda m: mp.ellipf(1, m), lambda m: mpf(1), mpf(0) + H)
add("ellipe_incomplete", "m = 0 (phi = 1): shortcut returns phi, m-slope 0", lambda m: mp.ellipe(1, m), lambda m: mpf(1), mpf(0) + H)
# RC: Cauchy principal value for y < 0 against the series for y > 0.
add("carlson_rc", "y = 0 (x = 1): principal value below, series above (distance 1e-10)", lambda y: mp.elliprc(1, y - 2 * mpf("1e-10")), lambda y: mp.elliprc(1, y), mpf("1e-10"))

# Seams with the same exact identity on both sides (any_m: Jacobi imaginary and reciprocal modulus).
ANY = []
for name, f in (("sn", sn_), ("cn", cn_), ("dn", dn_)):
    for point in (mpf(0), mpf(1)):
        u = mpf("0.7")
        left, right = (lambda m, f=f, u=u: real(f(u, m)),) * 2
        step = mpf(0)
        try:
            row = (f"jacobi_{name}_any_m", f"m = {point} (u = 0.7): transformation changes", step,
                   slope_left(left, point - H), slope_right(left, point + H), "corner", "step 0: exact identity; slopes equal")
            ANY.append(row)
        except (ValueError, ZeroDivisionError):
            raise
ROWS.extend(ANY)

LIMITS = {
    "ellipk": "m finite, m <= 1; m = 1 is an error (K is infinite)",
    "ellipe": "m finite, m <= 1; E(1) = 1",
    "nome": "0 <= m <= 1; m = 0 and m = 1 return m",
    "parameter_from_nome": "0 <= q <= 1; q = 0 gives 0; q >= 0.9 gives exactly 1",
    "jacobi_sn": "u finite, 0 <= m <= 1",
    "jacobi_cn": "u finite, 0 <= m <= 1",
    "jacobi_dn": "u finite, 0 <= m <= 1",
    "jacobi_am": "u finite, 0 <= m <= 1",
    "jacobi_sn_cn_dn": "u finite, 0 <= m <= 1; result is the triple (sn, cn, dn)",
    "jacobi_epsilon": "u finite, 0 <= m <= 1",
    "jacobi_zeta": "u finite, 0 <= m <= 1; m = 1 returns epsilon",
    "jacobi_sn_any_m": "u and m finite, any real m",
    "jacobi_cn_any_m": "u and m finite, any real m",
    "jacobi_dn_any_m": "u and m finite, any real m",
    "jacobi_sn_cn_dn_any_m": "u and m finite, any real m; result is the triple",
    "jacobi_arcsn": "-1 <= x <= 1, 0 <= m <= 1",
    "jacobi_arccn": "-1 <= x <= 1, 0 <= m <= 1",
    "jacobi_arcdn": "sqrt(1-m) <= x <= 1, 0 < m <= 1",
    "carlson_rf": "x, y, z finite, >= 0, at most one zero",
    "carlson_rd": "x, y, z finite, >= 0, at most one zero, z > 0",
    "carlson_rg": "x, y, z finite, >= 0",
    "carlson_rj": "x, y, z >= 0 with at most one zero, p > 0",
    "carlson_rc": "x >= 0, y finite and nonzero (y < 0 is the principal value)",
    "ellipf": "phi finite, m finite, m <= 1; m = 1 fails when phi reaches a pole",
    "ellipe_incomplete": "phi finite, m finite, m <= 1",
    "ellippi": "n < 1 - eps/2, m < 1",
    "ellippi_incomplete": "n < 1 - eps/2, phi finite, m <= 1; m = 1 fails when phi reaches a pole",
}
POLES = {
    "ellipk": "m -> 1: logarithmic pole (edge of the domain)",
    "ellippi": "n -> 1 and m -> 1: poles (edges of the domain)",
    "ellippi_incomplete": "n -> 1 and, with phi >= pi/2, m -> 1: poles (edges of the domain)",
    "ellipf": "m -> 1 with phi >= pi/2: pole (edge of the domain)",
    "carlson_rd": "z -> 0: pole (edge of the domain)",
    "carlson_rj": "p -> 0: pole (edge of the domain)",
    "carlson_rf": "two arguments -> 0: logarithmic pole (edge of the domain)",
    "jacobi_arcsn": "x = +-1: square-root slope (edge of the domain)",
    "jacobi_arccn": "x = +-1: square-root slope (edge of the domain)",
    "jacobi_arcdn": "x = sqrt(1-m) and x = 1: square-root slope (edges of the domain)",
    "ellipe": "m = 1: slope is minus infinity (edge of the domain)",
}


def fmt(x):
    x = mpf(x)
    if x == 0:
        return "0"
    return mp.nstr(x, 6)


def functions():
    out = []
    for line in (ROOT / "tests/data/plain_api.txt").read_text().splitlines():
        m = re.match(r"sig \S+ pub fn (\w+)(<.*)?\((.*)\) ->", line)
        if m:
            out.append((m.group(1), line))
    return out


def decide(name, line):
    if "Complex<" in line:
        return "no", "takes a Complex number (outside the scope of this library: real inputs only)"
    if name in LIMITS:
        return "yes", ""
    if "&[" in line or "&mut" in line or "fn(" in line:
        return "no", "takes an array or a callback"
    raise SystemExit(f"function {name} has no decision: add it to LIMITS or classify it")


def main():
    lines = [
        "# Uncertain numbers: scope, limits and seams",
        "",
        "Generated by `python3 tools/oracle/gen_uncertainty_scope.py`; do not edit by hand.",
        "",
        "A number with an uncertainty is a value and a standard deviation (`std_dev`). This page says which",
        "functions of this library take one, where the formula changes (a seam) and what a seam does to the",
        "`std_dev`. A caller who passes no uncertainty sees no change (`tests/plain_api_unchanged.rs`).",
        "",
        "## Rule",
        "",
        "- **In scope:** a function that takes real numbers (`f64` or `f32`) and returns a number or a small record of numbers.",
        "- **Not in scope:** a function that takes a Complex number (this library: real inputs only), exact and integer functions, functions that take arrays or callbacks, batch and SIMD functions, and helpers. This library has no exact, array, callback, batch or SIMD function and no public helper: the only reason in the table is Complex.",
        "- **Seam:** a place where the formula, a table row, a clamp or a regime changes.",
        f"- **Result of a seam:** *corner* when the step of the value is at most 1 % of the `std_dev` that the caller can expect, else *jump*. For a typical `std_dev` of {fmt(SIGMA)} of the output the limit is {fmt(RULE)}.",
        "- The step and both slopes are mpmath values (working precision 80 digits, so at least 50 are right; one-sided differences with a step of 1e-20 of the variable). Slopes are with respect to the variable named in the seam.",
        "",
        "## Functions",
        "",
        "| Function | In scope | Input limits / reason |",
        "| --- | --- | --- |",
    ]
    seen = set()
    for name, line in functions():
        if name in seen:
            continue
        seen.add(name)
        d, why = decide(name, line)
        lines.append(f"| `{name}` | {d} | {why or LIMITS[name]} |")
    lines += ["", "## Seams of the functions in scope", "",
              "| Function | Seam | Step | Slope left | Slope right | Result |", "| --- | --- | --- | --- | --- | --- |"]
    covered = set()
    for fn, where, step, sl, sr, kind, note in ROWS:
        covered.add(fn)
        lines.append(f"| `{fn}` | {where} | {fmt(step)} | {fmt(sl)} | {fmt(sr)} | {kind} |")
    lines += [
        "",
        "Notes:",
        "",
        "- The step is the difference of the two branches at the seam; where a branch is a closed form at the exact edge (`m = 1`, `m = 0`, `q = 0.9`), the seam is evaluated at 1e-40 or 1e-20 from the edge.",
        "- A closed form at `m = 1` or `m = 0` does not depend on `m`: its slope in `m` is 0, while the slope of the exact function on the other side is not. Only a call at that exact `m` sees it, and only a method that takes the slope from the branch is wrong there.",
        "- `carlson_rc` at `y = 0`: the value is continuous (it tends to pi/2 for `x = 1`), but both slopes grow like `1/sqrt(|y|)` with opposite signs (a cusp). The slopes in the table are at a distance of 1e-10.",
        "- `parameter_from_nome` at `q = 0.9`: the exact function is `1 - 3.3e-40` there, so the clamp is far below any `std_dev` a caller can expect.",
        "",
    ]
    lines += ["", "## Edges of the domain and functions without an inner seam", "",
              "An edge is an end of the input limits: the call fails there or the value is not finite, so no `std_dev` crosses it. ",
              "", "| Function | Inner seam | Edge |", "| --- | --- | --- |"]
    for name in sorted(seen & set(LIMITS)):
        inner = "yes (table above)" if name in covered else "none"
        lines.append(f"| `{name}` | {inner} | {POLES.get(name, 'see the input limits')} |")
    lines += ["", "The functions `ellipe_incomplete`, `ellippi_incomplete`, `jacobi_epsilon`, `jacobi_zeta`, `jacobi_arcsn`, `jacobi_arccn`, `jacobi_arcdn` and the `carlson_*` functions reach their seams through `ellipf`, `ellipe`, `ellipk` and `jacobi_am`: the seams of those functions apply to them with the same location in their own arguments.", ""]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))
    sys.stdout.write(f"{len(seen)} functions, {len(ROWS)} seam rows\n")


if __name__ == "__main__":
    main()
