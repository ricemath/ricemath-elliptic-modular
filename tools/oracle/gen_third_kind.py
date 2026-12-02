"""Generate third-kind references; numpy mirror sets bounds without Rust calls."""
import argparse
import math
import platform
import sys
from pathlib import Path

import numpy as np

sys.path.insert(0, str(Path(__file__).resolve().parent))
import oracle
from gen_fixtures import mpmath as mp
from gen_fixtures import pow2ceil, scipy
from gen_incomplete import rc, symmetric

Scalar = np.float64 | np.float32


def measured(key: str, a: list[Scalar]) -> Scalar:
    """Mirror RJ duplication and RG/Pi reductions in the numpy scalar type."""
    T = type(a[0])
    if key == "carlson_rj":
        scale = max(a)
        a = [v/scale for v in a]
        q, total, weight = T(.25), T(0), T(1)
        for _ in range(1000):
            mean = sum((v*q for v in a), start=T(0))
            d = [(mean-v)/mean for v in a]
            if max(map(abs, d)) <= np.sqrt(np.sqrt(T(np.finfo(T).eps)))*q:
                poly = [T(1), *[T(0)]*5]
                for i, delta in enumerate(d):
                    out, c = [T(0)]*6, T(1)
                    for k in range(6):
                        for n in range(k, 6):
                            out[n] += poly[n-k]*c
                        c = c*delta*T(k+(1 if i == 3 else .5))/T(k+1)
                    poly = out
                tail = sum((c*T(3)/T(2*n+3) for n, c in enumerate(poly)), start=T(0))
                return (T(3)*total+weight*tail/np.sqrt(mean)/mean)/np.sqrt(scale)/scale
            x, y, z, p = np.sqrt(a)
            lam = x*y+y*z+z*x
            alpha, beta = a[3]*(x+y+z)+x*y*z, p*(a[3]+lam)
            total += weight*rc(alpha*alpha, beta*beta)
            weight *= q
            a = [(v+lam)*q for v in a]
        msg = "RJ mirror did not converge"
        raise ArithmeticError(msg)
    if key == "carlson_rg":
        x, y, z = sorted(a[:3])
        if y == 0:
            return np.sqrt(z)*T(.5)
        x, y = x/z, y/z
        if y == 0:
            return np.sqrt(z)*T(.5)
        return (symmetric([x, y, T(1)], rd=False)-(x-T(1))*(y-T(1))*symmetric(
            [x, y, T(1)], rd=True)/T(3)+np.sqrt(x)*np.sqrt(y))*T(.5)*np.sqrt(z)
    n, phi, m = a[:3] if key.endswith("incomplete") else (a[0], T(math.pi/2), a[1])
    if key == "ellippi":
        return symmetric([T(0), T(1)-m, T(1)], rd=False)+n/T(3)*measured("carlson_rj", [T(0), T(1)-m, T(1), T(1)-n])
    j = T(math.copysign(math.floor(abs(float(phi/T(math.pi)))+.5), float(phi)))
    t = phi-j*T(math.pi)
    s, c = T(np.sin(t)), T(np.cos(t))
    y = (T(1)-m)+m*c*c if m > 0 else T(1)-m*s*s
    p = (T(1)-n)+n*c*c if n > 0 else T(1)-n*s*s
    local = s*symmetric([c*c, y, T(1)], rd=False)+n/T(3)*s*s*s*measured("carlson_rj", [c*c, y, T(1), p])
    return local if j == 0 else local+T(2)*j*measured("ellippi", [n, m, T(0), T(0)])


def row(key: str, raw: tuple[float, ...], T: type[Scalar]) -> str:
    """Exact float inputs, O at 60 digits, independent X, and measured k."""
    a = [T(v) for v in raw]
    args = [mp.mpf(float(v)) for v in a]
    error = None
    names = (["x", "y", "z", "p"] if key == "carlson_rj" else ["x", "y", "z"]
             if key == "carlson_rg" else ["n", "phi", "m"]
             if key.endswith("incomplete") else ["n", "m"])
    for name, v in zip(names, a, strict=False):
        if (not np.isfinite(v) or (name in "xyz" and v < 0)
                or (name == "p" and v <= 0) or (name == "n" and v >= 1)
                or (name == "m" and (v > 1 or (key == "ellippi" and v == 1)))):
            error = name
            break
    if key == "carlson_rj" and sum(v == 0 for v in a[:3]) > 1:
        error = "x"
    if key.endswith("incomplete") and a[2] == 1 and abs(a[1]) >= T(math.pi/2):
        error = "NoValue"
    prefix = [key, *[repr(float(v)) for v in a]]
    if error is not None:
        return "\t".join([*prefix, error])
    arity = 4 if key == "carlson_rj" else 2 if key == "ellippi" else 3
    funcs = {"carlson_rj": mp.elliprj, "carlson_rg": mp.elliprg,
             "ellippi": mp.ellippi, "ellippi_incomplete": mp.ellippi}
    o = funcs[key](*args[:arity])
    if abs(o) > float(np.finfo(T).max):
        return "\t".join([*prefix, "NoValue"])
    scale = abs(o)
    if key.endswith("incomplete") and a[2] < 1:
        scale += 2*abs(mp.nint(args[1]/mp.pi))*mp.ellippi(args[0], args[2])
    approx = measured(key, a)
    err = abs(mp.mpf(float(approx))-o)/(float(np.finfo(T).eps)*scale) if scale else 0
    k = max(16, pow2ceil(float(4*err)))
    if key.startswith("carlson"):
        f = scipy.special.elliprj if key.endswith("rj") else scipy.special.elliprg
        cross = f(*[float(v) for v in a[:arity]])
    else:
        n, phi, m = args[:3] if arity == 3 else (args[0], mp.pi/2, args[1])
        j = mp.nint(phi/mp.pi)
        cross = mp.mpf(0)
        for end, weight in ((phi-j*mp.pi, 1), (mp.pi/2, 2*j)):
            if weight != 0:
                cross += weight*mp.quad(
                    lambda t: 1/((1-n*mp.sin(t)**2)*mp.sqrt(1-m*mp.sin(t)**2)), [0, end])
        cross = mp.mpf(float(cross))
    if abs(mp.mpf(float(cross))-o) > mp.mpf("1e-9")*scale:
        msg = f"independent reference disagreement: {key} {raw} O={o} X={cross}"
        raise ArithmeticError(msg)
    return "\t".join([*prefix, "ok", mp.nstr(o, 25), mp.nstr(scale, 25), str(k),
                      repr(float(cross))])


def main() -> None:
    """Write the two generated files with version and tolerance metadata."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    date = parser.parse_args().date
    oracle.setup(60)
    for T, suffix in ((np.float64, ""), (np.float32, "_f32")):
        lines = [(f"# gen_third_kind.py v1; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; "
                  f"scipy {scipy.__version__}; {date}; 60 digits"),
                 ("# function a b c d error o scale k x; bound=k*eps*scale; "
                 "k=power of two >=max(16,4*mirror error units); "
                 "scale=abs(o)+2abs(j)Pi for reduced phi")]
        for key in ["carlson_rj", "carlson_rg", "ellippi", "ellippi_incomplete"]:
            limit = 300 if T is np.float64 else 30
            if key.startswith("carlson"):
                upper = limit*2//3 if key == "carlson_rj" else limit
                points = [(10.**e, 10.**e, 10.**e, 10.**e) for e in (-limit, -3, 0, 3, upper)]+[
                    (0, 1, 2, .5), (1, 0, 2, 2), (1e-6, 1, 1e6, .01), (1, 2, 3, 1e-6),
                    (2, 3, 1, 100), (1, 2, 3, .5), (3, 2, 1, 10), (0, 0, 4, 1), (0, 0, 0, 1),
                    (1, 2, 3, 0), (-1, 2, 3, 1),
                    (1, math.inf, 3, 1), (1, 2, 3, math.nan), (1, 2, 3, 1e-10),
                    (0, 1e-10, 1e10, 1)]
            else:
                points = [(n, p, m, 0) if key.endswith("incomplete") else (n, m, 0, 0)
                    for n, p, m in ((-2, .2, -2), (0, 0, 0), (.5, 1.2, .5), (.99, 1.7, .99),
                        (.9999, 10, .9999), (-100, -3, .5), (.5, -1.2, -100), (.5, math.pi/2, .5),
                        (.5, .001, 0), (0, 7, .99), (-.5, .3, 1-2**-20), (.9, .3, 1),
                        (1, .2, .5), (.5, .2, 2), (math.nan, .2, .5), (.5, math.inf, .5),
                        (.9, 2, 1), (.5, .3, math.inf))]
            lines.extend(row(key, raw, T) for raw in points)
        path = Path(__file__).resolve().parents[2]/"tests"/"data"/f"third_kind{suffix}.tsv"
        path.write_text("\n".join(lines)+"\n", encoding="utf-8")


if __name__ == "__main__":
    main()
