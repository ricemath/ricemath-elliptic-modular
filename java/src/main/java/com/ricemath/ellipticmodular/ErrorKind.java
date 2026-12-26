package com.ricemath.ellipticmodular;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** The input is not allowed. */
    INVALID_INPUT,
    /** The input is valid, but the library does not compute it. */
    UNSUPPORTED,
    /** There is no finite answer. */
    NO_VALUE,
    /** The calculation did not settle. */
    NO_CONVERGENCE,
    /** A required pointer was null. This does not happen through this binding. */
    NULL_POINTER,
    /** The library caught an internal panic. */
    PANIC,
    /** The library gave a kind that this binding does not know. */
    UNKNOWN_ERROR,
    /** A standard deviation is negative, infinite or NaN. */
    BAD_STD_DEV,
    /** The correlation matrix is not valid. */
    BAD_CORRELATION,
    /** No output has an uncertain value, or an output is unavailable. */
    UNAVAILABLE;

    /** Maps the kind number of the C library to the enum value. */
    static ErrorKind ofNumber(int kind) {
        return kind >= 1 && kind <= 10 ? values()[kind - 1] : UNKNOWN_ERROR;
    }
}
