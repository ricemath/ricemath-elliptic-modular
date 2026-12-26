package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Checks the curve functions against tests/data/curve.tsv and one invalid input. */
public final class CurveTest {
    private CurveTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("CurveTest FAILED: " + what);
            System.exit(1);
        }
    }

    private static List<String[]> rows(List<String> lines, String kind) {
        List<String[]> out = new ArrayList<>();
        for (String line : lines) {
            if (line.startsWith(kind + "\t")) {
                out.add(line.split("\t"));
            }
        }
        return out;
    }

    private static boolean near(double got, double want, double tol) {
        return Math.abs(got - want) <= tol * Math.max(1.0, Math.abs(want));
    }

    /**
     * Runs the checks.
     *
     * @param args not used
     * @throws IOException when the data file cannot be read
     */
    public static void main(String[] args) throws IOException {
        List<String> lines = Files.readAllLines(Path.of(System.getProperty("ricemath.curve", "tests/data/curve.tsv")));
        int n = 0;
        for (String[] f : rows(lines, "count")) {
            long a = Long.parseLong(f[1]);
            long b = Long.parseLong(f[2]);
            long p = Long.parseLong(f[3]);
            long want = Long.parseUnsignedLong(f[4]);
            check(Elliptic.curvePointCount(a, b, p) == want, "count " + String.join(" ", f));
            check(Elliptic.curvePointCountLegendre(a, b, p) == want, "legendre " + String.join(" ", f));
            if (p >= 101) {
                check(Elliptic.curvePointCountBsgs(a, b, p) == want, "bsgs " + String.join(" ", f));
            }
            n++;
        }
        for (String[] f : rows(lines, "mul")) {
            long a = Long.parseLong(f[1]);
            long b = Long.parseLong(f[2]);
            long p = Long.parseLong(f[3]);
            CurvePoint pt = CurvePoint.of(Long.parseLong(f[4]), Long.parseLong(f[5]));
            CurvePoint got = Elliptic.curveScalarMul(a, b, p, pt, Long.parseLong(f[6]));
            check(got.x() == Long.parseLong(f[7]) && got.y() == Long.parseLong(f[8]) && !got.infinity(), "mul");
            check(Elliptic.curveIsOnCurve(a, b, p, got), "mul point on curve");
            n++;
        }
        for (String[] f : rows(lines, "angle")) {
            double got = Elliptic.satoTateAngle(Long.parseLong(f[1]), Long.parseLong(f[2]));
            check(near(got, Double.parseDouble(f[3]), 1e-14), "angle " + String.join(" ", f));
            n++;
        }
        for (String[] f : rows(lines, "euler")) {
            double got = Elliptic.eulerFactor(Long.parseLong(f[1]), Long.parseLong(f[2]), Integer.parseInt(f[3]),
                    Double.parseDouble(f[4]));
            check(near(got, Double.parseDouble(f[5]), 1e-14), "euler " + String.join(" ", f));
            n++;
        }
        for (String[] f : rows(lines, "curve")) {
            long a = Long.parseLong(f[1]);
            long b = Long.parseLong(f[2]);
            check(Elliptic.curveDiscriminant(a, b).equals(new java.math.BigInteger(f[3])), "discriminant " + f[1]);
            Fraction j = Elliptic.curveJInvariantFraction(a, b);
            check(j.num().equals(new java.math.BigInteger(f[4])) && j.den().equals(new java.math.BigInteger(f[5])),
                    "j fraction " + f[1]);
            n++;
        }
        check(Elliptic.curveIsPrime(101) && !Elliptic.curveIsPrime(100), "is prime");
        check(Elliptic.frobeniusTrace(5, 8) == -2, "trace from count");
        try {
            Elliptic.curveDiscriminant(0, 0);
            Elliptic.curvePointCount(0, 0, 7);
            check(false, "a singular curve gave no error");
        } catch (EllipticException e) {
            check(e.getMessage() != null, "error has a message");
        }
        System.out.println("CurveTest ok: " + n + " rows");
    }
}
