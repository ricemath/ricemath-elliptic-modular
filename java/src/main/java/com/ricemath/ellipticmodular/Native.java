package com.ricemath.ellipticmodular;

import java.io.IOException;
import java.io.InputStream;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.Locale;
import java.util.Optional;
import java.util.concurrent.ConcurrentHashMap;

/** The loader of the C library and the one place that makes native calls. */
@SuppressWarnings("restricted")
final class Native {
    static final String PROPERTY = "ricemath.elliptic-modular.lib";
    static final String ENVIRONMENT = "RICEMATH_ELLIPTIC_MODULAR_LIB";
    static final String LIBRARY = "ricemath_elliptic_modular_capi";

    private static final MemoryLayout COMPLEX = MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE,
            ValueLayout.JAVA_DOUBLE);
    private static final MemoryLayout COMPLEX_F32 = MemoryLayout.structLayout(ValueLayout.JAVA_FLOAT,
            ValueLayout.JAVA_FLOAT);
    private static final MemoryLayout POINT = MemoryLayout.structLayout(ValueLayout.JAVA_INT,
            MemoryLayout.paddingLayout(4), ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG);
    private static final int DETAIL_SIZE = 208;
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static SymbolLookup lookup;

    private Native() {
    }

    static String fileName() {
        return System.mapLibraryName(LIBRARY);
    }

    private static synchronized SymbolLookup lookup() {
        if (lookup == null) {
            lookup = load();
        }
        return lookup;
    }

    private static SymbolLookup load() {
        List<String> tried = new ArrayList<>();
        String file = System.getProperty(PROPERTY);
        if (file != null && !file.isEmpty()) {
            Optional<SymbolLookup> found = fromFile(Path.of(file), tried);
            if (found.isPresent()) {
                return found.get();
            }
        }
        String env = System.getenv(ENVIRONMENT);
        if (env != null && !env.isEmpty()) {
            Optional<SymbolLookup> found = fromFile(Path.of(env), tried);
            if (found.isPresent()) {
                return found.get();
            }
        }
        Optional<SymbolLookup> packed = fromJar(tried);
        if (packed.isPresent()) {
            return packed.get();
        }
        try {
            return SymbolLookup.libraryLookup(fileName(), Arena.global());
        } catch (IllegalArgumentException e) {
            tried.add("system library path: " + e.getMessage());
        }
        throw new UnsatisfiedLinkError("cannot load the C library " + fileName() + " for the platform " + platform() + ". Set the system property "
                + PROPERTY + " or the environment variable " + ENVIRONMENT + " to the file " + fileName()
                + ". Tried: " + String.join("; ", tried));
    }

    private static Optional<SymbolLookup> fromFile(Path path, List<String> tried) {
        try {
            return Optional.of(SymbolLookup.libraryLookup(path, Arena.global()));
        } catch (IllegalArgumentException | IllegalStateException e) {
            tried.add(path + ": " + e.getMessage());
            return Optional.empty();
        }
    }

    /** Gives the platform name of the jar folders: os-arch, for example linux-x86_64. */
    static String platform() {
        String os = System.getProperty("os.name", "").toLowerCase(Locale.ROOT);
        String arch = System.getProperty("os.arch", "").toLowerCase(Locale.ROOT);
        String osName = os.contains("win") ? "windows" : os.contains("mac") || os.contains("darwin") ? "macos"
                : os.contains("linux") ? "linux" : os.replace(" ", "");
        String archName = arch.equals("amd64") || arch.equals("x86_64") ? "x86_64"
                : arch.equals("arm64") || arch.equals("aarch64") ? "aarch64" : arch;
        return osName + "-" + archName;
    }

    private static Optional<SymbolLookup> fromJar(List<String> tried) {
        String platform = platform();
        String resource = "/native/" + platform + "/" + fileName();
        try (InputStream in = Native.class.getResourceAsStream(resource)) {
            if (in == null) {
                tried.add("the jar holds no library for the platform " + platform + " (" + resource + ")");
                return Optional.empty();
            }
            Path dir = Files.createTempDirectory("ricemath-elliptic-");
            Path temp = dir.resolve(fileName());
            Files.copy(in, temp, StandardCopyOption.REPLACE_EXISTING);
            // The folder is private to this process and goes away at its end.
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                temp.toFile().delete();
                dir.toFile().delete();
            }));
            return fromFile(temp, tried);
        } catch (IOException e) {
            tried.add(resource + ": " + e.getMessage());
            return Optional.empty();
        }
    }

    private static MemoryLayout layout(char c) {
        return switch (c) {
            case 'd' -> ValueLayout.JAVA_DOUBLE;
            case 'f' -> ValueLayout.JAVA_FLOAT;
            case 'c' -> COMPLEX;
            case 'g' -> COMPLEX_F32;
            case 'l' -> ValueLayout.JAVA_LONG;
            case 'i' -> ValueLayout.JAVA_INT;
            case 'q' -> POINT;
            default -> ValueLayout.ADDRESS;
        };
    }

    private static MethodHandle handle(String name, String sig) {
        return HANDLES.computeIfAbsent(name, n -> {
            MemoryLayout[] args = new MemoryLayout[sig.length() + 2];
            for (int i = 0; i < sig.length(); i++) {
                args[i] = layout(sig.charAt(i));
            }
            args[sig.length()] = ValueLayout.ADDRESS;
            args[sig.length() + 1] = ValueLayout.ADDRESS;
            return link(n, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
    }

    private static MethodHandle link(String name, FunctionDescriptor descriptor) {
        MemorySegment symbol = lookup().find(name)
                .orElseThrow(() -> new UnsatisfiedLinkError("the C library " + fileName() + " has no symbol " + name));
        return LINKER.downcallHandle(symbol, descriptor);
    }

    private static RuntimeException rethrow(Throwable t) {
        if (t instanceof RuntimeException e) {
            return e;
        }
        if (t instanceof Error e) {
            throw e;
        }
        return new IllegalStateException(t);
    }

    /** Calls a fallible C function. The arguments are scalars or segments; out is the result pointer. */
    static void call(Arena arena, String name, String sig, MemorySegment out, Object... args) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        List<Object> all = new ArrayList<>(List.of(args));
        all.add(out);
        all.add(detail);
        int code;
        try {
            code = (Integer) handle(name, sig).invokeWithArguments(all);
        } catch (Throwable t) {
            throw rethrow(t);
        }
        if (code != 0) {
            throw error(code, detail);
        }
    }

    /** Calls a _propagate function: seven pointers and the error detail. */
    static void propagate(Arena arena, String name, MemorySegment... p) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> {
            MemoryLayout[] args = new MemoryLayout[8];
            java.util.Arrays.fill(args, ValueLayout.ADDRESS);
            return link(n, FunctionDescriptor.of(ValueLayout.JAVA_INT, args));
        });
        List<Object> all = new ArrayList<>(List.of((Object[]) p));
        all.add(detail);
        int code;
        try {
            code = (Integer) h.invokeWithArguments(all);
        } catch (Throwable t) {
            throw rethrow(t);
        }
        if (code != 0) {
            throw error(code, detail);
        }
    }

    /** Calls rm_elliptic_l_coefficients, whose result buffer is followed by its length. */
    static void callCoefficients(Arena arena, MemorySegment ap, MemorySegment bad, long n, MemorySegment out) {
        MemorySegment detail = arena.allocate(DETAIL_SIZE, 8);
        MethodHandle h = HANDLES.computeIfAbsent("rm_elliptic_l_coefficients", name -> link(name, FunctionDescriptor.of(
                ValueLayout.JAVA_INT, ValueLayout.ADDRESS, ValueLayout.ADDRESS, ValueLayout.JAVA_LONG,
                ValueLayout.ADDRESS, ValueLayout.JAVA_LONG, ValueLayout.ADDRESS)));
        int code;
        try {
            code = (int) h.invoke(ap, bad, n, out, n, detail);
        } catch (Throwable t) {
            throw rethrow(t);
        }
        if (code != 0) {
            throw error(code, detail);
        }
    }

    /** Gives the text of a note, read by the C library. */
    static String noteText(int note) {
        MethodHandle h = HANDLES.computeIfAbsent("rm_elliptic_note_text",
                n -> link(n, FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT)));
        try {
            MemorySegment text = (MemorySegment) h.invoke(note);
            return text.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    private static EllipticException error(int code, MemorySegment d) {
        int kindNumber = (Integer) call1("rm_elliptic_error_kind", code);
        int set = d.get(ValueLayout.JAVA_INT, 4);
        int position = code >= 256 ? (code >>> 8) - 1 : -1;
        long[] counts = {d.get(ValueLayout.JAVA_LONG, 8), d.get(ValueLayout.JAVA_LONG, 16),
            d.get(ValueLayout.JAVA_LONG, 24)};
        double[] values = {d.get(ValueLayout.JAVA_DOUBLE, 32), d.get(ValueLayout.JAVA_DOUBLE, 40)};
        return new EllipticException(ErrorKind.ofNumber(kindNumber), position, d.getString(48), d.getString(80),
                set, counts, values);
    }

    /** Gives the kind of a status code, read by the C library. */
    static ErrorKind errorKind(int code) {
        return ErrorKind.ofNumber((Integer) call1("rm_elliptic_error_kind", code));
    }

    /** Gives the name of the kind of a status code, read by the C library. */
    static String errorKindName(int code) {
        MethodHandle h = HANDLES.computeIfAbsent("rm_elliptic_error_kind_name",
                n -> link(n, FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT)));
        try {
            MemorySegment text = (MemorySegment) h.invoke(code);
            return text.reinterpret(64).getString(0);
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    private static Object call1(String name, int arg) {
        MethodHandle h = HANDLES.computeIfAbsent(name,
                n -> link(n, FunctionDescriptor.of(ValueLayout.JAVA_INT, ValueLayout.JAVA_INT)));
        try {
            return h.invoke(arg);
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    static double callDouble(String name) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> link(n, FunctionDescriptor.of(ValueLayout.JAVA_DOUBLE)));
        try {
            return (double) h.invoke();
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    static long callLong(String name) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> link(n, FunctionDescriptor.of(ValueLayout.JAVA_LONG)));
        try {
            return (long) h.invoke();
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    /** Calls a C function that cannot fail and takes one unsigned 64-bit number; the result is an int or a long. */
    static long callPlain(String name, boolean wide, long arg) {
        MethodHandle h = HANDLES.computeIfAbsent(name, n -> link(n, FunctionDescriptor.of(
                wide ? ValueLayout.JAVA_LONG : ValueLayout.JAVA_INT, ValueLayout.JAVA_LONG)));
        try {
            return wide ? (long) h.invoke(arg) : (int) h.invoke(arg);
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    static MemorySegment write(Arena a, CurvePoint pt) {
        MemorySegment s = a.allocate(24, 8);
        s.set(ValueLayout.JAVA_INT, 0, pt.infinity() ? 1 : 0);
        s.set(ValueLayout.JAVA_LONG, 8, pt.x());
        s.set(ValueLayout.JAVA_LONG, 16, pt.y());
        return s;
    }

    static CurvePoint point(MemorySegment s) {
        return new CurvePoint(s.get(ValueLayout.JAVA_INT, 0) != 0, s.get(ValueLayout.JAVA_LONG, 8),
                s.get(ValueLayout.JAVA_LONG, 16));
    }

    static java.math.BigInteger i128(MemorySegment s, long off) {
        java.math.BigInteger lo = new java.math.BigInteger(Long.toUnsignedString(s.get(ValueLayout.JAVA_LONG, off)));
        return java.math.BigInteger.valueOf(s.get(ValueLayout.JAVA_LONG, off + 8)).shiftLeft(64).add(lo);
    }

    static String version() {
        MethodHandle h = HANDLES.computeIfAbsent("rm_elliptic_version",
                n -> link(n, FunctionDescriptor.of(ValueLayout.ADDRESS)));
        try {
            MemorySegment text = (MemorySegment) h.invoke();
            return text.reinterpret(256).getString(0);
        } catch (Throwable t) {
            throw rethrow(t);
        }
    }

    static MemorySegment write(Arena a, Complex z) {
        MemorySegment s = a.allocate(16, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, z.re());
        s.set(ValueLayout.JAVA_DOUBLE, 8, z.im());
        return s;
    }

    static MemorySegment write(Arena a, ComplexF32 z) {
        MemorySegment s = a.allocate(8, 4);
        s.set(ValueLayout.JAVA_FLOAT, 0, z.re());
        s.set(ValueLayout.JAVA_FLOAT, 4, z.im());
        return s;
    }

    static MemorySegment write(Arena a, Reduced r) {
        MemorySegment s = a.allocate(56, 8);
        s.set(ValueLayout.JAVA_DOUBLE, 0, r.tau().re());
        s.set(ValueLayout.JAVA_DOUBLE, 8, r.tau().im());
        s.set(ValueLayout.JAVA_LONG, 16, r.a());
        s.set(ValueLayout.JAVA_LONG, 24, r.b());
        s.set(ValueLayout.JAVA_LONG, 32, r.c());
        s.set(ValueLayout.JAVA_LONG, 40, r.d());
        s.set(ValueLayout.JAVA_BYTE, 48, (byte) r.etaRoot());
        return s;
    }

    static MemorySegment write(Arena a, ReducedF32 r) {
        MemorySegment s = a.allocate(48, 8);
        s.set(ValueLayout.JAVA_FLOAT, 0, r.tau().re());
        s.set(ValueLayout.JAVA_FLOAT, 4, r.tau().im());
        s.set(ValueLayout.JAVA_LONG, 8, r.a());
        s.set(ValueLayout.JAVA_LONG, 16, r.b());
        s.set(ValueLayout.JAVA_LONG, 24, r.c());
        s.set(ValueLayout.JAVA_LONG, 32, r.d());
        s.set(ValueLayout.JAVA_BYTE, 40, (byte) r.etaRoot());
        return s;
    }

    static Complex complex(MemorySegment s, long off) {
        return new Complex(s.get(ValueLayout.JAVA_DOUBLE, off), s.get(ValueLayout.JAVA_DOUBLE, off + 8));
    }

    static ComplexF32 complexF32(MemorySegment s, long off) {
        return new ComplexF32(s.get(ValueLayout.JAVA_FLOAT, off), s.get(ValueLayout.JAVA_FLOAT, off + 4));
    }

    static Reduced reduced(MemorySegment s) {
        return new Reduced(complex(s, 0), s.get(ValueLayout.JAVA_LONG, 16), s.get(ValueLayout.JAVA_LONG, 24),
                s.get(ValueLayout.JAVA_LONG, 32), s.get(ValueLayout.JAVA_LONG, 40),
                s.get(ValueLayout.JAVA_BYTE, 48) & 0xff);
    }

    static ReducedF32 reducedF32(MemorySegment s) {
        return new ReducedF32(complexF32(s, 0), s.get(ValueLayout.JAVA_LONG, 8), s.get(ValueLayout.JAVA_LONG, 16),
                s.get(ValueLayout.JAVA_LONG, 24), s.get(ValueLayout.JAVA_LONG, 32),
                s.get(ValueLayout.JAVA_BYTE, 40) & 0xff);
    }
}
