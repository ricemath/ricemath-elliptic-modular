package com.ricemath.ellipticmodular;

import java.util.Locale;
import java.util.OptionalDouble;
import java.util.OptionalInt;
import java.util.OptionalLong;

/** The error of a call that the C library rejected. It carries the error kind and the error detail. */
public final class EllipticException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int position;
    private final String field;
    private final String reason;
    private final OptionalLong expected;
    private final OptionalLong found;
    private final OptionalLong index;
    private final OptionalDouble expectedValue;
    private final OptionalDouble foundValue;

    @SuppressWarnings("checkstyle:ParameterNumber")
    EllipticException(ErrorKind kind, int position, String field, String reason, OptionalLong[] counts,
            OptionalDouble[] values) {
        super(kind.name().toLowerCase(Locale.ROOT) + (field.isEmpty() ? "" : " at " + field)
                + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.expected = counts[0];
        this.found = counts[1];
        this.index = counts[2];
        this.expectedValue = values[0];
        this.foundValue = values[1];
    }

    /**
     * Gives the kind of the error.
     *
     * @return the error kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Gives the zero-based position of the C argument that caused the error.
     *
     * @return the position, or empty when the error has none
     */
    public OptionalInt position() {
        return position < 0 ? OptionalInt.empty() : OptionalInt.of(position);
    }

    /**
     * Gives the name of the input that caused the error.
     *
     * @return the input name, or an empty text
     */
    public String field() {
        return field;
    }

    /**
     * Gives the reason of the error.
     *
     * @return the reason text, or an empty text
     */
    public String reason() {
        return reason;
    }

    /**
     * Gives the expected count, when the library set it.
     *
     * @return the expected count or empty
     */
    public OptionalLong expected() {
        return expected;
    }

    /**
     * Gives the found count, when the library set it.
     *
     * @return the found count or empty
     */
    public OptionalLong found() {
        return found;
    }

    /**
     * Gives the index of the fault, when the library set it.
     *
     * @return the index or empty
     */
    public OptionalLong index() {
        return index;
    }

    /**
     * Gives the expected value, when the library set it.
     *
     * @return the expected value or empty
     */
    public OptionalDouble expectedValue() {
        return expectedValue;
    }

    /**
     * Gives the found value, when the library set it.
     *
     * @return the found value or empty
     */
    public OptionalDouble foundValue() {
        return foundValue;
    }
}
