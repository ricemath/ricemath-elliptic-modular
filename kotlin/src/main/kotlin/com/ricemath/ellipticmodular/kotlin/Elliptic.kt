// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.ellipticmodular.kotlin

import com.ricemath.ellipticmodular.Complex
import com.ricemath.ellipticmodular.ComplexF32
import com.ricemath.ellipticmodular.CurvePoint
import com.ricemath.ellipticmodular.ErrorKind
import com.ricemath.ellipticmodular.Fraction
import com.ricemath.ellipticmodular.LValue
import com.ricemath.ellipticmodular.Measured
import com.ricemath.ellipticmodular.MeasuredResult
import com.ricemath.ellipticmodular.Reduced
import com.ricemath.ellipticmodular.ReducedF32
import com.ricemath.ellipticmodular.SnCnDn
import com.ricemath.ellipticmodular.SnCnDnComplex
import com.ricemath.ellipticmodular.SnCnDnComplexF32
import com.ricemath.ellipticmodular.SnCnDnF32
import com.ricemath.ellipticmodular.SnCnDnMeasured
import com.ricemath.ellipticmodular.Theta
import com.ricemath.ellipticmodular.ThetaF32
import java.math.BigInteger
import com.ricemath.ellipticmodular.Elliptic as JavaElliptic

/**
 * Elliptic, theta and modular functions. Each function calls the Java class of the
 * same name, which calls the C library. A call that the library rejects throws
 * [EllipticException]. The functions keep no state and are safe to call from many threads.
 */
public object Elliptic {
    /**
     * Elliptic, theta and modular functions. Each method calls the C library through the Foreign Function and Memory API. A call that the library rejects throws [EllipticException]. The methods keep no state and are safe to call from many threads. A call with an `int` literal picks the single precision form. Write `1.0` for double precision. / public final class Elliptic { private Elliptic() { } /** Gives the largest size of the nome q that the theta functions accept.
     *
     * @return the largest accepted modulus of q
     */
    public fun thetaQMax(): Double = JavaElliptic.thetaQMax()

    /**
     * Gives the step limit of `reduceTau`.
     *
     * @return the largest number of steps
     */
    public fun reduceMaxSteps(): Long = JavaElliptic.reduceMaxSteps()

    /**
     * Gives the kind of a status code of the C library. The kind is the low byte of the code. A code that the binding does not know gives [UNKNOWN_ERROR].
     *
     * @param code the status code
     * @return the kind of the code
     */
    public fun errorKind(code: Int): ErrorKind = JavaElliptic.errorKind(code)

    /**
     * Gives the name of the kind of a status code of the C library, for example `no_value`. A code with a kind that the library does not know gives `unknown`.
     *
     * @param code the status code
     * @return the name of the kind
     */
    public fun errorKindName(code: Int): String = JavaElliptic.errorKindName(code)

    /**
     * Gives the version text of the C library.
     *
     * @return the version
     */
    public fun version(): String = JavaElliptic.version()

    /**
     * The complete elliptic integral of the first kind K(m).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipk(m: Double): Double = JavaElliptic.ellipk(m)

    /**
     * The complete elliptic integral of the first kind K(m). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipk(m: Float): Float = JavaElliptic.ellipk(m)

    /**
     * The complete elliptic integral of the second kind E(m).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipe(m: Double): Double = JavaElliptic.ellipe(m)

    /**
     * The complete elliptic integral of the second kind E(m). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipe(m: Float): Float = JavaElliptic.ellipe(m)

    /**
     * The elliptic nome q(m) = exp(-pi K(1 - m) / K(m)).
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun nome(m: Double): Double = JavaElliptic.nome(m)

    /**
     * The elliptic nome q(m) = exp(-pi K(1 - m) / K(m)). Single precision form.
     *
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun nome(m: Float): Float = JavaElliptic.nome(m)

    /**
     * The parameter m(q) = (theta2(0, q) / theta3(0, q))^4 of an elliptic nome.
     *
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun parameterFromNome(q: Double): Double = JavaElliptic.parameterFromNome(q)

    /**
     * The parameter m(q) = (theta2(0, q) / theta3(0, q))^4 of an elliptic nome. Single precision form.
     *
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun parameterFromNome(q: Float): Float = JavaElliptic.parameterFromNome(q)

    /**
     * The Jacobi elliptic function sn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSn(u: Double, m: Double): Double = JavaElliptic.jacobiSn(u, m)

    /**
     * The Jacobi elliptic function sn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSn(u: Float, m: Float): Float = JavaElliptic.jacobiSn(u, m)

    /**
     * The Jacobi elliptic function cn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCn(u: Double, m: Double): Double = JavaElliptic.jacobiCn(u, m)

    /**
     * The Jacobi elliptic function cn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCn(u: Float, m: Float): Float = JavaElliptic.jacobiCn(u, m)

    /**
     * The Jacobi elliptic function dn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDn(u: Double, m: Double): Double = JavaElliptic.jacobiDn(u, m)

    /**
     * The Jacobi elliptic function dn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDn(u: Float, m: Float): Float = JavaElliptic.jacobiDn(u, m)

    /**
     * The Jacobi amplitude am(u | m), continuous in u (am(u + 2 K(m)) = am(u) + pi).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiAm(u: Double, m: Double): Double = JavaElliptic.jacobiAm(u, m)

    /**
     * The Jacobi amplitude am(u | m), continuous in u (am(u + 2 K(m)) = am(u) + pi). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiAm(u: Float, m: Float): Float = JavaElliptic.jacobiAm(u, m)

    /**
     * The Jacobi elliptic functions sn(u | m), cn(u | m) and dn(u | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDn(u: Double, m: Double): SnCnDn = JavaElliptic.jacobiSnCnDn(u, m)

    /**
     * The Jacobi elliptic functions sn(u | m), cn(u | m) and dn(u | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDn(u: Float, m: Float): SnCnDnF32 = JavaElliptic.jacobiSnCnDn(u, m)

    /**
     * Complex Jacobi sn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnComplex(z: Complex, m: Double): Complex = JavaElliptic.jacobiSnComplex(z, m)

    /**
     * Complex Jacobi sn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnComplex(z: ComplexF32, m: Float): ComplexF32 = JavaElliptic.jacobiSnComplex(z, m)

    /**
     * Complex Jacobi cn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCnComplex(z: Complex, m: Double): Complex = JavaElliptic.jacobiCnComplex(z, m)

    /**
     * Complex Jacobi cn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCnComplex(z: ComplexF32, m: Float): ComplexF32 = JavaElliptic.jacobiCnComplex(z, m)

    /**
     * Complex Jacobi dn(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDnComplex(z: Complex, m: Double): Complex = JavaElliptic.jacobiDnComplex(z, m)

    /**
     * Complex Jacobi dn(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDnComplex(z: ComplexF32, m: Float): ComplexF32 = JavaElliptic.jacobiDnComplex(z, m)

    /**
     * Complex Jacobi (sn, cn, dn)(z | m), with m = k^2.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDnComplex(z: Complex, m: Double): SnCnDnComplex = JavaElliptic.jacobiSnCnDnComplex(z, m)

    /**
     * Complex Jacobi (sn, cn, dn)(z | m), with m = k^2. Single precision form.
     *
     * @param z input z, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDnComplex(z: ComplexF32, m: Float): SnCnDnComplexF32 = JavaElliptic.jacobiSnCnDnComplex(z, m)

    /**
     * Jacobi theta1 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta1(z: Complex, q: Complex): Complex = JavaElliptic.theta1(z, q)

    /**
     * Jacobi theta1 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta1(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta1(z, q)

    /**
     * Jacobi theta2 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta2(z: Complex, q: Complex): Complex = JavaElliptic.theta2(z, q)

    /**
     * Jacobi theta2 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta2(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta2(z, q)

    /**
     * Jacobi theta3 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta3(z: Complex, q: Complex): Complex = JavaElliptic.theta3(z, q)

    /**
     * Jacobi theta3 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta3(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta3(z, q)

    /**
     * Jacobi theta4 with nome q = exp(i pi tau) and principal q^(1/4).
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta4(z: Complex, q: Complex): Complex = JavaElliptic.theta4(z, q)

    /**
     * Jacobi theta4 with nome q = exp(i pi tau) and principal q^(1/4). Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta4(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta4(z, q)

    /**
     * Dedekind eta, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun dedekindEta(tau: Complex): Complex = JavaElliptic.dedekindEta(tau)

    /**
     * Dedekind eta, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun dedekindEta(tau: ComplexF32): ComplexF32 = JavaElliptic.dedekindEta(tau)

    /**
     * Quasi-modular Eisenstein E2, using q = exp(2 pi i tau) in its series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE2(tau: Complex): Complex = JavaElliptic.eisensteinE2(tau)

    /**
     * Quasi-modular Eisenstein E2, using q = exp(2 pi i tau) in its series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE2(tau: ComplexF32): ComplexF32 = JavaElliptic.eisensteinE2(tau)

    /**
     * Eisenstein E4, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE4(tau: Complex): Complex = JavaElliptic.eisensteinE4(tau)

    /**
     * Eisenstein E4, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE4(tau: ComplexF32): ComplexF32 = JavaElliptic.eisensteinE4(tau)

    /**
     * Eisenstein E6, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE6(tau: Complex): Complex = JavaElliptic.eisensteinE6(tau)

    /**
     * Eisenstein E6, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun eisensteinE6(tau: ComplexF32): ComplexF32 = JavaElliptic.eisensteinE6(tau)

    /**
     * Modular discriminant, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun modularDiscriminant(tau: Complex): Complex = JavaElliptic.modularDiscriminant(tau)

    /**
     * Modular discriminant, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun modularDiscriminant(tau: ComplexF32): ComplexF32 = JavaElliptic.modularDiscriminant(tau)

    /**
     * Klein j, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun kleinJ(tau: Complex): Complex = JavaElliptic.kleinJ(tau)

    /**
     * Klein j, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun kleinJ(tau: ComplexF32): ComplexF32 = JavaElliptic.kleinJ(tau)

    /**
     * Weierstrass g2 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassG2(tau: Complex): Complex = JavaElliptic.weierstrassG2(tau)

    /**
     * Weierstrass g2 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassG2(tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassG2(tau)

    /**
     * Weierstrass g3 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassG3(tau: Complex): Complex = JavaElliptic.weierstrassG3(tau)

    /**
     * Weierstrass g3 for periods 1 and tau, using q = exp(2 pi i tau) in modular q-series. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassG3(tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassG3(tau)

    /**
     * Weierstrass p for periods 1 and tau; modular q-series use exp(2 pi i tau).
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassP(z: Complex, tau: Complex): Complex = JavaElliptic.weierstrassP(z, tau)

    /**
     * Weierstrass p for periods 1 and tau; modular q-series use exp(2 pi i tau). Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassP(z: ComplexF32, tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassP(z, tau)

    /**
     * Weierstrass p prime for periods 1 and tau; modular q-series use exp(2 pi i tau).
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassPPrime(z: Complex, tau: Complex): Complex = JavaElliptic.weierstrassPPrime(z, tau)

    /**
     * Weierstrass p prime for periods 1 and tau; modular q-series use exp(2 pi i tau). Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassPPrime(z: ComplexF32, tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassPPrime(z, tau)

    /**
     * Reduce the period ratio tau to the modular fundamental domain.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun reduceTau(tau: Complex): Reduced = JavaElliptic.reduceTau(tau)

    /**
     * Reduce the period ratio tau to the modular fundamental domain. Single precision form.
     *
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun reduceTau(tau: ComplexF32): ReducedF32 = JavaElliptic.reduceTau(tau)

    /**
     * The factor c tau + d at the original period ratio tau.
     *
     * @param r input r, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun automorphyFactor(r: Reduced, tau: Complex): Complex = JavaElliptic.automorphyFactor(r, tau)

    /**
     * The factor c tau + d at the original period ratio tau. Single precision form.
     *
     * @param r input r, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun automorphyFactor(r: ReducedF32, tau: ComplexF32): ComplexF32 = JavaElliptic.automorphyFactor(r, tau)

    /**
     * Carlson symmetric first-kind integral RF(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRf(x: Double, y: Double, z: Double): Double = JavaElliptic.carlsonRf(x, y, z)

    /**
     * Carlson symmetric first-kind integral RF(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRf(x: Float, y: Float, z: Float): Float = JavaElliptic.carlsonRf(x, y, z)

    /**
     * Carlson symmetric second-kind integral RD(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRd(x: Double, y: Double, z: Double): Double = JavaElliptic.carlsonRd(x, y, z)

    /**
     * Carlson symmetric second-kind integral RD(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRd(x: Float, y: Float, z: Float): Float = JavaElliptic.carlsonRd(x, y, z)

    /**
     * Carlson degenerate integral RC(x, y), with the principal value for negative y.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRc(x: Double, y: Double): Double = JavaElliptic.carlsonRc(x, y)

    /**
     * Carlson degenerate integral RC(x, y), with the principal value for negative y. Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRc(x: Float, y: Float): Float = JavaElliptic.carlsonRc(x, y)

    /**
     * The incomplete elliptic integral of the first kind F(phi | m).
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipf(phi: Double, m: Double): Double = JavaElliptic.ellipf(phi, m)

    /**
     * The incomplete elliptic integral of the first kind F(phi | m). Single precision form.
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipf(phi: Float, m: Float): Float = JavaElliptic.ellipf(phi, m)

    /**
     * The incomplete elliptic integral of the second kind E(phi | m).
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipeIncomplete(phi: Double, m: Double): Double = JavaElliptic.ellipeIncomplete(phi, m)

    /**
     * The incomplete elliptic integral of the second kind E(phi | m). Single precision form.
     *
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipeIncomplete(phi: Float, m: Float): Float = JavaElliptic.ellipeIncomplete(phi, m)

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
    public fun carlsonRj(x: Double, y: Double, z: Double, p: Double): Double = JavaElliptic.carlsonRj(x, y, z, p)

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
    public fun carlsonRj(x: Float, y: Float, z: Float, p: Float): Float = JavaElliptic.carlsonRj(x, y, z, p)

    /**
     * Carlson symmetric integral RG(x, y, z).
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRg(x: Double, y: Double, z: Double): Double = JavaElliptic.carlsonRg(x, y, z)

    /**
     * Carlson symmetric integral RG(x, y, z). Single precision form.
     *
     * @param x input x, see the function page
     * @param y input y, see the function page
     * @param z input z, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRg(x: Float, y: Float, z: Float): Float = JavaElliptic.carlsonRg(x, y, z)

    /**
     * The complete elliptic integral of the third kind Pi(n | m).
     *
     * @param n input n, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippi(n: Double, m: Double): Double = JavaElliptic.ellippi(n, m)

    /**
     * The complete elliptic integral of the third kind Pi(n | m). Single precision form.
     *
     * @param n input n, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippi(n: Float, m: Float): Float = JavaElliptic.ellippi(n, m)

    /**
     * The incomplete elliptic integral of the third kind Pi(n; phi | m).
     *
     * @param n input n, see the function page
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippiIncomplete(n: Double, phi: Double, m: Double): Double = JavaElliptic.ellippiIncomplete(n, phi, m)

    /**
     * The incomplete elliptic integral of the third kind Pi(n; phi | m). Single precision form.
     *
     * @param n input n, see the function page
     * @param phi input phi, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippiIncomplete(n: Float, phi: Float, m: Float): Float = JavaElliptic.ellippiIncomplete(n, phi, m)

    /**
     * Jacobi sn, cn, dn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDnAnyM(u: Double, m: Double): SnCnDn = JavaElliptic.jacobiSnCnDnAnyM(u, m)

    /**
     * Jacobi sn, cn, dn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDnAnyM(u: Float, m: Float): SnCnDnF32 = JavaElliptic.jacobiSnCnDnAnyM(u, m)

    /**
     * Jacobi sn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnAnyM(u: Double, m: Double): Double = JavaElliptic.jacobiSnAnyM(u, m)

    /**
     * Jacobi sn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnAnyM(u: Float, m: Float): Float = JavaElliptic.jacobiSnAnyM(u, m)

    /**
     * Jacobi cn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCnAnyM(u: Double, m: Double): Double = JavaElliptic.jacobiCnAnyM(u, m)

    /**
     * Jacobi cn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCnAnyM(u: Float, m: Float): Float = JavaElliptic.jacobiCnAnyM(u, m)

    /**
     * Jacobi dn for every finite parameter m.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDnAnyM(u: Double, m: Double): Double = JavaElliptic.jacobiDnAnyM(u, m)

    /**
     * Jacobi dn for every finite parameter m. Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDnAnyM(u: Float, m: Float): Float = JavaElliptic.jacobiDnAnyM(u, m)

    /**
     * Principal inverse Jacobi sn, in [-K, K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcsn(x: Double, m: Double): Double = JavaElliptic.jacobiArcsn(x, m)

    /**
     * Principal inverse Jacobi sn, in [-K, K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcsn(x: Float, m: Float): Float = JavaElliptic.jacobiArcsn(x, m)

    /**
     * Principal inverse Jacobi cn, in [0, 2K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArccn(x: Double, m: Double): Double = JavaElliptic.jacobiArccn(x, m)

    /**
     * Principal inverse Jacobi cn, in [0, 2K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArccn(x: Float, m: Float): Float = JavaElliptic.jacobiArccn(x, m)

    /**
     * Principal inverse Jacobi dn, in [0, K].
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcdn(x: Double, m: Double): Double = JavaElliptic.jacobiArcdn(x, m)

    /**
     * Principal inverse Jacobi dn, in [0, K]. Single precision form.
     *
     * @param x input x, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcdn(x: Float, m: Float): Float = JavaElliptic.jacobiArcdn(x, m)

    /**
     * Jacobi epsilon E(am(u | m) | m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiEpsilon(u: Double, m: Double): Double = JavaElliptic.jacobiEpsilon(u, m)

    /**
     * Jacobi epsilon E(am(u | m) | m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiEpsilon(u: Float, m: Float): Float = JavaElliptic.jacobiEpsilon(u, m)

    /**
     * Jacobi zeta: epsilon minus u E(m)/K(m).
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiZeta(u: Double, m: Double): Double = JavaElliptic.jacobiZeta(u, m)

    /**
     * Jacobi zeta: epsilon minus u E(m)/K(m). Single precision form.
     *
     * @param u input u, see the function page
     * @param m input m, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiZeta(u: Float, m: Float): Float = JavaElliptic.jacobiZeta(u, m)

    /**
     * The z derivative of theta1, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta1Prime(z: Complex, q: Complex): Complex = JavaElliptic.theta1Prime(z, q)

    /**
     * The z derivative of theta1, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta1Prime(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta1Prime(z, q)

    /**
     * The z derivative of theta2, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta2Prime(z: Complex, q: Complex): Complex = JavaElliptic.theta2Prime(z, q)

    /**
     * The z derivative of theta2, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta2Prime(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta2Prime(z, q)

    /**
     * The z derivative of theta3, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta3Prime(z: Complex, q: Complex): Complex = JavaElliptic.theta3Prime(z, q)

    /**
     * The z derivative of theta3, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta3Prime(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta3Prime(z, q)

    /**
     * The z derivative of theta4, with nome modulus at most 0.6.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta4Prime(z: Complex, q: Complex): Complex = JavaElliptic.theta4Prime(z, q)

    /**
     * The z derivative of theta4, with nome modulus at most 0.6. Single precision form.
     *
     * @param z input z, see the function page
     * @param q input q, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun theta4Prime(z: ComplexF32, q: ComplexF32): ComplexF32 = JavaElliptic.theta4Prime(z, q)

    /**
     * Four theta values with continuous tau phase and modular transformation.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun thetaTau(z: Complex, tau: Complex): Theta = JavaElliptic.thetaTau(z, tau)

    /**
     * Four theta values with continuous tau phase and modular transformation. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun thetaTau(z: ComplexF32, tau: ComplexF32): ThetaF32 = JavaElliptic.thetaTau(z, tau)

    /**
     * Weierstrass zeta for periods 1 and tau.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassZeta(z: Complex, tau: Complex): Complex = JavaElliptic.weierstrassZeta(z, tau)

    /**
     * Weierstrass zeta for periods 1 and tau. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassZeta(z: ComplexF32, tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassZeta(z, tau)

    /**
     * Weierstrass sigma for periods 1 and tau.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassSigma(z: Complex, tau: Complex): Complex = JavaElliptic.weierstrassSigma(z, tau)

    /**
     * Weierstrass sigma for periods 1 and tau. Single precision form.
     *
     * @param z input z, see the function page
     * @param tau input tau, see the function page
     * @return the value
     * @throws EllipticException when the library rejects the input
     */
    public fun weierstrassSigma(z: ComplexF32, tau: ComplexF32): ComplexF32 = JavaElliptic.weierstrassSigma(z, tau)

    /**
     * Calls `ellipk` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipk(m: Measured): MeasuredResult = JavaElliptic.ellipk(m)

    /**
     * Calls `ellipe` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipe(m: Measured): MeasuredResult = JavaElliptic.ellipe(m)

    /**
     * Calls `nome` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun nome(m: Measured): MeasuredResult = JavaElliptic.nome(m)

    /**
     * Calls `parameterFromNome` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param q measured input q
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun parameterFromNome(q: Measured): MeasuredResult = JavaElliptic.parameterFromNome(q)

    /**
     * Calls `jacobiSn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSn(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiSn(u, m)

    /**
     * Calls `jacobiCn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCn(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiCn(u, m)

    /**
     * Calls `jacobiDn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDn(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiDn(u, m)

    /**
     * Calls `jacobiAm` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiAm(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiAm(u, m)

    /**
     * Calls `carlsonRf` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRf(x: Measured, y: Measured, z: Measured): MeasuredResult = JavaElliptic.carlsonRf(x, y, z)

    /**
     * Calls `carlsonRd` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRd(x: Measured, y: Measured, z: Measured): MeasuredResult = JavaElliptic.carlsonRd(x, y, z)

    /**
     * Calls `carlsonRc` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRc(x: Measured, y: Measured): MeasuredResult = JavaElliptic.carlsonRc(x, y)

    /**
     * Calls `carlsonRj` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @param p measured input p
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRj(x: Measured, y: Measured, z: Measured, p: Measured): MeasuredResult = JavaElliptic.carlsonRj(x, y, z, p)

    /**
     * Calls `carlsonRg` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param y measured input y
     * @param z measured input z
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun carlsonRg(x: Measured, y: Measured, z: Measured): MeasuredResult = JavaElliptic.carlsonRg(x, y, z)

    /**
     * Calls `ellipf` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipf(phi: Measured, m: Measured): MeasuredResult = JavaElliptic.ellipf(phi, m)

    /**
     * Calls `ellipeIncomplete` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellipeIncomplete(phi: Measured, m: Measured): MeasuredResult = JavaElliptic.ellipeIncomplete(phi, m)

    /**
     * Calls `ellippi` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param n measured input n
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippi(n: Measured, m: Measured): MeasuredResult = JavaElliptic.ellippi(n, m)

    /**
     * Calls `ellippiIncomplete` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param n measured input n
     * @param phi measured input phi
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun ellippiIncomplete(n: Measured, phi: Measured, m: Measured): MeasuredResult = JavaElliptic.ellippiIncomplete(n, phi, m)

    /**
     * Calls `jacobiSnAnyM` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnAnyM(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiSnAnyM(u, m)

    /**
     * Calls `jacobiCnAnyM` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiCnAnyM(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiCnAnyM(u, m)

    /**
     * Calls `jacobiDnAnyM` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiDnAnyM(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiDnAnyM(u, m)

    /**
     * Calls `jacobiArcsn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcsn(x: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiArcsn(x, m)

    /**
     * Calls `jacobiArccn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArccn(x: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiArccn(x, m)

    /**
     * Calls `jacobiArcdn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param x measured input x
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiArcdn(x: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiArcdn(x, m)

    /**
     * Calls `jacobiEpsilon` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiEpsilon(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiEpsilon(u, m)

    /**
     * Calls `jacobiZeta` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiZeta(u: Measured, m: Measured): MeasuredResult = JavaElliptic.jacobiZeta(u, m)

    /**
     * Calls `jacobiSnCnDn` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDn(u: Measured, m: Measured): SnCnDnMeasured = JavaElliptic.jacobiSnCnDn(u, m)

    /**
     * Calls `jacobiSnCnDnAnyM` with measured numbers. The value has the bits of the plain call. The arguments are in the order of the plain method.
     *
     * @param u measured input u
     * @param m measured input m
     * @return the result with its standard deviation, gradient and warnings
     * @throws EllipticException when the library rejects the input
     */
    public fun jacobiSnCnDnAnyM(u: Measured, m: Measured): SnCnDnMeasured = JavaElliptic.jacobiSnCnDnAnyM(u, m)

    /**
     * The lower-level call of every function with measured numbers: arrays in, correlation matrix.
     *
     * @param function the C name of the function without prefix and suffix, for example `jacobi_sn`
     * @param value the nominal values, in the order of the plain method
     * @param stdDev the standard deviations
     * @param corr the correlation matrix (n x n, row-major) or null for the identity
     * @return the results, one for each output
     * @throws EllipticException when the library rejects the input
     */
    public fun propagate(function: String, value: DoubleArray, stdDev: DoubleArray, corr: DoubleArray? = null): Array<MeasuredResult> = JavaElliptic.propagate(function, value, stdDev, corr)

    /**
     * The discriminant of y^2 = x^3 + a x + b, exact.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the discriminant
     * @throws EllipticException when the library rejects the input
     */
    public fun curveDiscriminant(a: Long, b: Long): BigInteger = JavaElliptic.curveDiscriminant(a, b)

    /**
     * The j-invariant as a double.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the j-invariant
     * @throws EllipticException when the library rejects the input
     */
    public fun curveJInvariant(a: Long, b: Long): Double = JavaElliptic.curveJInvariant(a, b)

    /**
     * The j-invariant as a reduced fraction.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @return the j-invariant
     * @throws EllipticException when the library rejects the input
     */
    public fun curveJInvariantFraction(a: Long, b: Long): Fraction = JavaElliptic.curveJInvariantFraction(a, b)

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
    public fun curveIsOnCurve(a: Long, b: Long, p: Long, pt: CurvePoint): Boolean = JavaElliptic.curveIsOnCurve(a, b, p, pt)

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
    public fun curveNeg(a: Long, b: Long, p: Long, pt: CurvePoint): CurvePoint = JavaElliptic.curveNeg(a, b, p, pt)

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
    public fun curveAdd(a: Long, b: Long, p: Long, p1: CurvePoint, p2: CurvePoint): CurvePoint = JavaElliptic.curveAdd(a, b, p, p1, p2)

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
    public fun curveDouble(a: Long, b: Long, p: Long, pt: CurvePoint): CurvePoint = JavaElliptic.curveDouble(a, b, p, pt)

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
    public fun curveScalarMul(a: Long, b: Long, p: Long, pt: CurvePoint, k: Long): CurvePoint = JavaElliptic.curveScalarMul(a, b, p, pt, k)

    /**
     * The number of points over F_p by the Legendre sum.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public fun curvePointCountLegendre(a: Long, b: Long, p: Long): Long = JavaElliptic.curvePointCountLegendre(a, b, p)

    /**
     * The Frobenius trace p + 1 - count.
     *
     * @param p the prime p, an unsigned 64-bit number
     * @param count the number of points, unsigned
     * @return the trace
     * @throws EllipticException when the library rejects the input
     */
    public fun frobeniusTrace(p: Long, count: Long): Long = JavaElliptic.frobeniusTrace(p, count)

    /**
     * The Sato-Tate angle acos(a_p / (2 sqrt p)).
     *
     * @param aP the Frobenius trace
     * @param p the prime p, an unsigned 64-bit number
     * @return the angle in radians
     * @throws EllipticException when the library rejects the input
     */
    public fun satoTateAngle(aP: Long, p: Long): Double = JavaElliptic.satoTateAngle(aP, p)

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
    public fun eulerFactor(aP: Long, p: Long, good: Int, s: Double): Double = JavaElliptic.eulerFactor(aP, p, good, s)

    /**
     * The number of points over F_p.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public fun curvePointCount(a: Long, b: Long, p: Long): Long = JavaElliptic.curvePointCount(a, b, p)

    /**
     * The number of points over F_p by baby and giant steps.
     *
     * @param a the coefficient a
     * @param b the coefficient b
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of points, unsigned
     * @throws EllipticException when the library rejects the input
     */
    public fun curvePointCountBsgs(a: Long, b: Long, p: Long): Long = JavaElliptic.curvePointCountBsgs(a, b, p)

    /**
     * The number of work values that the point count needs for the prime p.
     *
     * @param p the prime p, an unsigned 64-bit number
     * @return the number of work values
     */
    public fun curvePointCountWorkLen(p: Long): Int = JavaElliptic.curvePointCountWorkLen(p)

    /**
     * Tells whether n is prime.
     *
     * @param n the number n, an unsigned 64-bit number
     * @return true when n is prime
     */
    public fun curveIsPrime(n: Long): Boolean = JavaElliptic.curveIsPrime(n)

    /**
     * L-series coefficients a(1) to a(n) from the traces ap.
     *
     * @param ap the traces at the primes 2, 3, 5 and so on
     * @param bad for each trace, true when the prime is a bad prime
     * @param n the number of coefficients
     * @return the coefficients a(1) to a(n)
     * @throws EllipticException when the library rejects the input
     */
    public fun lCoefficients(ap: LongArray, bad: BooleanArray, n: Int): LongArray = JavaElliptic.lCoefficients(ap, bad, n)

    /**
     * The sum of a_n n^-s with a bound of the rest.
     *
     * @param coeffs the coefficients a(1) to a(n)
     * @param s the point s
     * @return the value and the bound
     * @throws EllipticException when the library rejects the input
     */
    public fun lSeries(coeffs: LongArray, s: Double): LValue = JavaElliptic.lSeries(coeffs, s)

    /**
     * The L-series value at 1 from the conductor and the root number.
     *
     * @param coeffs the coefficients a(1) to a(n)
     * @param conductor the conductor, an unsigned 64-bit number
     * @param rootNumber the root number, 1 or -1
     * @return the value and the bound
     * @throws EllipticException when the library rejects the input
     */
    public fun lValueAt1(coeffs: LongArray, conductor: Long, rootNumber: Int): LValue = JavaElliptic.lValueAt1(coeffs, conductor, rootNumber)
}
