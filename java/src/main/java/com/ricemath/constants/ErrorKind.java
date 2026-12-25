package com.ricemath.constants;

/** The kind of an error of the C library. */
public enum ErrorKind {
    /** An input was rejected. */
    INVALID_INPUT(1),
    /** A buffer or array was too small. */
    LENGTH(2),
    /** A count did not fit its type. */
    OVERFLOW(3),
    /** A pointer that must be set was null. */
    NULL_POINTER(4),
    /** An internal error. */
    INTERNAL(5);

    private final int code;

    ErrorKind(int code) {
        this.code = code;
    }

    static ErrorKind of(int code) {
        for (ErrorKind k : values()) {
            if (k.code == code) {
                return k;
            }
        }
        return INTERNAL;
    }
}
