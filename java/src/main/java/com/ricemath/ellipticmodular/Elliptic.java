package com.ricemath.ellipticmodular;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Elliptic, theta and modular functions. Each method calls the C library through the
 * Foreign Function and Memory API. A call that the library rejects throws
 * {@link EllipticException}. The methods keep no state and are safe to call from many threads.
 *
 * <p>A call with an {@code int} literal picks the single precision form. Write {@code 1.0}
 * for double precision.
 */
public final class Elliptic {
    private Elliptic() {
    }

    /**
     * Gives the largest size of the nome q that the theta functions accept.
     *
     * @return the largest accepted modulus of q
     */
    public static double thetaQMax() {
        return Native.callDouble("rm_elliptic_theta_q_max");
    }

    /**
     * Gives the step limit of {@code reduceTau}.
     *
     * @return the largest number of steps
     */
    public static long reduceMaxSteps() {
        return Native.callLong("rm_elliptic_reduce_max_steps");
    }

    /**
     * Gives the kind of a status code of the C library. The kind is the low byte of the code.
     * A code that the binding does not know gives {@link ErrorKind#UNKNOWN_ERROR}.
     *
     * @param code the status code
     * @return the kind of the code
     */
    public static ErrorKind errorKind(int code) {
        return Native.errorKind(code);
    }

    /**
     * Gives the name of the kind of a status code of the C library, for example {@code no_value}.
     * A code with a kind that the library does not know gives {@code unknown}.
     *
     * @param code the status code
     * @return the name of the kind
     */
    public static String errorKindName(int code) {
        return Native.errorKindName(code);
    }

    /**
     * Gives the version text of the C library.
     *
     * @return the version
     */
    public static String version() {
        return Native.version();
    }

    /**
     * The complete elliptic integral of the first kind K(m).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellipk(double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellipk", "d", o, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The complete elliptic integral of the first kind K(m). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellipk(float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellipk_f32", "f", o, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The complete elliptic integral of the second kind E(m).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellipe(double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellipe", "d", o, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The complete elliptic integral of the second kind E(m). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellipe(float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellipe_f32", "f", o, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The elliptic nome q(m) = exp(-pi K(1 - m) / K(m)).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double nome(double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_nome", "d", o, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The elliptic nome q(m) = exp(-pi K(1 - m) / K(m)). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float nome(float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_nome_f32", "f", o, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The parameter m(q) = (theta2(0, q) / theta3(0, q))^4 of an elliptic nome.
     *
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double parameterFromNome(double q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_parameter_from_nome", "d", o, q);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The parameter m(q) = (theta2(0, q) / theta3(0, q))^4 of an elliptic nome. Single precision form.
     *
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float parameterFromNome(float q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_parameter_from_nome_f32", "f", o, q);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The Jacobi elliptic function sn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiSn(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_sn", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The Jacobi elliptic function sn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiSn(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The Jacobi elliptic function cn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiCn(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_cn", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The Jacobi elliptic function cn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiCn(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_cn_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The Jacobi elliptic function dn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiDn(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_dn", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The Jacobi elliptic function dn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiDn(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_dn_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The Jacobi amplitude am(u | m), continuous in u (am(u + 2 K(m)) = am(u) + pi).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiAm(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_am", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The Jacobi amplitude am(u | m), continuous in u (am(u + 2 K(m)) = am(u) + pi). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiAm(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_am_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The Jacobi elliptic functions sn(u | m), cn(u | m) and dn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDn jacobiSnCnDn(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(24, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn", "dd", o, u, m);
            return new SnCnDn(o.get(ValueLayout.JAVA_DOUBLE, 0), o.get(ValueLayout.JAVA_DOUBLE, 8), o.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /**
     * The Jacobi elliptic functions sn(u | m), cn(u | m) and dn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnF32 jacobiSnCnDn(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(12, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn_f32", "ff", o, u, m);
            return new SnCnDnF32(o.get(ValueLayout.JAVA_FLOAT, 0), o.get(ValueLayout.JAVA_FLOAT, 4), o.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /**
     * Complex Jacobi sn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex jacobiSnComplex(Complex z, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_complex", "cd", o, Native.write(a, z), m);
            return Native.complex(o, 0);
        }
    }

    /**
     * Complex Jacobi sn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 jacobiSnComplex(ComplexF32 z, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_complex_f32", "gf", o, Native.write(a, z), m);
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Complex Jacobi cn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex jacobiCnComplex(Complex z, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_jacobi_cn_complex", "cd", o, Native.write(a, z), m);
            return Native.complex(o, 0);
        }
    }

    /**
     * Complex Jacobi cn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 jacobiCnComplex(ComplexF32 z, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_cn_complex_f32", "gf", o, Native.write(a, z), m);
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Complex Jacobi dn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex jacobiDnComplex(Complex z, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_jacobi_dn_complex", "cd", o, Native.write(a, z), m);
            return Native.complex(o, 0);
        }
    }

    /**
     * Complex Jacobi dn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 jacobiDnComplex(ComplexF32 z, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_dn_complex_f32", "gf", o, Native.write(a, z), m);
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Complex Jacobi (sn, cn, dn)(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnComplex jacobiSnCnDnComplex(Complex z, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(48, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn_complex", "cd", o, Native.write(a, z), m);
            return new SnCnDnComplex(Native.complex(o, 0), Native.complex(o, 16), Native.complex(o, 32));
        }
    }

    /**
     * Complex Jacobi (sn, cn, dn)(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnComplexF32 jacobiSnCnDnComplex(ComplexF32 z, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(24, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn_complex_f32", "gf", o, Native.write(a, z), m);
            return new SnCnDnComplexF32(Native.complexF32(o, 0), Native.complexF32(o, 8), Native.complexF32(o, 16));
        }
    }

    /**
     * Jacobi theta1 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta1(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta1", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * Jacobi theta1 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta1(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta1_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Jacobi theta2 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta2(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta2", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * Jacobi theta2 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta2(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta2_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Jacobi theta3 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta3(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta3", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * Jacobi theta3 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta3(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta3_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Jacobi theta4 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta4(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta4", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * Jacobi theta4 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta4(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta4_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Dedekind eta, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex dedekindEta(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_dedekind_eta", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Dedekind eta, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 dedekindEta(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_dedekind_eta_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Quasi-modular Eisenstein E2, using q = exp(2 pi i tau) in its series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex eisensteinE2(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_eisenstein_e2", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Quasi-modular Eisenstein E2, using q = exp(2 pi i tau) in its series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 eisensteinE2(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_eisenstein_e2_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Eisenstein E4, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex eisensteinE4(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_eisenstein_e4", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Eisenstein E4, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 eisensteinE4(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_eisenstein_e4_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Eisenstein E6, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex eisensteinE6(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_eisenstein_e6", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Eisenstein E6, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 eisensteinE6(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_eisenstein_e6_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Modular discriminant, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex modularDiscriminant(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_modular_discriminant", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Modular discriminant, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 modularDiscriminant(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_modular_discriminant_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Klein j, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex kleinJ(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_klein_j", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Klein j, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 kleinJ(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_klein_j_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Weierstrass g2 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassG2(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_g2", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass g2 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassG2(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_g2_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Weierstrass g3 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassG3(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_g3", "c", o, Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass g3 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassG3(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_g3_f32", "g", o, Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Weierstrass p for periods 1 and tau; modular q-series use exp(2 pi i tau).
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassP(Complex z, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_p", "cc", o, Native.write(a, z), Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass p for periods 1 and tau; modular q-series use exp(2 pi i tau). Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassP(ComplexF32 z, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_p_f32", "gg", o, Native.write(a, z), Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Weierstrass p prime for periods 1 and tau; modular q-series use exp(2 pi i tau).
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassPPrime(Complex z, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_p_prime", "cc", o, Native.write(a, z), Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass p prime for periods 1 and tau; modular q-series use exp(2 pi i tau). Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassPPrime(ComplexF32 z, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_p_prime_f32", "gg", o, Native.write(a, z), Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Reduce the period ratio tau to the modular fundamental domain.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Reduced reduceTau(Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(56, 8);
            Native.call(a, "rm_elliptic_reduce_tau", "c", o, Native.write(a, tau));
            return Native.reduced(o);
        }
    }

    /**
     * Reduce the period ratio tau to the modular fundamental domain. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ReducedF32 reduceTau(ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(48, 8);
            Native.call(a, "rm_elliptic_reduce_tau_f32", "g", o, Native.write(a, tau));
            return Native.reducedF32(o);
        }
    }

    /**
     * The factor c tau + d at the original period ratio tau.
     *
     * @param r input r, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex automorphyFactor(Reduced r, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_automorphy_factor", "pc", o, Native.write(a, r), Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * The factor c tau + d at the original period ratio tau. Single precision form.
     *
     * @param r input r, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 automorphyFactor(ReducedF32 r, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_automorphy_factor_f32", "pg", o, Native.write(a, r), Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Carlson symmetric first-kind integral RF(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double carlsonRf(double x, double y, double z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_carlson_rf", "ddd", o, x, y, z);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Carlson symmetric first-kind integral RF(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float carlsonRf(float x, float y, float z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_carlson_rf_f32", "fff", o, x, y, z);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Carlson symmetric second-kind integral RD(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double carlsonRd(double x, double y, double z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_carlson_rd", "ddd", o, x, y, z);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Carlson symmetric second-kind integral RD(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float carlsonRd(float x, float y, float z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_carlson_rd_f32", "fff", o, x, y, z);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Carlson degenerate integral RC(x, y), with the principal value for negative y.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double carlsonRc(double x, double y) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_carlson_rc", "dd", o, x, y);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Carlson degenerate integral RC(x, y), with the principal value for negative y. Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float carlsonRc(float x, float y) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_carlson_rc_f32", "ff", o, x, y);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the first kind F(phi | m).
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellipf(double phi, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellipf", "dd", o, phi, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the first kind F(phi | m). Single precision form.
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellipf(float phi, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellipf_f32", "ff", o, phi, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the second kind E(phi | m).
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellipeIncomplete(double phi, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellipe_incomplete", "dd", o, phi, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the second kind E(phi | m). Single precision form.
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellipeIncomplete(float phi, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellipe_incomplete_f32", "ff", o, phi, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Carlson symmetric third-kind integral RJ(x, y, z, p).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @param p input p, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double carlsonRj(double x, double y, double z, double p) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_carlson_rj", "dddd", o, x, y, z, p);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Carlson symmetric third-kind integral RJ(x, y, z, p). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @param p input p, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float carlsonRj(float x, float y, float z, float p) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_carlson_rj_f32", "ffff", o, x, y, z, p);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Carlson symmetric integral RG(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double carlsonRg(double x, double y, double z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_carlson_rg", "ddd", o, x, y, z);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Carlson symmetric integral RG(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float carlsonRg(float x, float y, float z) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_carlson_rg_f32", "fff", o, x, y, z);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The complete elliptic integral of the third kind Pi(n | m).
     *
     * @param n input n, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellippi(double n, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellippi", "dd", o, n, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The complete elliptic integral of the third kind Pi(n | m). Single precision form.
     *
     * @param n input n, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellippi(float n, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellippi_f32", "ff", o, n, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the third kind Pi(n; phi | m).
     *
     * @param n input n, see the function page
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double ellippiIncomplete(double n, double phi, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_ellippi_incomplete", "ddd", o, n, phi, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The incomplete elliptic integral of the third kind Pi(n; phi | m). Single precision form.
     *
     * @param n input n, see the function page
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float ellippiIncomplete(float n, float phi, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_ellippi_incomplete_f32", "fff", o, n, phi, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Jacobi sn, cn, dn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDn jacobiSnCnDnAnyM(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(24, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn_any_m", "dd", o, u, m);
            return new SnCnDn(o.get(ValueLayout.JAVA_DOUBLE, 0), o.get(ValueLayout.JAVA_DOUBLE, 8), o.get(ValueLayout.JAVA_DOUBLE, 16));
        }
    }

    /**
     * Jacobi sn, cn, dn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnF32 jacobiSnCnDnAnyM(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(12, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_cn_dn_any_m_f32", "ff", o, u, m);
            return new SnCnDnF32(o.get(ValueLayout.JAVA_FLOAT, 0), o.get(ValueLayout.JAVA_FLOAT, 4), o.get(ValueLayout.JAVA_FLOAT, 8));
        }
    }

    /**
     * Jacobi sn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiSnAnyM(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_any_m", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Jacobi sn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiSnAnyM(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_sn_any_m_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Jacobi cn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiCnAnyM(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_cn_any_m", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Jacobi cn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiCnAnyM(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_cn_any_m_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Jacobi dn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiDnAnyM(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_dn_any_m", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Jacobi dn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiDnAnyM(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_dn_any_m_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Principal inverse Jacobi sn, in [-K, K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiArcsn(double x, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_arcsn", "dd", o, x, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Principal inverse Jacobi sn, in [-K, K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiArcsn(float x, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_arcsn_f32", "ff", o, x, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Principal inverse Jacobi cn, in [0, 2K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiArccn(double x, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_arccn", "dd", o, x, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Principal inverse Jacobi cn, in [0, 2K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiArccn(float x, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_arccn_f32", "ff", o, x, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Principal inverse Jacobi dn, in [0, K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiArcdn(double x, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_arcdn", "dd", o, x, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Principal inverse Jacobi dn, in [0, K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiArcdn(float x, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_arcdn_f32", "ff", o, x, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Jacobi epsilon E(am(u | m) | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiEpsilon(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_epsilon", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Jacobi epsilon E(am(u | m) | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiEpsilon(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_epsilon_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Jacobi zeta: epsilon minus u E(m)/K(m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static double jacobiZeta(double u, double m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_jacobi_zeta", "dd", o, u, m);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Jacobi zeta: epsilon minus u E(m)/K(m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static float jacobiZeta(float u, float m) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(4, 8);
            Native.call(a, "rm_elliptic_jacobi_zeta_f32", "ff", o, u, m);
            return o.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * The z derivative of theta1, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta1Prime(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta1_prime", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * The z derivative of theta1, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta1Prime(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta1_prime_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * The z derivative of theta2, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta2Prime(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta2_prime", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * The z derivative of theta2, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta2Prime(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta2_prime_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * The z derivative of theta3, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta3Prime(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta3_prime", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * The z derivative of theta3, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta3Prime(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta3_prime_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * The z derivative of theta4, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex theta4Prime(Complex z, Complex q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_theta4_prime", "cc", o, Native.write(a, z), Native.write(a, q));
            return Native.complex(o, 0);
        }
    }

    /**
     * The z derivative of theta4, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 theta4Prime(ComplexF32 z, ComplexF32 q) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_theta4_prime_f32", "gg", o, Native.write(a, z), Native.write(a, q));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Four theta values with continuous tau phase and modular transformation.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Theta thetaTau(Complex z, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(64, 8);
            Native.call(a, "rm_elliptic_theta_tau", "cc", o, Native.write(a, z), Native.write(a, tau));
            return new Theta(Native.complex(o, 0), Native.complex(o, 16), Native.complex(o, 32), Native.complex(o, 48));
        }
    }

    /**
     * Four theta values with continuous tau phase and modular transformation. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ThetaF32 thetaTau(ComplexF32 z, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(32, 8);
            Native.call(a, "rm_elliptic_theta_tau_f32", "gg", o, Native.write(a, z), Native.write(a, tau));
            return new ThetaF32(Native.complexF32(o, 0), Native.complexF32(o, 8), Native.complexF32(o, 16), Native.complexF32(o, 24));
        }
    }

    /**
     * Weierstrass zeta for periods 1 and tau.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassZeta(Complex z, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_zeta", "cc", o, Native.write(a, z), Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass zeta for periods 1 and tau. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassZeta(ComplexF32 z, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_zeta_f32", "gg", o, Native.write(a, z), Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Weierstrass sigma for periods 1 and tau.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static Complex weierstrassSigma(Complex z, Complex tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(16, 8);
            Native.call(a, "rm_elliptic_weierstrass_sigma", "cc", o, Native.write(a, z), Native.write(a, tau));
            return Native.complex(o, 0);
        }
    }

    /**
     * Weierstrass sigma for periods 1 and tau. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public static ComplexF32 weierstrassSigma(ComplexF32 z, ComplexF32 tau) {
        try (Arena a = Arena.ofConfined()) {
            MemorySegment o = a.allocate(8, 8);
            Native.call(a, "rm_elliptic_weierstrass_sigma_f32", "gg", o, Native.write(a, z), Native.write(a, tau));
            return Native.complexF32(o, 0);
        }
    }

    /**
     * Calls {@code ellipk} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellipk(Measured m) {
        return Propagation.one("ellipk", new String[] {"m"}, m);
    }
    /**
     * Calls {@code ellipe} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellipe(Measured m) {
        return Propagation.one("ellipe", new String[] {"m"}, m);
    }
    /**
     * Calls {@code nome} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult nome(Measured m) {
        return Propagation.one("nome", new String[] {"m"}, m);
    }
    /**
     * Calls {@code parameterFromNome} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param q measured input q
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult parameterFromNome(Measured q) {
        return Propagation.one("parameter_from_nome", new String[] {"q"}, q);
    }
    /**
     * Calls {@code jacobiSn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiSn(Measured u, Measured m) {
        return Propagation.one("jacobi_sn", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiCn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiCn(Measured u, Measured m) {
        return Propagation.one("jacobi_cn", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiDn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiDn(Measured u, Measured m) {
        return Propagation.one("jacobi_dn", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiAm} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiAm(Measured u, Measured m) {
        return Propagation.one("jacobi_am", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code carlsonRf} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult carlsonRf(Measured x, Measured y, Measured z) {
        return Propagation.one("carlson_rf", new String[] {"x", "y", "z"}, x, y, z);
    }
    /**
     * Calls {@code carlsonRd} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult carlsonRd(Measured x, Measured y, Measured z) {
        return Propagation.one("carlson_rd", new String[] {"x", "y", "z"}, x, y, z);
    }
    /**
     * Calls {@code carlsonRc} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult carlsonRc(Measured x, Measured y) {
        return Propagation.one("carlson_rc", new String[] {"x", "y"}, x, y);
    }
    /**
     * Calls {@code carlsonRj} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @param p measured input p
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult carlsonRj(Measured x, Measured y, Measured z, Measured p) {
        return Propagation.one("carlson_rj", new String[] {"x", "y", "z", "p"}, x, y, z, p);
    }
    /**
     * Calls {@code carlsonRg} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult carlsonRg(Measured x, Measured y, Measured z) {
        return Propagation.one("carlson_rg", new String[] {"x", "y", "z"}, x, y, z);
    }
    /**
     * Calls {@code ellipf} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellipf(Measured phi, Measured m) {
        return Propagation.one("ellipf", new String[] {"phi", "m"}, phi, m);
    }
    /**
     * Calls {@code ellipeIncomplete} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellipeIncomplete(Measured phi, Measured m) {
        return Propagation.one("ellipe_incomplete", new String[] {"phi", "m"}, phi, m);
    }
    /**
     * Calls {@code ellippi} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param n measured input n
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellippi(Measured n, Measured m) {
        return Propagation.one("ellippi", new String[] {"n", "m"}, n, m);
    }
    /**
     * Calls {@code ellippiIncomplete} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param n measured input n
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult ellippiIncomplete(Measured n, Measured phi, Measured m) {
        return Propagation.one("ellippi_incomplete", new String[] {"n", "phi", "m"}, n, phi, m);
    }
    /**
     * Calls {@code jacobiSnAnyM} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiSnAnyM(Measured u, Measured m) {
        return Propagation.one("jacobi_sn_any_m", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiCnAnyM} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiCnAnyM(Measured u, Measured m) {
        return Propagation.one("jacobi_cn_any_m", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiDnAnyM} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiDnAnyM(Measured u, Measured m) {
        return Propagation.one("jacobi_dn_any_m", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiArcsn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiArcsn(Measured x, Measured m) {
        return Propagation.one("jacobi_arcsn", new String[] {"x", "m"}, x, m);
    }
    /**
     * Calls {@code jacobiArccn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiArccn(Measured x, Measured m) {
        return Propagation.one("jacobi_arccn", new String[] {"x", "m"}, x, m);
    }
    /**
     * Calls {@code jacobiArcdn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiArcdn(Measured x, Measured m) {
        return Propagation.one("jacobi_arcdn", new String[] {"x", "m"}, x, m);
    }
    /**
     * Calls {@code jacobiEpsilon} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiEpsilon(Measured u, Measured m) {
        return Propagation.one("jacobi_epsilon", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiZeta} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult jacobiZeta(Measured u, Measured m) {
        return Propagation.one("jacobi_zeta", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiSnCnDn} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnMeasured jacobiSnCnDn(Measured u, Measured m) {
        return Propagation.three("jacobi_sn_cn_dn", new String[] {"u", "m"}, u, m);
    }
    /**
     * Calls {@code jacobiSnCnDnAnyM} with measured numbers. The value has the bits of the plain call.
     * The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public static SnCnDnMeasured jacobiSnCnDnAnyM(Measured u, Measured m) {
        return Propagation.three("jacobi_sn_cn_dn_any_m", new String[] {"u", "m"}, u, m);
    }

    /**
     * The lower-level call of every function with measured numbers: arrays in, correlation matrix.
     *
     * @param function the C name of the function without prefix and suffix, for example {@code jacobi_sn}
     * @param value the nominal values, in the order of the plain method
     * @param stdDev the standard deviations
     * @param corr the correlation matrix (n x n, row-major) or null for the identity
     * @return the results, one for each output
     * @throws EllipticException when the library rejects the input
     */
    public static MeasuredResult[] propagate(String function, double[] value, double[] stdDev, double[] corr) {
        int outputs = function.startsWith("jacobi_sn_cn_dn") ? 3 : 1;
        return Propagation.propagate(function, new String[0], outputs, value, stdDev, corr);
    }

    /**
     * The discriminant of y^2 = x^3 + a x + b, exact.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the discriminant
     * @throws EllipticException when the library rejects the input
     */
    public static java.math.BigInteger curveDiscriminant(long a, long b) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(16, 8);
            Native.call(ar, "rm_elliptic_curve_discriminant", "ll", o, a, b);
            return Native.i128(o, 0);
        }
    }

    /**
     * The j-invariant as a double.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the j-invariant
     * @throws EllipticException when the library rejects the input
     */
    public static double curveJInvariant(long a, long b) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            Native.call(ar, "rm_elliptic_curve_j_invariant", "ll", o, a, b);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The j-invariant as a reduced fraction.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the j-invariant
     * @throws EllipticException when the library rejects the input
     */
    public static Fraction curveJInvariantFraction(long a, long b) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(32, 8);
            Native.call(ar, "rm_elliptic_curve_j_invariant_fraction", "ll", o, a, b);
            return new Fraction(Native.i128(o, 0), Native.i128(o, 16));
        }
    }

    /**
     * Tells whether the point is on the curve over F_p.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @param pt the point
     * @return true when the point is on the curve
     * @throws EllipticException when the library rejects the input
     */
    public static boolean curveIsOnCurve(long a, long b, long p, CurvePoint pt) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(4, 8);
            Native.call(ar, "rm_elliptic_curve_is_on_curve", "lllq", o, a, b, p, Native.write(ar, pt));
            return o.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * The negative of a point.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @param pt the point
     * @return the negative point
     * @throws EllipticException when the library rejects the input
     */
    public static CurvePoint curveNeg(long a, long b, long p, CurvePoint pt) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(24, 8);
            Native.call(ar, "rm_elliptic_curve_neg", "lllq", o, a, b, p, Native.write(ar, pt));
            return Native.point(o);
        }
    }

    /**
     * The sum of two points.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @param p1 the first point
     * @param p2 the second point
     * @return the sum
     * @throws EllipticException when the library rejects the input
     */
    public static CurvePoint curveAdd(long a, long b, long p, CurvePoint p1, CurvePoint p2) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(24, 8);
            Native.call(ar, "rm_elliptic_curve_add", "lllqq", o, a, b, p, Native.write(ar, p1), Native.write(ar, p2));
            return Native.point(o);
        }
    }

    /**
     * Twice a point.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @param pt the point
     * @return twice the point
     * @throws EllipticException when the library rejects the input
     */
    public static CurvePoint curveDouble(long a, long b, long p, CurvePoint pt) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(24, 8);
            Native.call(ar, "rm_elliptic_curve_double", "lllq", o, a, b, p, Native.write(ar, pt));
            return Native.point(o);
        }
    }

    /**
     * The point k P.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @param pt the point
     * @param k the multiplier k, an unsigned 64-bit number
     * @return k times the point
     * @throws EllipticException when the library rejects the input
     */
    public static CurvePoint curveScalarMul(long a, long b, long p, CurvePoint pt, long k) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(24, 8);
            Native.call(ar, "rm_elliptic_curve_scalar_mul", "lllql", o, a, b, p, Native.write(ar, pt), k);
            return Native.point(o);
        }
    }

    /**
     * The number of points over F_p by the Legendre sum.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public static long curvePointCountLegendre(long a, long b, long p) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            Native.call(ar, "rm_elliptic_curve_point_count_legendre", "lll", o, a, b, p);
            return o.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * The Frobenius trace p + 1 - count.
     *
     * @param p the prime p, an unsigned 64-bit number
     * @param count the number of points, unsigned
     * @return the trace
     * @throws EllipticException when the library rejects the input
     */
    public static long frobeniusTrace(long p, long count) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            Native.call(ar, "rm_elliptic_frobenius_trace", "ll", o, p, count);
            return o.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * The Sato-Tate angle acos(a_p / (2 sqrt p)).
     *
     * @param aP the Frobenius trace
     * @param p the prime p, an unsigned 64-bit number
     * @return the angle in radians
     * @throws EllipticException when the library rejects the input
     */
    public static double satoTateAngle(long aP, long p) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            Native.call(ar, "rm_elliptic_sato_tate_angle", "ll", o, aP, p);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The Euler factor at s.
     *
     * @param aP the Frobenius trace
     * @param p the prime p, an unsigned 64-bit number
     * @param good 1 for good reduction, 0 for bad
     * @param s the point s
     * @return the factor
     * @throws EllipticException when the library rejects the input
     */
    public static double eulerFactor(long aP, long p, int good, double s) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            Native.call(ar, "rm_elliptic_euler_factor", "llid", o, aP, p, good, s);
            return o.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * The number of points over F_p.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public static long curvePointCount(long a, long b, long p) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            MemorySegment work = ar.allocate(8L * Math.max(1, curvePointCountWorkLen(p)), 8);
            Native.call(ar, "rm_elliptic_curve_point_count", "lllal", o, a, b, p, work, (long) curvePointCountWorkLen(p));
            return o.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * The number of points over F_p by baby and giant steps.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public static long curvePointCountBsgs(long a, long b, long p) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment o = ar.allocate(8, 8);
            MemorySegment work = ar.allocate(8L * Math.max(1, curvePointCountWorkLen(p)), 8);
            Native.call(ar, "rm_elliptic_curve_point_count_bsgs", "lllal", o, a, b, p, work, (long) curvePointCountWorkLen(p));
            return o.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * The number of work values that the point count needs for the prime p.
     *
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of work values
     */
    public static int curvePointCountWorkLen(long p) {
        return (int) Native.callPlain("rm_elliptic_curve_point_count_work_len", true, p);
    }

    /**
     * Tells whether n is prime.
     *
     * @param n the number n, an unsigned 64-bit number
     * @return true when n is prime
     */
    public static boolean curveIsPrime(long n) {
        return Native.callPlain("rm_elliptic_curve_is_prime", false, n) != 0;
    }

    /**
     * L-series coefficients a(1) to a(n) from the traces ap.
     *
     * @param ap the traces at the primes 2, 3, 5 and so on
     * @param bad for each trace, true when the prime is a bad prime
     * @param n the number of coefficients
     * @return the coefficients a(1) to a(n)
     * @throws EllipticException when the library rejects the input
     */
    public static long[] lCoefficients(long[] ap, boolean[] bad, int n) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment apSeg = ar.allocateFrom(ValueLayout.JAVA_LONG, ap);
            MemorySegment badSeg = ar.allocate(Math.max(1, bad.length), 1);
            for (int i = 0; i < bad.length; i++) {
                badSeg.set(ValueLayout.JAVA_BYTE, i, (byte) (bad[i] ? 1 : 0));
            }
            MemorySegment o = ar.allocate(8L * Math.max(1, n), 8);
            Native.callCoefficients(ar, apSeg, badSeg, n, o);
            return o.asSlice(0, 8L * n).toArray(ValueLayout.JAVA_LONG);
        }
    }

    /**
     * The sum of a_n n^-s with a bound of the rest.
     *
     * @param coeffs the coefficients a(1) to a(n)
     * @param s the point s
     * @return the value and the bound
     * @throws EllipticException when the library rejects the input
     */
    public static LValue lSeries(long[] coeffs, double s) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment c = ar.allocateFrom(ValueLayout.JAVA_LONG, coeffs);
            MemorySegment o = ar.allocate(16, 8);
            Native.call(ar, "rm_elliptic_l_series", "ald", o, c, (long) coeffs.length, s);
            return new LValue(o.get(ValueLayout.JAVA_DOUBLE, 0), o.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }

    /**
     * The L-series value at 1 from the conductor and the root number.
     *
     * @param coeffs the coefficients a(1) to a(n)
     * @param conductor the conductor, an unsigned 64-bit number
     * @param rootNumber the root number, 1 or -1
     * @return the value and the bound
     * @throws EllipticException when the library rejects the input
     */
    public static LValue lValueAt1(long[] coeffs, long conductor, int rootNumber) {
        try (Arena ar = Arena.ofConfined()) {
            MemorySegment c = ar.allocateFrom(ValueLayout.JAVA_LONG, coeffs);
            MemorySegment o = ar.allocate(16, 8);
            Native.call(ar, "rm_elliptic_l_value_at_1", "alli", o, c, (long) coeffs.length, conductor, rootNumber);
            return new LValue(o.get(ValueLayout.JAVA_DOUBLE, 0), o.get(ValueLayout.JAVA_DOUBLE, 8));
        }
    }
}
