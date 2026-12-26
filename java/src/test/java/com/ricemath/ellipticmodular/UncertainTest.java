package com.ricemath.ellipticmodular;

import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;

/** Replays tests/data/uncertain_reference.tsv over the Measured overloads and checks the rules. */
public final class UncertainTest {
    private UncertainTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            throw new AssertionError(what);
        }
    }

    private static String camel(String c) {
        StringBuilder b = new StringBuilder();
        boolean up = false;
        for (char ch : c.toCharArray()) {
            if (ch == '_') {
                up = true;
            } else {
                b.append(up ? Character.toUpperCase(ch) : ch);
                up = false;
            }
        }
        return b.toString();
    }

    private static void replay() throws Exception {
        double[] sd = {0.002, 0.004, 0.006, 0.008};
        int rows = 0;
        for (String line : Files.readAllLines(Path.of("tests/data/uncertain_reference.tsv"))) {
            if (line.isEmpty() || line.startsWith("#")) {
                continue;
            }
            String[] c = line.split("\t", -1);
            int n = 0;
            while (n < 4 && !c[1 + n].equals("-")) {
                n++;
            }
            Object[] plain = new Object[n];
            Object[] meas = new Object[n];
            Class<?>[] dt = new Class<?>[n];
            Class<?>[] mt = new Class<?>[n];
            double want = 0;
            for (int i = 0; i < n; i++) {
                double a = Double.parseDouble(c[1 + i]);
                plain[i] = a;
                meas[i] = new Measured(a, sd[i]);
                dt[i] = double.class;
                mt[i] = Measured.class;
                double g = Double.parseDouble(c[5 + i]) * sd[i];
                want += g * g;
            }
            want = Math.sqrt(want);
            Method pm = Elliptic.class.getMethod(camel(c[0]), dt);
            Method um = Elliptic.class.getMethod(camel(c[0]), mt);
            double p = (Double) pm.invoke(null, plain);
            MeasuredResult r = (MeasuredResult) um.invoke(null, meas);
            check(Double.doubleToLongBits(p) == Double.doubleToLongBits(r.value()), "value bits " + line);
            check(Math.abs(r.stdDev() - want) <= 1e-9 * want, "std_dev " + line + " got " + r.stdDev());
            rows++;
        }
        check(rows >= 100, "rows " + rows);
    }

    private static void rules() {
        // Plain calls with double and float stay unambiguous.
        double d = Elliptic.ellipk(0.5);
        float f = Elliptic.ellipk(0.5f);
        check(d > 1.8 && f > 1.8f, "plain calls");
        // Exact inputs give std_dev 0.
        MeasuredResult e = Elliptic.jacobiSn(Measured.exact(0.7), Measured.exact(0.05));
        check(e.stdDev() == 0.0 && e.warnings().isEmpty(), "exact");
        // Near the limit m = 1: full result and a warning.
        MeasuredResult w = Elliptic.ellipe(new Measured(0.999, 0.01));
        check(w.warnings().size() == 1, "warning " + w.warnings());
        check(w.toString().contains("near_limit"), "toString shows warnings");
        // A bad std_dev names std_dev.
        for (double bad : new double[] {-1.0, Double.NaN, Double.POSITIVE_INFINITY}) {
            try {
                new Measured(1.0, bad);
                check(false, "bad std_dev accepted");
            } catch (EllipticException ex) {
                check(ex.kind() == ErrorKind.BAD_STD_DEV && ex.field().equals("std_dev"), "kind");
            }
        }
        // A nominal value outside the range is an error, as in the plain call.
        try {
            Elliptic.ellipk(Measured.exact(2.0));
            check(false, "outside accepted");
        } catch (EllipticException ex) {
            check(ex.kind() != ErrorKind.BAD_STD_DEV, "kind outside");
        }
        // The lower-level call with full correlation of u and m.
        MeasuredResult[] r = Elliptic.propagate("jacobi_sn", new double[] {0.7, 0.05}, new double[] {0.002, 0.004},
                new double[] {1, 1, 1, 1});
        MeasuredResult id = Elliptic.jacobiSn(new Measured(0.7, 0.002), new Measured(0.05, 0.004));
        double[] g = id.gradient();
        double lin = Math.abs(g[0] * 0.002 + g[1] * 0.004);
        check(Math.abs(r[0].stdDev() - lin) <= 1e-9 * lin, "correlated std_dev");
        SnCnDnMeasured t = Elliptic.jacobiSnCnDn(new Measured(0.7, 0.002), new Measured(0.05, 0.004));
        check(t.sn().value() == Elliptic.jacobiSn(0.7, 0.05), "triple");
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        replay();
        rules();
        System.out.println("UncertainTest ok");
    }
}
