package com.ricemath.ellipticmodular;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.List;

/** Calls the _propagate functions of the C library for the overloads that take Measured numbers. */
final class Propagation {
    private static final System.Logger LOG = System.getLogger("com.ricemath.ellipticmodular");

    private Propagation() {
    }

    /** One output: the function name without the prefix, the input names and the inputs. */
    static MeasuredResult one(String name, String[] names, Measured... in) {
        return run(name, names, 1, in)[0];
    }

    /** The triple sn, cn, dn. */
    static SnCnDnMeasured three(String name, String[] names, Measured... in) {
        MeasuredResult[] r = run(name, names, 3, in);
        return new SnCnDnMeasured(r[0], r[1], r[2]);
    }

    /** The lower-level call: arrays in, correlation matrix (n x n, row-major) or null. */
    static MeasuredResult[] propagate(String name, String[] names, int outputs, double[] value, double[] stdDev,
            double[] corr) {
        int n = value.length;
        try (Arena a = Arena.ofConfined()) {
            MemorySegment v = a.allocateFrom(ValueLayout.JAVA_DOUBLE, value);
            MemorySegment s = a.allocateFrom(ValueLayout.JAVA_DOUBLE, stdDev);
            MemorySegment c = corr == null ? MemorySegment.NULL : a.allocateFrom(ValueLayout.JAVA_DOUBLE, corr);
            MemorySegment ov = a.allocate(8L * outputs, 8);
            MemorySegment os = a.allocate(8L * outputs, 8);
            MemorySegment note = a.allocate(4L * outputs, 4);
            MemorySegment grad = a.allocate(8L * outputs * n, 8);
            Native.propagate(a, "rm_elliptic_" + name + "_propagate", v, s, c, ov, os, note, grad);
            MeasuredResult[] out = new MeasuredResult[outputs];
            List<String> all = new ArrayList<>();
            for (int k = 0; k < outputs; k++) {
                int code = note.getAtIndex(ValueLayout.JAVA_INT, k);
                double[] g = new double[n];
                for (int i = 0; i < n; i++) {
                    g[i] = grad.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) k * n + i);
                }
                List<String> w = new ArrayList<>();
                String reason = null;
                int kind = code & 255;
                int pos = (code >>> 8) - 1;
                String who = pos >= 0 && pos < names.length ? names[pos] : "an input";
                if (kind == 1) {
                    w.add("near_limit: " + who + " is within 2 standard deviations of its limit");
                } else if (kind == 2) {
                    String text = Native.noteText(code);
                    reason = text.isEmpty() ? "unavailable: " + who : text;
                }
                out[k] = new MeasuredResult(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                        os.getAtIndex(ValueLayout.JAVA_DOUBLE, k), g, w, reason);
                for (String text : w) {
                    if (!all.contains(text)) {
                        all.add(text);
                    }
                }
            }
            if (!all.isEmpty()) {
                LOG.log(System.Logger.Level.WARNING, "{0}: {1}", name, all);
            }
            return out;
        }
    }

    private static MeasuredResult[] run(String name, String[] names, int outputs, Measured[] in) {
        double[] v = new double[in.length];
        double[] s = new double[in.length];
        for (int i = 0; i < in.length; i++) {
            v[i] = in[i].value();
            s[i] = in[i].stdDev();
        }
        return propagate(name, names, outputs, v, s, null);
    }
}
