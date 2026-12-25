"""Write docs/uncertainty-scope.md: every public function, its decision, limits and seams.

Run: python3 tools/oracle/gen_uncertainty_scope.py  (needs mpmath; the gate does not run it).
The function list comes from the `sig` lines of tests/data/plain_api.txt, so a new function
without a decision stops the generator. Steps and slopes are mpmath values (working precision
80 digits; route O: only the public mpmath functions, no code of the crate).
"""

import re
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

from mpmath import mp, mpf, workdps

ROOT = Path(__file__).resolve().parents[2]
with workdps(80):
    SIGMA = mpf("1e-3")  # typical std_dev of an output value
    H = mpf("1e-20")  # one-sided step of the slopes
    RULE = SIGMA / 100  # corner when |step| <= 1 % of std_dev
    HALF = mpf(1) / 2
    E1 = mpf(1) - mpf("1e-40")  # m just below 1: the value limit
Num = Any  # mpmath mpf values (the library has no type stubs)
Fn = Callable[[Num], Num]
Row = tuple[str, str, Num, Num, Num, str]


def slope_left(f: Fn, s: Num) -> Num:
    """Return the slope of `f` on the left of `s`."""
    return (f(s) - f(s - H)) / H


def slope_right(f: Fn, s: Num) -> Num:
    """Return the slope of `f` on the right of `s`."""
    return (f(s + H) - f(s)) / H


def nome_series(m: Num) -> Num:
    """Return the branch of `nome` for m <= 1/2, as written in src/nome.rs (series in lambda)."""
    kp = mp.sqrt(1 - m)
    r = mp.sqrt(kp)
    lam = m / (2 * (1 + kp) * (1 + r) ** 2)
    l4 = lam**4
    return lam * (1 + l4 * (2 + l4 * (15 + l4 * (150 + l4 * 1707))))


def jac(kind: str, u: Num) -> Fn:
    """Return `m -> sn, cn, dn or am of (u, m)`."""
    if kind == "am":
        return lambda m: mp.asin(mp.ellipfun("sn", u, m=m))
    return lambda m: mp.re(mp.ellipfun(kind, u, m=m))


def seam(fn: str, where: str, left: Fn, right: Fn, s: Num) -> Row:
    """Return one seam row: the step is right(s) - left(s)."""
    step = right(s) - left(s)
    kind = "corner" if abs(step) <= RULE else "jump"
    return (fn, where, step, slope_left(left, s), slope_right(right, s), kind)


def rows() -> list[Row]:
    """Return every seam row."""
    out = [
        seam(
            "nome",
            "m = 1/2: series in lambda below, AGM above",
            nome_series,
            lambda m: mp.qfrom(m=m),
            HALF,
        ),
        seam(
            "parameter_from_nome",
            "q = 0.9: theta series below, exact 1 from 0.9",
            lambda q: mp.mfrom(q=q),
            lambda _q: mpf(1),
            mpf("0.9"),
        ),
    ]
    closed = {
        "sn": ("tanh(u)", mp.tanh),
        "cn": ("sech(u)", lambda u: 1 / mp.cosh(u)),
        "dn": ("sech(u)", lambda u: 1 / mp.cosh(u)),
        "am": ("atan(sinh(u))", lambda u: mp.atan(mp.sinh(u))),
    }
    for u in (HALF, mpf(2)):
        for kind, (text, g) in closed.items():
            out.append(
                seam(
                    f"jacobi_{kind}",
                    f"m = 1 at u = {u}: {text} at m = 1",
                    jac(kind, u),
                    lambda _m, u=u, g=g: g(u),
                    E1,
                )
            )
    phi0 = mp.pi / 2
    out += [
        seam(
            "ellipf",
            "phi = pi/2 + k pi (m = 1/2): reduction j changes",
            lambda p: mp.ellipf(p, HALF),
            lambda p: mp.ellipf(p, HALF),
            phi0,
        ),
        seam(
            "ellipe_incomplete",
            "phi = pi/2 + k pi (m = 1/2): reduction j changes",
            lambda p: mp.ellipe(p, HALF),
            lambda p: mp.ellipe(p, HALF),
            phi0,
        ),
        seam(
            "ellipf",
            "m = 0 (phi = 1): shortcut returns phi, m-slope 0",
            lambda m: mp.ellipf(1, m),
            lambda _m: mpf(1),
            H,
        ),
        seam(
            "ellipe_incomplete",
            "m = 0 (phi = 1): shortcut returns phi, m-slope 0",
            lambda m: mp.ellipe(1, m),
            lambda _m: mpf(1),
            H,
        ),
        seam(
            "carlson_rc",
            "y = 0 (x = 1): principal value below, series above (distance 1e-10)",
            lambda y: mp.elliprc(1, y - 2 * mpf("1e-10")),
            lambda y: mp.elliprc(1, y),
            mpf("1e-10"),
        ),
    ]
    # Same exact identity on both sides (imaginary and reciprocal modulus): the step is 0.
    for kind in ("sn", "cn", "dn"):
        f = jac(kind, mpf("0.7"))
        for point in (mpf(0), mpf(1)):
            out.append(
                (
                    f"jacobi_{kind}_any_m",
                    f"m = {point} (u = 0.7): transformation changes",
                    mpf(0),
                    slope_left(f, point - H),
                    slope_right(f, point + H),
                    "corner",
                )
            )
    return out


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


def fmt(x: Num) -> str:
    """Return `x` with 6 digits."""
    x = mpf(x)
    return "0" if x == 0 else str(mp.nstr(x, 6))


def functions() -> list[tuple[str, str]]:
    """Return (name, signature line) of each public function of the pinned data."""
    out = []
    for line in (ROOT / "tests/data/plain_api.txt").read_text().splitlines():
        m = re.match(r"sig \S+ pub fn (\w+)(<.*)?\((.*)\) ->", line)
        if m:
            out.append((m.group(1), line))
    return out


def decide(name: str, line: str) -> tuple[str, str]:
    """Return the decision and the reason for one function."""
    if "Complex<" in line:
        return (
            "no",
            "takes a Complex number (outside the scope of this library: real inputs only)",
        )
    if name in LIMITS:
        return "yes", ""
    if "&[" in line or "&mut" in line or "fn(" in line:
        return "no", "takes an array or a callback"
    message = f"function {name} has no decision: add it to LIMITS or classify it"
    raise SystemExit(message)


INTRO = [
    "# Uncertain numbers: scope, limits and seams",
    "",
    "Generated by `python3 tools/oracle/gen_uncertainty_scope.py`; do not edit by hand.",
    "",
    "A number with an uncertainty is a value and a standard deviation (`std_dev`). This page says",
    "which functions of this library take one, where the formula changes (a seam) and what a seam",
    "does to the `std_dev`. A caller who passes no uncertainty sees no change",
    "(`tests/plain_api_unchanged.rs`).",
    "",
    "## Rule",
    "",
    "- **In scope:** a function that takes real numbers (`f64` or `f32`) and returns a number or a",
    "  small record of numbers.",
    "- **Not in scope:** a function that takes a Complex number (this library: real inputs only),",
    "  exact and integer functions, functions that take arrays or callbacks, batch and SIMD",
    "  functions, and helpers. This library has no exact, array, callback, batch or SIMD function",
    "  and no public helper: the only reason in the table is Complex.",
    "- **Seam:** a place where the formula, a table row, a clamp or a regime changes.",
    "- **Result of a seam:** *corner* when the step of the value is at most 1 % of the `std_dev`",
    f"  that the caller can expect, else *jump*. For a typical `std_dev` of {fmt(SIGMA)} of the",
    f"  output the limit is {fmt(RULE)}.",
    "- The step and both slopes are mpmath values (working precision 80 digits; one-sided",
    "  differences with a step of 1e-20 of the variable). Slopes are with respect to the variable",
    "  named in the seam.",
]
NOTES = [
    "Notes:",
    "",
    "- The step is the difference of the two branches at the seam. Where a branch is a closed form",
    "  at the exact edge (`m = 1`, `m = 0`, `q = 0.9`), the seam is evaluated at 1e-40 or 1e-20",
    "  from the edge.",
    "- A closed form at `m = 1` or `m = 0` does not depend on `m`: its slope in `m` is 0,",
    "  while the slope of the exact function on the other side is not. Only a call at that",
    "  exact `m` sees it, and only a method that takes the slope from the branch is wrong there.",
    "- `carlson_rc` at `y = 0`: the value is continuous (it tends to pi/2 for `x = 1`), but both",
    "  slopes grow like `1/sqrt(|y|)` with opposite signs (a cusp). The slopes in the table are at",
    "  a distance of 1e-10.",
    "- `parameter_from_nome` at `q = 0.9`: the exact function is `1 - 3.3e-40` there, so the clamp",
    "  is far below any `std_dev` a caller can expect.",
]
DERIVED = (
    "The functions `ellipe_incomplete`, `ellippi_incomplete`, `jacobi_epsilon`, `jacobi_zeta`, "
    "`jacobi_arcsn`, `jacobi_arccn`, `jacobi_arcdn` and the `carlson_*` functions reach their "
    "seams through `ellipf`, `ellipe`, `ellipk` and `jacobi_am`: the seams of those functions "
    "apply to them with the same location in their own arguments."
)


def main() -> None:
    """Write the page."""
    lines = [
        *INTRO,
        "",
        "## Functions",
        "",
        "| Function | In scope | Input limits / reason |",
        "| --- | --- | --- |",
    ]
    seen = []
    for name, line in functions():
        if name not in seen:
            seen.append(name)
            decision, why = decide(name, line)
            lines.append(f"| `{name}` | {decision} | {why or LIMITS[name]} |")
    table = rows()
    lines += [
        "",
        "## Seams of the functions in scope",
        "",
        "| Function | Seam | Step | Slope left | Slope right | Result |",
        "| --- | --- | --- | --- | --- | --- |",
    ]
    lines += [
        f"| `{r[0]}` | {r[1]} | {fmt(r[2])} | {fmt(r[3])} | {fmt(r[4])} | {r[5]} |"
        for r in table
    ]
    covered = {r[0] for r in table}
    lines += [
        "",
        *NOTES,
        "",
        "## Edges of the domain and functions without an inner seam",
        "",
        "An edge is an end of the input limits: the call fails there or the value is not",
        "finite, so no `std_dev` crosses it.",
        "",
        "| Function | Inner seam | Edge |",
        "| --- | --- | --- |",
    ]
    lines += [
        f"| `{n}` | {'yes (table above)' if n in covered else 'none'} | "
        f"{POLES.get(n, 'see the input limits')} |"
        for n in sorted(seen)
        if n in LIMITS
    ]
    lines += ["", DERIVED, ""]
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(lines))
    sys.stdout.write(f"{len(seen)} functions, {len(table)} seam rows\n")


if __name__ == "__main__":
    with workdps(80):
        main()
