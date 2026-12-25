package com.ricemath.constants;

/** The error of a call. It has the kind, the argument and the reason of the C library. */
public final class ConstantsException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The kind of the error. */
    private final ErrorKind kind;
    /** The rejected argument. */
    private final String argument;
    /** The rule that failed. */
    private final String reason;

    /**
     * Creates the error.
     *
     * @param kind the kind of the error
     * @param argument the name of the argument that was rejected
     * @param reason the rule that failed
     */
    public ConstantsException(ErrorKind kind, String argument, String reason) {
        super(kind + ": argument '" + argument + "': " + reason);
        this.kind = kind;
        this.argument = argument;
        this.reason = reason;
    }

    /**
     * The kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * The name of the argument that was rejected, as in the C header.
     *
     * @return the argument name
     */
    public String argument() {
        return argument;
    }

    /**
     * The rule that failed.
     *
     * @return the reason
     */
    public String reason() {
        return reason;
    }
}
