package com.ricemath.ellipticmodular;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Callable;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;

/** Calls the methods from 4 threads and compares each result with the single thread result. */
public final class ThreadsTest {
    private static final int THREADS = 4;
    private static final int CALLS = 3000;

    private ThreadsTest() {
    }

    private static double work(int seed) {
        double m = (seed % 97) / 100.0;
        double sum = Elliptic.ellipk(m) + Elliptic.jacobiSn(0.3 + seed % 7, m);
        sum += Elliptic.theta3(new Complex(0.1, 0.2), new Complex(0.3, 0.0)).re();
        sum += Elliptic.reduceTau(new Complex(0.1 * (seed % 5), 1.0 + seed % 3)).tau().im();
        try {
            Elliptic.ellipk(2.0 + seed);
            sum += 1e9;
        } catch (EllipticException e) {
            sum += e.kind() == ErrorKind.INVALID_INPUT && e.field().equals("m") ? 0 : 1e9;
        }
        return sum;
    }

    /**
     * Runs the test.
     *
     * @param args not used
     * @throws Exception when a worker fails
     */
    public static void main(String[] args) throws Exception {
        double[] expected = new double[CALLS];
        for (int i = 0; i < CALLS; i++) {
            expected[i] = work(i);
        }
        ExecutorService pool = Executors.newFixedThreadPool(THREADS);
        List<Future<Integer>> results = new ArrayList<>();
        for (int t = 0; t < THREADS; t++) {
            final int offset = t;
            Callable<Integer> task = () -> {
                int bad = 0;
                for (int i = offset; i < CALLS; i += 1) {
                    if (work(i) != expected[i]) {
                        bad++;
                    }
                }
                return bad;
            };
            results.add(pool.submit(task));
        }
        int bad = 0;
        for (Future<Integer> f : results) {
            bad += f.get();
        }
        pool.shutdown();
        if (bad != 0) {
            System.err.println("ThreadsTest FAILED: " + bad + " differing results");
            System.exit(1);
        }
        System.out.println("ThreadsTest ok: " + THREADS + " threads");
    }
}
