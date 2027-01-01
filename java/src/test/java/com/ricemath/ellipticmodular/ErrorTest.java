package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.util.List;
import java.util.Map;

/** Checks the errors of the binding and the message of a failed load. */
public final class ErrorTest {
    private ErrorTest() {
    }

    private static void check(boolean ok, String what) {
        if (!ok) {
            System.err.println("ErrorTest FAILED: " + what);
            System.exit(1);
        }
    }

    private static EllipticException expectError(Runnable call) {
        try {
            call.run();
        } catch (EllipticException e) {
            return e;
        }
        throw new AssertionError("no exception");
    }

    private static void probe() {
        try {
            Elliptic.ellipk(0.5);
            System.out.println("LOADED");
        } catch (UnsatisfiedLinkError e) {
            System.out.println(e.getMessage());
        }
    }

    /**
     * Runs the checks.
     *
     * @param args {@code probe} makes a child run that only tries a call
     * @throws IOException when the child process cannot start
     * @throws InterruptedException when the wait for the child is interrupted
     */
    public static void main(String[] args) throws IOException, InterruptedException {
        if (args.length > 0 && args[0].equals("probe")) {
            probe();
            return;
        }
        EllipticException e = expectError(() -> Elliptic.ellipk(2.0));
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind of ellipk(2) is " + e.kind());
        check(e.field().equals("m"), "field is " + e.field());
        check(e.position().isPresent() && e.position().getAsInt() == 0, "position is " + e.position());
        check(!e.reason().isEmpty() && e.getMessage().contains("invalid_input"), "message " + e.getMessage());
        e = expectError(() -> Elliptic.ellipk(1.0));
        check(e.kind() == ErrorKind.NO_VALUE, "kind of ellipk(1) is " + e.kind());
        e = expectError(() -> Elliptic.ellipk(Double.NaN));
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind of ellipk(NaN) is " + e.kind());
        e = expectError(() -> Elliptic.theta3(new Complex(0.1, 0), new Complex(0.99, 0)));
        check(e.kind() == ErrorKind.UNSUPPORTED && e.field().equals("q"), "theta3 error " + e.getMessage());
        e = expectError(() -> Elliptic.ellipk(2.0f));
        check(e.kind() == ErrorKind.INVALID_INPUT, "kind of the single precision call is " + e.kind());
        // Each status code gives its kind and the name of the kind; an unknown code gives unknown_error.
        String[] names = {"ok", "invalid_input", "unsupported", "no_value", "no_convergence", "null_pointer",
            "panic", "unknown_error"};
        ErrorKind[] kinds = {ErrorKind.UNKNOWN_ERROR, ErrorKind.INVALID_INPUT, ErrorKind.UNSUPPORTED,
            ErrorKind.NO_VALUE, ErrorKind.NO_CONVERGENCE, ErrorKind.NULL_POINTER, ErrorKind.PANIC,
            ErrorKind.UNKNOWN_ERROR};
        for (int k = 1; k < 8; k++) {
            check(Elliptic.errorKind(k) == kinds[k], "errorKind(" + k + ")");
            check(Elliptic.errorKind(256 * 3 + k) == kinds[k], "errorKind with a position, " + k);
            check(Elliptic.errorKindName(k).equals(names[k]), "errorKindName(" + k + ") is " + Elliptic.errorKindName(k));
            check(Elliptic.errorKindName(256 * 3 + k).equals(names[k]), "errorKindName with a position, " + k);
        }
        check(Elliptic.errorKind(11) == ErrorKind.UNKNOWN_ERROR, "errorKind of an unknown code, and kinds 8 to 10 are the new kinds");
        check(Elliptic.errorKindName(11).equals("unknown"), "errorKindName of an unknown code is " + Elliptic.errorKindName(8));
        // The process is alive and a good call still works after the errors.
        check(Math.abs(Elliptic.ellipk(0.0) - Math.PI / 2) < 1e-15, "ellipk(0)");
        check(!Elliptic.version().isEmpty(), "version");
        check(Elliptic.thetaQMax() > 0.5 && Elliptic.reduceMaxSteps() > 0, "limits");

        // An invalid property falls back to a packed library, or reports the failed load.
        String resource = "/native/" + Native.platform() + "/" + Native.fileName();
        boolean packed = Native.class.getResource(resource) != null;
        String java = Path0.javaBin();
        ProcessBuilder pb = new ProcessBuilder(List.of(java, "--enable-native-access=ALL-UNNAMED",
                "-Dricemath.elliptic-modular.lib=/nonexistent/none.so", "-cp", System.getProperty("java.class.path"),
                "com.ricemath.ellipticmodular.ErrorTest", "probe"));
        Map<String, String> env = pb.environment();
        env.remove("RICEMATH_ELLIPTIC_MODULAR_LIB");
        env.remove("LD_LIBRARY_PATH");
        env.remove("DYLD_LIBRARY_PATH");
        pb.redirectErrorStream(true);
        Process p = pb.start();
        String out = new String(p.getInputStream().readAllBytes());
        check(p.waitFor() == 0, "probe failed: " + out);
        if (packed) {
            check(out.lines().anyMatch("LOADED"::equals), "jar library did not load: " + out);
        } else {
            for (String s : List.of(Native.PROPERTY, Native.ENVIRONMENT, Native.fileName(), Native.platform())) {
                check(out.contains(s), "load message lacks " + s + ": " + out);
            }
        }
        System.out.println("ErrorTest ok");
    }

    /** Finds the java launcher of the running JVM. */
    private static final class Path0 {
        static String javaBin() {
            return System.getProperty("java.home") + "/bin/java";
        }
    }
}
