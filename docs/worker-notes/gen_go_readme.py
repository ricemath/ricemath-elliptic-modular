"""Build go/README.md. Plain words come from docs/pages/functions.md; example output comes from running Go."""

import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(sys.argv[1])
BASE = "https://github.com/ricemath/ricemath-elliptic-modular/blob/main/"
sys.path.insert(0, str(ROOT / "tools"))
import check_pages  # noqa: E402

PW = {}
text = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
for name, (words, _) in check_pages.sections(text).items():
    PW[name] = words

M = ("m", "T", "none", "the parameter m = k²", "finite, 0 to 1")
MANY = ("m", "T", "none", "the parameter m = k²", "finite; any real value")
U = ("u", "T", "none", "the argument", "finite")
Z = ("z", "Complex[T]", "none", "the point", "both parts finite")
ZR = ("z", "Complex[T]", "radians", "the point", "both parts finite")
Q = ("q", "Complex[T]", "none", "the nome", "size below 1; size 0.6 or less for a result")
TAU = ("tau", "Complex[T]", "none", "the point in the upper half plane", "both parts finite; imaginary part above 0")
PHI = ("phi", "T", "radians", "the amplitude", "finite")
INV = "`*InvalidInputError`"
NOV = "`*NoValueError`"
NOC = "`*NoConvergenceError`"
UNS = "`*UnsupportedError`"
E_M01 = [(INV, "`m` is not finite or is outside 0 to 1, or `u` is not finite (`m` is checked first)", "Give `m` from 0 to 1 and a finite `u`."),
         (NOC, "the Landen iteration does not settle in 30 steps", "Change the input a little. Report the input if this stays.")]
E_TAU = [(INV, "a part of `tau` is not finite, or its imaginary part is 0 or less", "Give a finite `tau` with imaginary part above 0."),
         (UNS, "`tau` is so far from the origin that a whole-number step does not fit in the type", "Move `tau` nearer to the origin, or use `float64`."),
         (NOC, "the reduction or the series does not settle", "Change `tau` a little. Report the input if this stays."),
         (NOV, "the result is not a finite number of the type", "Use `float64`, or a `tau` with a larger imaginary part.")]
E_CMPLX = [(INV, "a part of `z` is not finite, or `m` is not finite or is outside 0 to 1", "Give a finite `z` and `m` from 0 to 1."),
           (NOV, "`z` is at a pole, or the result is not a finite number of the type", "Move `z` away from the pole."),
           (NOC, "an iteration does not settle", "Change the input a little. Report the input if this stays.")]
E_THETA = [(INV, "`q` has size 1 or more, or a part of `q` or `z` is not finite", "Give a finite `z` and a `q` with size below 1."),
           (UNS, "the size of `q` is more than 0.6", "Use a `q` with size 0.6 or less, or call `ThetaTau`."),
           (NOC, "the series does not settle in 200 terms", "Use a `q` of smaller size."),
           (NOV, "the result is not a finite number of the type", "Use `float64`.")]
E_INT = [(INV, "an input is not finite or is outside its limits", "Give inputs inside the limits of the table."),
         (NOV, "the value is infinite (for example at `m` = 1) or the result overflows", "Move the input away from the singular point."),
         (NOC, "the iteration does not settle", "Change the input a little. Report the input if this stays.")]
E_WEI = [(INV, "`z` is not finite, or `tau` is not valid", "Give a finite `z` and a `tau` with imaginary part above 0."),
         (UNS, "`tau` is too far from the origin, or a theta step is not supported", "Move `tau` nearer to the origin."),
         (NOC, "the reduction or a series does not settle", "Change the input a little."),
         (NOV, "`z` is at a pole of the function, or the result overflows", "Move `z` away from the lattice points.")]

C = "ellipticmodular."
# kind: r real, r3 three reals, c complex, c3 three complex, red Reduced, th4 four complex
# (go name, plain-words key or None, call, own plain words, inputs, result, errors, kind, pre, args, method)
F = []


def add(go, key, call, plain, inputs, result, errs, kind, pre, args, method):
    F.append((go, key, call, plain, inputs, result, errs, kind, pre, args, method))


TQ = ["tau := ellipticmodular.NewComplex(0.25, 1.1)"]
ZQ = ["z := ellipticmodular.NewComplex(0.3, 0.1)", "q := ellipticmodular.NewComplex(0.2, 0.1)"]
add("Ellipk", "ellipk", "func Ellipk[T Float](m T) (T, error)", None, [("m", "T", "none", "the parameter m = k²", "finite; not more than 1")],
    "`T`, no unit: K(m). It is greater than 0, and it is π/2 when `m` is 0.", [(INV, "`m` is not finite or is more than 1", "Give a finite `m` of 1 or less."), (NOV, "`m` is 1, where the value is infinite", "Give `m` below 1."), (NOC, "the AGM does not settle in 40 steps", "Change `m` a little.")],
    "r", [], "0.5", "It uses the arithmetic-geometric mean (AGM): two numbers are averaged again and again until they are equal.")
add("Ellipe", "ellipe", "func Ellipe[T Float](m T) (T, error)", None, [("m", "T", "none", "the parameter m = k²", "finite; not more than 1")],
    "`T`, no unit: E(m). It is π/2 when `m` is 0 and 1 when `m` is 1.", [(INV, "`m` is not finite or is more than 1", "Give a finite `m` of 1 or less."), (NOV, "the result overflows", "Use `float64`."), (NOC, "the AGM does not settle in 40 steps", "Change `m` a little.")],
    "r", [], "0.5", "It uses the arithmetic-geometric mean (AGM) with a running sum.")
add("Nome", "nome", "func Nome[T Float](m T) (T, error)", None, [M], "`T`, no unit: the nome `q`, from 0 to 1. The ends 0 and 1 give 0 and 1.",
    [(INV, "`m` is not a number from 0 to 1", "Give `m` from 0 to 1.")], "r", [], "0.5", "It uses a fast series for `m` up to one half, and the complementary parameter above that.")
add("ParameterFromNome", "parameterfromnome", "func ParameterFromNome[T Float](q T) (T, error)", None, [("q", "T", "none", "the nome", "finite, 0 to 1")],
    "`T`, no unit: the parameter `m`, from 0 to 1.", [(INV, "`q` is not a number from 0 to 1", "Give `q` from 0 to 1."), (NOC, "the iteration does not settle", "Change `q` a little.")],
    "r", [], "0.1", "It uses a ratio of theta series, and then a few Newton steps (a repeated guess that gets better each time).")
add("JacobiSnCnDn", "jacobisncndn", "func JacobiSnCnDn[T Float](u, m T) (sn, cn, dn T, err error)", None, [U, M], "Three `T` values, no unit: `sn`, `cn` and `dn`.", E_M01,
    "r3", [], "0.5, 0.5", "It uses the descending Landen transformation: a chain of steps that makes the problem smaller each time.")
for nm, lo, rng, meth in (("Sn", "sn", "from -1 to 1", ""), ("Cn", "cn", "from -1 to 1", ""), ("Dn", "dn", "not less than the square root of 1 - `m`", "")):
    add("Jacobi" + nm, "jacobi" + lo, f"func Jacobi{nm}[T Float](u, m T) (T, error)", None, [U, M], f"`T`, no unit: {lo}(u|m), a real number {rng}.", E_M01,
        "r", [], "0.5, 0.5", "It uses the descending Landen transformation.")
add("JacobiAm", "jacobiam", "func JacobiAm[T Float](u, m T) (T, error)", None, [U, M], "`T`, in radians: the amplitude am(u|m).", E_M01, "r", [], "0.5, 0.5",
    "It uses the descending Landen transformation and builds the angle from its steps.")
add("JacobiSnCnDnComplex", "jacobisncndncomplex", "func JacobiSnCnDnComplex[T Float](z Complex[T], m T) (sn, cn, dn Complex[T], err error)", None, [Z, M],
    "Three `Complex[T]` values, no unit: `sn`, `cn` and `dn`.", E_CMPLX, "c3", ["z := ellipticmodular.NewComplex(0.3, 0.2)"], "z, 0.5",
    "It splits the input in two parts and joins the real Jacobi values with an addition formula.")
for nm in ("Sn", "Cn", "Dn"):
    add(f"Jacobi{nm}Complex", f"jacobi{nm.lower()}complex", f"func Jacobi{nm}Complex[T Float](z Complex[T], m T) (Complex[T], error)", None, [Z, M],
        f"`Complex[T]`, no unit: {nm.lower()}(z|m).", E_CMPLX, "c", ["z := ellipticmodular.NewComplex(0.3, 0.2)"], "z, 0.5", f"It takes {nm.lower()} from the joined complex values.")
for i in (1, 2, 3, 4):
    add(f"Theta{i}", f"theta{i}", f"func Theta{i}[T Float](z, q Complex[T]) (Complex[T], error)", None, [ZR, Q], f"`Complex[T]`, no unit: theta {i} at `z` and `q`.", E_THETA, "c", ZQ, "z, q",
        "It adds the terms of its series until the next term is too small to matter.")
add("DedekindEta", "dedekindeta", "func DedekindEta[T Float](tau Complex[T]) (Complex[T], error)", None, [TAU], "`Complex[T]`, no unit: eta(tau).", E_TAU, "c", TQ, "tau",
    "It moves `tau` to the fundamental domain, sums a product, and puts back the root of unity.")
for k, w in ((4, "sums the q-series"), (6, "sums the q-series")):
    add(f"EisensteinE{k}", f"eisensteine{k}", f"func EisensteinE{k}[T Float](tau Complex[T]) (Complex[T], error)", None, [TAU], f"`Complex[T]`, no unit: E{k}(tau).", E_TAU, "c", TQ, "tau",
        "It moves `tau` to the fundamental domain and sums the q-series.")
add("ModularDiscriminant", "modulardiscriminant", "func ModularDiscriminant[T Float](tau Complex[T]) (Complex[T], error)", None, [TAU], "`Complex[T]`, no unit: the discriminant at `tau`.", E_TAU, "c", TQ, "tau",
    "It moves `tau` to the fundamental domain and uses the q-product.")
add("KleinJ", "kleinj", "func KleinJ[T Float](tau Complex[T]) (Complex[T], error)", None, [TAU], "`Complex[T]`, no unit: j(tau). It is 1728 at `tau` = i.", E_TAU, "c",
    ["tau := ellipticmodular.NewComplex(0.0, 1.0)"], "tau", "It joins E4 and the discriminant in the ratio E4 cubed over the discriminant.")
add("ReduceTau", "reducetau", "func ReduceTau[T Float](tau Complex[T]) (Reduced[T], error)", None, [TAU],
    "A `Reduced[T]` value with these fields: `Tau` (`Complex[T]`, the new point), `A`, `B`, `C`, `D` (`int64`, the whole numbers of the matrix) and `EtaRoot` (`uint8`, from 0 to 23).",
    [E_TAU[0], E_TAU[1], (NOC, "the reduction needs more than 1000 steps", "Change `tau` a little."), (NOV, "the reduced point is not finite", "Use `float64`.")], "red", ["tau := ellipticmodular.NewComplex(2.3, 0.6)"], "tau",
    "It shifts and inverts `tau` step by step until it lies in the fundamental domain.")

# Functions that only the Go package (and not the Rust root) has: own plain words.
ra = "Change the input a little."
add("EllipeIncomplete", None, "func EllipeIncomplete[T Float](phi, m T) (T, error)", "Gives the arc length of an ellipse up to the angle `phi`. You need it when you want part of the curve and not the whole curve.",
    [PHI, ("m", "T", "none", "the parameter m = k²", "finite; not more than 1")], "`T`, no unit: E(phi|m).", E_INT, "r", [], "0.5, 0.5", "It evaluates the integral E(phi|m) of sqrt(1 - m sin²t) from 0 to phi.")
add("Ellipf", None, "func Ellipf[T Float](phi, m T) (T, error)", "Gives the incomplete elliptic integral of the first kind up to the angle `phi`. You need it for a pendulum that has not yet reached the end of its swing.",
    [PHI, ("m", "T", "none", "the parameter m = k²", "finite; not more than 1")], "`T`, no unit: F(phi|m).", E_INT, "r", [], "0.5, 0.5", "It evaluates the integral F(phi|m) of 1/sqrt(1 - m sin²t) from 0 to phi.")
NN = ("n", "T", "none", "the characteristic n", "finite; below 1")
add("Ellippi", None, "func Ellippi[T Float](n, m T) (T, error)", "Gives the complete elliptic integral of the third kind. You need it when a problem has a third shape number `n` next to `m`.",
    [NN, ("m", "T", "none", "the parameter m = k²", "finite; below 1")], "`T`, no unit: Pi(n|m).", E_INT, "r", [], "0.3, 0.5", "It evaluates the integral Pi(n|m) of 1/((1 - n sin²t) sqrt(1 - m sin²t)) from 0 to π/2.")
add("EllippiIncomplete", None, "func EllippiIncomplete[T Float](n, phi, m T) (T, error)", "Gives the incomplete elliptic integral of the third kind up to the angle `phi`.",
    [NN, PHI, ("m", "T", "none", "the parameter m = k²", "finite; not more than 1")], "`T`, no unit: Pi(n;phi|m).", E_INT, "r", [], "0.3, 0.5, 0.5", "It evaluates the integral Pi(n;phi|m) from 0 to phi.")
XYZ = [(c, "T", "argument units", f"argument {c}", "finite; 0 or more") for c in "xyz"]
add("CarlsonRf", None, "func CarlsonRf[T Float](x, y, z T) (T, error)", "Gives Carlson's symmetric integral RF. Other elliptic integrals are made from it.", XYZ, "`T`, in argument units to the power -1/2: RF(x,y,z).", E_INT, "r", [], "1.0, 2.0, 3.0", "It evaluates RF = 1/2 times the integral of 1/sqrt((t+x)(t+y)(t+z)) from 0 to infinity.")
add("CarlsonRd", None, "func CarlsonRd[T Float](x, y, z T) (T, error)", "Gives Carlson's symmetric integral RD. It is the form that goes with the second kind.", [XYZ[0], XYZ[1], ("z", "T", "argument units", "argument z", "finite; above 0")], "`T`, in argument units to the power -3/2: RD(x,y,z).", E_INT, "r", [], "1.0, 2.0, 3.0", "It evaluates RD = 3/2 times the integral of 1/((t+z) sqrt((t+x)(t+y)(t+z))) from 0 to infinity.")
add("CarlsonRc", None, "func CarlsonRc[T Float](x, y T) (T, error)", "Gives Carlson's degenerate integral RC. A negative `y` gives the principal value.", [("x", "T", "argument units", "argument x", "finite; 0 or more"), ("y", "T", "argument units", "argument y", "finite; not 0")], "`T`, in argument units to the power -1/2: RC(x,y) = RF(x,y,y).", E_INT, "r", [], "1.0, 2.0", "It evaluates RC(x,y) = RF(x,y,y) by duplication steps.")
add("CarlsonRj", None, "func CarlsonRj[T Float](x, y, z, p T) (T, error)", "Gives Carlson's symmetric integral RJ. It is the form that goes with the third kind.", XYZ + [("p", "T", "argument units", "argument p", "finite; above 0")], "`T`, in argument units to the power -3/2: RJ(x,y,z,p).", E_INT, "r", [], "1.0, 2.0, 3.0, 4.0", "It evaluates RJ = 3/2 times the integral of 1/((t+p) sqrt((t+x)(t+y)(t+z))) from 0 to infinity.")
add("CarlsonRg", None, "func CarlsonRg[T Float](x, y, z T) (T, error)", "Gives Carlson's symmetric integral RG. It is the form that goes with the arc length of an ellipsoid.", XYZ, "`T`, in argument units to the power 1/2: RG(x,y,z).", E_INT, "r", [], "1.0, 2.0, 3.0", "It combines RF, RD and a square root: RG = (z RF - (x-z)(y-z) RD/3 + sqrt(xy/z))/2.")
for nm, lo in (("Sn", "sn"), ("Cn", "cn"), ("Dn", "dn")):
    add(f"Jacobi{nm}AnyM", None, f"func Jacobi{nm}AnyM[T Float](u, m T) (T, error)", f"Gives {lo}(u|m) for any real `m`, also below 0 or above 1.", [U, MANY], f"`T`, no unit: {lo}(u|m).",
        [(INV, "`m` or `u` is not finite (`m` is checked first)", "Give finite numbers."), (NOC, "the Landen iteration does not settle", ra)], "r", [], "0.5, 1.5", "It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.")
add("JacobiSnCnDnAnyM", None, "func JacobiSnCnDnAnyM[T Float](u, m T) (sn, cn, dn T, err error)", "Gives the three Jacobi values for any real `m`, in one call.", [U, MANY], "Three `T` values, no unit: `sn`, `cn` and `dn`.",
    [(INV, "`m` or `u` is not finite (`m` is checked first)", "Give finite numbers."), (NOC, "the Landen iteration does not settle", ra)], "r3", [], "0.5, 1.5", "It maps `m` outside 0 to 1 back into 0 to 1 with a standard transformation, and then it uses the Landen transformation.")
XI = ("x", "T", "none", "the value of sn, cn or dn", "finite; -1 to 1 (arcdn: from the square root of 1 - m to 1)")
for nm, lo in (("Arcsn", "sn"), ("Arccn", "cn"), ("Arcdn", "dn")):
    add(f"Jacobi{nm}", None, f"func Jacobi{nm}[T Float](x, m T) (T, error)", f"Gives the argument `u` for which {lo}(u|m) equals `x`. It is the inverse of {lo}.", [XI, M], f"`T`, no unit: the argument `u`.", E_INT, "r", [], "0.9, 0.5" if nm == "Arcdn" else "0.5, 0.5", f"It evaluates an incomplete integral of the first kind: {nm.lower()}(x|m) = F(a|m), with a the matching angle.")
add("JacobiEpsilon", None, "func JacobiEpsilon[T Float](u, m T) (T, error)", "Gives Jacobi's epsilon function: the arc-length integral up to the amplitude of `u`.", [U, M], "`T`, no unit: epsilon(u|m) = E(am(u|m)|m).", E_INT, "r", [], "0.5, 0.5", "It computes E(am(u|m)|m).")
add("JacobiZeta", None, "func JacobiZeta[T Float](u, m T) (T, error)", "Gives Jacobi's zeta function. It is epsilon(u|m) minus the straight part u E(m)/K(m).", [U, M], "`T`, no unit: zeta(u|m).", E_INT, "r", [], "0.5, 0.5", "It computes epsilon(u|m) - u E(m)/K(m).")
for i in (1, 2, 3, 4):
    add(f"Theta{i}Prime", None, f"func Theta{i}Prime[T Float](z, q Complex[T]) (Complex[T], error)", f"Gives the derivative of theta {i} with respect to `z`.", [ZR, Q], "`Complex[T]`, per radian: the derivative.", E_THETA, "c", ZQ, "z, q", "It differentiates the series of theta function " + str(i) + " term by term.")
add("ThetaTau", None, "func ThetaTau[T Float](z, tau Complex[T]) ([4]Complex[T], error)", "Gives all four theta values from `tau` in one call. It works for any `tau` in the upper half plane, also when `|q|` is above 0.6.",
    [ZR, TAU], "An array of four `Complex[T]` values, no unit: theta 1 to theta 4, with q = exp(iπτ).",
    [(INV, "`tau` is not finite or its imaginary part is 0 or less, or `z` is not finite", "Give a valid `tau` and `z`."), (UNS, "64 modular steps do not reach a small `q`", "Move `tau` nearer to the origin."), (NOC, "a series does not settle in 200 terms", ra), (NOV, "the result overflows", "Use `float64`.")],
    "th4", ["z := ellipticmodular.NewComplex(0.3, 0.1)"] + TQ, "z, tau", "It moves `tau` to the fundamental domain with modular steps, and keeps the continuous phase exp(iπτ/4).")
add("EisensteinE2", None, "func EisensteinE2[T Float](tau Complex[T]) (Complex[T], error)", "Gives the quasi-modular series E2 at `tau`. It does not stay the same under a modular step in the simple way of E4 and E6.", [TAU], "`Complex[T]`, no unit: E2(tau).", E_TAU, "c", TQ, "tau", "It moves `tau` to the fundamental domain and sums 1 - 24 times the sum of n q^n/(1 - q^n).")
for nm, lo, mth in (("G2", "g2", "(4π⁴/3) E4"), ("G3", "g3", "(8π⁶/27) E6")):
    add("Weierstrass" + nm, None, f"func Weierstrass{nm}[T Float](tau Complex[T]) (Complex[T], error)", f"Gives the Weierstrass invariant {lo} of the lattice with periods 1 and `tau`.", [TAU], f"`Complex[T]`, in inverse lattice units to the power {4 if nm == 'G2' else 6}: {lo}.", E_TAU, "c", TQ, "tau", f"It computes {lo} = {mth}.")
WZ = ("z", "Complex[T]", "lattice units", "the point", "both parts finite; not a lattice point for P, PPrime and Zeta")
for nm, lo, un in (("P", "p", "inverse squared lattice units"), ("PPrime", "p'", "inverse cubed lattice units"), ("Zeta", "zeta", "inverse lattice units"), ("Sigma", "sigma", "lattice units")):
    add("Weierstrass" + nm, None, f"func Weierstrass{nm}[T Float](z, tau Complex[T]) (Complex[T], error)", f"Gives the Weierstrass function {lo} at the point `z` for the lattice with periods 1 and `tau`.", [WZ, TAU], f"`Complex[T]`, in {un}: {lo}(z; tau).", E_WEI, "c",
        ["z := ellipticmodular.NewComplex(0.3, 0.2)"] + TQ, "z, tau", f"It computes {lo} from theta functions of the reduced lattice.")

HAS_NOTE = ""


def snippet(go, kind, pre, args):
    lines = list(pre)
    lines.append(f"{'sn, cn, dn' if kind in ('r3', 'c3') else 'v'}, err := ellipticmodular.{go}({args})")
    lines += ["if err != nil {", "\tpanic(err)", "}"]
    f = '"%.10g"'
    if kind == "r":
        lines.append('fmt.Printf("%.10g\\n", v)')
    elif kind == "r3":
        lines.append('fmt.Printf("%.10g %.10g %.10g\\n", sn, cn, dn)')
    elif kind == "c":
        lines.append('fmt.Printf("(%.10g, %.10g)\\n", v.Re, v.Im)')
    elif kind == "c3":
        lines.append('fmt.Printf("(%.10g, %.10g) (%.10g, %.10g) (%.10g, %.10g)\\n", sn.Re, sn.Im, cn.Re, cn.Im, dn.Re, dn.Im)')
    elif kind == "red":
        lines.append('fmt.Printf("(%.10g, %.10g) %d %d %d %d %d\\n", v.Tau.Re, v.Tau.Im, v.A, v.B, v.C, v.D, v.EtaRoot)')
    elif kind == "th4":
        lines += ["for _, t := range v {", '\tfmt.Printf("(%.10g, %.10g)\\n", t.Re, t.Im)', "}"]
    return "\n".join(lines)


def run_snippets(snips):
    """Run all snippets in one Go program; return one output text per snippet."""
    body = ""
    main = ""
    for i, s in enumerate(snips):
        body += f"func ex{i}() {{\n" + "\n".join("\t" + x for x in s.splitlines()) + "\n}\n\n"
        main += f'\tfmt.Println("=== {i}")\n\tex{i}()\n'
    prog = f'package main\n\nimport (\n\t"fmt"\n\n\tellipticmodular "ricemath.com/elliptic-modular"\n)\n\n{body}func main() {{\n{main}}}\n'
    with tempfile.TemporaryDirectory() as tmp:
        d = pathlib.Path(tmp)
        (d / "go.mod").write_text(f"module demo\n\ngo 1.24\n\nrequire ricemath.com/elliptic-modular v0.0.0\n\nreplace ricemath.com/elliptic-modular => {ROOT / 'go'}\n")
        (d / "main.go").write_text(prog)
        r = subprocess.run(["go", "run", "."], cwd=d, capture_output=True, text=True, env={**__import__("os").environ, "GOFLAGS": "-mod=mod", "GOTOOLCHAIN": "local"})
    if r.returncode:
        sys.exit(r.stderr)
    parts = re.split(r"=== \d+\n", r.stdout)[1:]
    return [p.rstrip("\n") for p in parts]


def table(rows):
    out = ["| Name | Type | Unit | Meaning | Limits |", "|---|---|---|---|---|"]
    out += [f"| `{n}` | `{t}` | {u} | {m} | {l} |" for n, t, u, m, l in rows]
    return "\n".join(out)


def section(go, key, call, plain, inputs, result, errs, kind, pre, args, method, out):
    words = PW[key] if key else plain
    if key:
        assert words, key
    errtxt = "\n".join(f"  - {e[0]}: {e[1]}. {e[2]}" for e in errs)
    return (f"### `{go}`\n\n- **In plain words:** {words}\n" if False else f"### `{go}`\n\n**In plain words:** {words}\n\n"
            f"- **Call:** `{call}`\n- **Inputs:**\n\n{table(inputs)}\n\n- **Result:** {result}\n- **Errors:** each error is a `{go}` error that you test with `errors.As` or `errors.Is`.\n{errtxt}\n"
            f"- **Example:**\n\n```go\n{snippet(go, kind, pre, args)}\n```\n\n```text\n{out}\n```\n\n- **Method:** {method}\n")


def block(label, rest):
    return rest


snips = [snippet(g, k, p, a) for (g, _, _, _, _, _, _, k, p, a, _) in F]
outs = run_snippets(snips)

ERR_PROG = (ROOT / "go/example_test.go").read_text()
ERRS = '''package main

import (
	"errors"
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

func main() {
	_, err := ellipticmodular.Ellipk(1.0)
	fmt.Printf("no value: %t\\n", errors.Is(err, ellipticmodular.ErrNoValue))
	var detail *ellipticmodular.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\\n", detail.Reason)
	}
	fmt.Printf("error: %v\\n", err)
}'''
ERR_OUT = "no value: true\nreason: K(1) is infinite\nerror: no value: K(1) is infinite"

index = ["| Function | Use |", "|---|---|"]
for (g, key, _, plain, *_rest) in F:
    first = (PW[key] if key else plain).split(". ")[0].rstrip(".") + "."
    index.append(f"| [`{g}`](#{g.lower()}) | {first} |")
index_text = "\n".join(index)

sections_text = "\n".join(section(*f, outs[i]) for i, f in enumerate(F))

page = f"""# ellipticmodular, for Go

{check_pages.LANGUAGES}

This library calculates a group of special math functions. They are called elliptic functions, theta functions and modular functions.
An engineer or a scientist uses them when a plain sine or cosine is not enough.
One example is a pendulum that swings far. Its time for one swing needs an elliptic integral.
Another example is the length of the curve of an ellipse.
You give the library a number. It gives back the value, or a clear error when the input is not valid.
The Go package `ellipticmodular` works with `float32` and `float64` numbers. It is pure Go and needs no other module.

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/elliptic-modular.svg)](https://pkg.go.dev/ricemath.com/elliptic-modular)

## Install

The Go module is not released yet. The command `go get` does not work for it today.
Build it from a checkout of this repository:

```sh
git clone https://github.com/ricemath/ricemath-elliptic-modular
cd ricemath-elliptic-modular/go
go test ./...
```

- Go 1.24 or later is needed.
- The module path is `ricemath.com/elliptic-modular`.
- The package needs no cgo. It runs on each platform that Go supports.
- Import line: `import ellipticmodular "ricemath.com/elliptic-modular"`

To use the module in your own program, add the checkout to a Go workspace (run this in the folder of your program):

```sh
go work init . ../ricemath-elliptic-modular/go
```

## Quick start

This program gets a result. `Ellipk` gives the complete elliptic integral K for the parameter `m`.

```go
package main

import (
	"fmt"

	ellipticmodular "ricemath.com/elliptic-modular"
)

func main() {{
	k, err := ellipticmodular.Ellipk(0.0)
	if err != nil {{
		panic(err)
	}}
	fmt.Printf("ellipk: %.10g\\n", k)
}}
```

```text
ellipk: 1.570796327
```

This program shows an error. The value `m` = 1 has no finite result, so the call gives an error that you can test.

```go
{ERRS}
```

```text
{ERR_OUT}
```

## Functions

Each name in the table links to its section.
The package has one set of generic functions: a call with a `float32` input gives a `float32` result, and a call with a `float64` input gives a `float64` result. Each section below shows the form for both types.

{index_text}

{sections_text}
## Errors

A function that can fail returns a value and an `error`. A good call returns a nil error. The library keeps no last-error state.

| Category | Test with `errors.Is` | Type for `errors.As` | Meaning |
|---|---|---|---|
| Invalid input | `ErrInvalidInput` | `*InvalidInputError` (fields `Name`, `Reason`) | An input is not finite or is outside its limits. |
| Unsupported | `ErrUnsupported` | `*UnsupportedError` (fields `Name`, `Reason`) | The input is valid, but it is beyond the range that the package supports. |
| No value | `ErrNoValue` | `*NoValueError` (field `Reason`) | The value is infinite, or the result is not a finite number of the type. |
| No convergence | `ErrNoConvergence` | `*NoConvergenceError` (field `Reason`) | An iteration did not settle in its step limit. |

- Use `errors.Is(err, ellipticmodular.ErrNoValue)` to find the category.
- Use `errors.As(err, &detail)` with a pointer to the error type to read `Name` and `Reason`.
- The quick start above shows both calls.

## Number types

- `Float` is the type set `~float32 | ~float64`. A generic function takes `T Float`. The type of the input sets the precision. `ellipticmodular.Ellipk(float32(0.5))` gives a `float32`. `ellipticmodular.Ellipk(0.5)` gives a `float64`.
- `Complex[T]` is a complex number with the fields `Re` and `Im`, both of type `T`. Make one with `NewComplex(re, im)`, `ComplexFromReal(re)`, `ComplexZero[T]()` or `ComplexOne[T]()`. A function with no input, such as `ComplexZero`, needs the type in square brackets: `ComplexZero[float64]()`.
- `Reduced[T]` is the result of `ReduceTau`. Its fields are `Tau`, `A`, `B`, `C`, `D` and `EtaRoot`. The method `AutomorphyFactor(tau)` gives the number `C * tau + D` for the original `tau`.
- `Version` is the version of this package, as a string.
- The parameter is `m` = k², not the modulus k. Angles are in radians.
- Theta functions of a nome use q = exp(iπτ). Modular series use q = exp(2πiτ).

## Accuracy

- Each Go result was compared with a high-precision reference value (60 digits) from a trusted math package. Go tests replay these reference rows.
- The test allows `|result - reference| <= k * eps * scale`. Here eps is `2^-52` for `float64` and `2^-23` for `float32`. Each row gives its own scale and its own k.
- The report of measured errors is shared with the Rust crate. Its value `worst` is the error divided by `eps * scale`. The largest value in the report is 18140, for `JacobiCn` in `float64`. It is not a promise of relative error.
- Go results are not bit-identical to the results of the Rust crate.
- Theta functions of a nome need `|q| <= 0.6`.

## Release notes

Newest first. This list holds what a Go user can see. The [full change log]({BASE}CHANGELOG.md) has the rest.

- Unreleased: This page lists each function in plain words, with its inputs, limits, result, errors and an example.
- Unreleased: The Go module is in this repository and in no package registry. Build it from a checkout, as the install section says.
- 0.1.1 (Rust crate 2026-12-08): The Go module holds the first Go version of all the functions: elliptic integrals, nome, Jacobi functions, theta functions, modular functions, Weierstrass functions, the `Complex` type and typed errors.

## Help

Open an issue at [the issues page](https://github.com/ricemath/ricemath-elliptic-modular/issues).
Give the call, the input, and the Go version.

## Technical notes

- Each release of this module is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version 0 makes no stability promise. See [go/CHANGELOG.md]({BASE}go/CHANGELOG.md).
- The package is a port of the Rust crate of this repository. It uses the standard library only.
- Products that feed a sum are written `T(x*y) + z` so that no processor fuses them into one operation.
- The guide for maintainers is [docs/go.md]({BASE}docs/go.md). The API reference is at https://pkg.go.dev/ricemath.com/elliptic-modular.

{check_pages.FOOTER}
"""
(ROOT / "go/README.md").write_text(page, encoding="utf-8")
print("written", len(page))
