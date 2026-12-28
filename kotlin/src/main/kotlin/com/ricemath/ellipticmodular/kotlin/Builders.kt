// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.ellipticmodular.kotlin

import com.ricemath.ellipticmodular.Complex
import com.ricemath.ellipticmodular.ComplexF32
import com.ricemath.ellipticmodular.Measured

/**
 * Makes a complex number in double precision.
 *
 * @param re the real part
 * @param im the imaginary part, 0 by default
 * @return the complex number
 */
public fun complex(re: Double, im: Double = 0.0): Complex = Complex(re, im)

/**
 * Makes a complex number in single precision.
 *
 * @param re the real part
 * @param im the imaginary part, 0 by default
 * @return the complex number
 */
public fun complexF32(re: Float, im: Float = 0.0f): ComplexF32 = ComplexF32(re, im)

/**
 * Makes a measured number: a value and its standard deviation.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation, 0 by default (an exact input)
 * @return the measured number
 * @throws com.ricemath.ellipticmodular.EllipticException when the standard deviation is not valid
 */
public fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
