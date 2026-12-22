package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;

/** Replays the value and reduction tables of tests/fixtures against the Java methods. */
public final class ReplayTest {
    private ReplayTest() {
    }

    private static double num(String s) {
        return switch (s.toLowerCase(java.util.Locale.ROOT)) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(s);
        };
    }

    private static double opt(String s) {
        return s.equals("-") ? 0.0 : num(s);
    }

    private static double[] parts(Complex z) {
        return new double[] {z.re(), z.im()};
    }

    private static double[] parts(ComplexF32 z) {
        return new double[] {z.re(), z.im()};
    }

    /** Calls the method of the table row in f64 form. */
    private static double[] call64(String f, double a, double ai, double b, double bi) {
        Complex z = new Complex(a, ai);
        Complex q = new Complex(b, bi);
        return switch (f) {
            case "ellipk" -> new double[] {Elliptic.ellipk(a), 0};
            case "ellipe" -> new double[] {Elliptic.ellipe(a), 0};
            case "nome" -> new double[] {Elliptic.nome(a), 0};
            case "parameter_from_nome" -> new double[] {Elliptic.parameterFromNome(a), 0};
            case "jacobi_sn" -> new double[] {Elliptic.jacobiSn(a, b), 0};
            case "jacobi_cn" -> new double[] {Elliptic.jacobiCn(a, b), 0};
            case "jacobi_dn" -> new double[] {Elliptic.jacobiDn(a, b), 0};
            case "jacobi_am" -> new double[] {Elliptic.jacobiAm(a, b), 0};
            case "jacobi_sn_complex" -> parts(Elliptic.jacobiSnComplex(z, b));
            case "jacobi_cn_complex" -> parts(Elliptic.jacobiCnComplex(z, b));
            case "jacobi_dn_complex" -> parts(Elliptic.jacobiDnComplex(z, b));
            case "theta1" -> parts(Elliptic.theta1(z, q));
            case "theta2" -> parts(Elliptic.theta2(z, q));
            case "theta3" -> parts(Elliptic.theta3(z, q));
            case "theta4" -> parts(Elliptic.theta4(z, q));
            case "dedekind_eta" -> parts(Elliptic.dedekindEta(z));
            case "eisenstein_e4" -> parts(Elliptic.eisensteinE4(z));
            case "eisenstein_e6" -> parts(Elliptic.eisensteinE6(z));
            case "modular_discriminant" -> parts(Elliptic.modularDiscriminant(z));
            case "klein_j" -> parts(Elliptic.kleinJ(z));
            default -> throw new IllegalStateException("unknown fixture function " + f);
        };
    }

    /** Calls the method of the table row in f32 form. */
    private static double[] call32(String f, double a, double ai, double b, double bi) {
        float fa = (float) a;
        float fb = (float) b;
        ComplexF32 z = new ComplexF32(fa, (float) ai);
        ComplexF32 q = new ComplexF32(fb, (float) bi);
        return switch (f) {
            case "ellipk" -> new double[] {Elliptic.ellipk(fa), 0};
            case "ellipe" -> new double[] {Elliptic.ellipe(fa), 0};
            case "nome" -> new double[] {Elliptic.nome(fa), 0};
            case "parameter_from_nome" -> new double[] {Elliptic.parameterFromNome(fa), 0};
            case "jacobi_sn" -> new double[] {Elliptic.jacobiSn(fa, fb), 0};
            case "jacobi_cn" -> new double[] {Elliptic.jacobiCn(fa, fb), 0};
            case "jacobi_dn" -> new double[] {Elliptic.jacobiDn(fa, fb), 0};
            case "jacobi_am" -> new double[] {Elliptic.jacobiAm(fa, fb), 0};
            case "jacobi_sn_complex" -> parts(Elliptic.jacobiSnComplex(z, fb));
            case "jacobi_cn_complex" -> parts(Elliptic.jacobiCnComplex(z, fb));
            case "jacobi_dn_complex" -> parts(Elliptic.jacobiDnComplex(z, fb));
            case "theta1" -> parts(Elliptic.theta1(z, q));
            case "theta2" -> parts(Elliptic.theta2(z, q));
            case "theta3" -> parts(Elliptic.theta3(z, q));
            case "theta4" -> parts(Elliptic.theta4(z, q));
            case "dedekind_eta" -> parts(Elliptic.dedekindEta(z));
            case "eisenstein_e4" -> parts(Elliptic.eisensteinE4(z));
            case "eisenstein_e6" -> parts(Elliptic.eisensteinE6(z));
            case "modular_discriminant" -> parts(Elliptic.modularDiscriminant(z));
            case "klein_j" -> parts(Elliptic.kleinJ(z));
            default -> throw new IllegalStateException("unknown fixture function " + f);
        };
    }

    private static boolean errorMatches(EllipticException e, String expected) {
        String[] p = expected.split(":", 2);
        ErrorKind kind = switch (p[0]) {
            case "NoValue" -> ErrorKind.NO_VALUE;
            case "InvalidInput" -> ErrorKind.INVALID_INPUT;
            case "Unsupported" -> ErrorKind.UNSUPPORTED;
            default -> throw new IllegalStateException("unknown error " + expected);
        };
        return e.kind() == kind && (p.length < 2 || p[1].equals(e.field()));
    }

    private static List<String[]> rows(Path file) throws IOException {
        List<String[]> out = new ArrayList<>();
        boolean header = true;
        for (String line : Files.readAllLines(file)) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            if (header) {
                header = false;
                continue;
            }
            out.add(line.split("\t", -1));
        }
        return out;
    }

    private static int values(Path file, boolean f32, List<String> failures) throws IOException {
        double eps = f32 ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        int count = 0;
        for (String[] r : rows(file)) {
            count++;
            String f = r[0];
            double a = opt(r[1]);
            double ai = opt(r[2]);
            double b = opt(r[3]);
            double bi = opt(r[4]);
            String err = r[10];
            String label = file.getFileName() + ": " + String.join(" ", r);
            try {
                double[] y = f32 ? call32(f, a, ai, b, bi) : call64(f, a, ai, b, bi);
                if (!err.equals("-")) {
                    failures.add(label + " should fail with " + err);
                    continue;
                }
                double dist = Math.hypot(y[0] - num(r[5]), y[1] - opt(r[6]));
                if (!(dist <= num(r[8]) * eps * num(r[7]))) {
                    failures.add(label + " got " + y[0] + " " + y[1]);
                }
            } catch (EllipticException e) {
                if (err.equals("-") || !errorMatches(e, err)) {
                    failures.add(label + " threw " + e.getMessage());
                }
            }
        }
        return count;
    }

    private static int reductions(Path file, boolean f32, List<String> failures) throws IOException {
        double eps = f32 ? Math.scalb(1.0, -23) : Math.scalb(1.0, -52);
        int count = 0;
        for (String[] r : rows(file)) {
            count++;
            String label = file.getFileName() + ": " + String.join(" ", r);
            try {
                double tre = num(r[0]);
                double tim = num(r[1]);
                long a;
                long b;
                long c;
                long d;
                int root;
                double[] t;
                if (f32) {
                    ReducedF32 x = Elliptic.reduceTau(new ComplexF32((float) tre, (float) tim));
                    t = parts(x.tau());
                    a = x.a();
                    b = x.b();
                    c = x.c();
                    d = x.d();
                    root = x.etaRoot();
                    Complex f = Elliptic.automorphyFactor(new Reduced(new Complex(t[0], t[1]), a, b, c, d, root),
                            new Complex(tre, tim));
                    if (f.re() != f.re()) {
                        failures.add(label + " automorphy factor is NaN");
                    }
                } else {
                    Reduced x = Elliptic.reduceTau(new Complex(tre, tim));
                    t = parts(x.tau());
                    a = x.a();
                    b = x.b();
                    c = x.c();
                    d = x.d();
                    root = x.etaRoot();
                    Complex f = Elliptic.automorphyFactor(x, new Complex(tre, tim));
                    Complex expect = new Complex(c * tre + d, c * tim);
                    if (Math.hypot(f.re() - expect.re(), f.im() - expect.im()) > 1e-9 * (1 + Math.abs(c * tre))) {
                        failures.add(label + " automorphy factor " + f);
                    }
                }
                if (!r[12].equals("-")) {
                    failures.add(label + " should fail with " + r[12]);
                    continue;
                }
                double dist = Math.hypot(t[0] - num(r[2]), t[1] - num(r[3]));
                if (!(dist <= num(r[10]) * eps * num(r[9]))) {
                    failures.add(label + " got " + t[0] + " " + t[1]);
                }
                if (a * d - b * c != 1) {
                    failures.add(label + " determinant is not 1");
                }
                if (r[11].equals("1") && (a != Long.parseLong(r[4]) || b != Long.parseLong(r[5])
                        || c != Long.parseLong(r[6]) || d != Long.parseLong(r[7]) || root != Integer.parseInt(r[8]))) {
                    failures.add(label + " matrix differs");
                }
            } catch (EllipticException e) {
                if (r[12].equals("-")) {
                    failures.add(label + " threw " + e.getMessage());
                }
            }
        }
        return count;
    }

    /**
     * Runs the replay.
     *
     * @param args not used
     * @throws IOException when a table cannot be read
     */
    public static void main(String[] args) throws IOException {
        Path dir = Path.of(System.getProperty("ricemath.fixtures", "tests/fixtures"));
        List<String> failures = new ArrayList<>();
        int n = values(dir.resolve("values.tsv"), false, failures);
        n += values(dir.resolve("values_f32.tsv"), true, failures);
        n += reductions(dir.resolve("reduce.tsv"), false, failures);
        n += reductions(dir.resolve("reduce_f32.tsv"), true, failures);
        if (n < 1000) {
            failures.add("too few rows replayed: " + n);
        }
        if (!failures.isEmpty()) {
            failures.stream().limit(20).forEach(System.err::println);
            System.err.println("ReplayTest FAILED: " + failures.size() + " of " + n + " rows");
            System.exit(1);
        }
        System.out.println("ReplayTest ok: " + n + " rows");
    }
}
