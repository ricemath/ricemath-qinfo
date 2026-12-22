package com.ricemath.qinfo;

/**
 * The one exception of the library. It carries the error kind and the fields of the error detail
 * of the C library. A field that the library did not set is -1 (or NaN for a value).
 */
public final class QinfoException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int position;
    private final String field;
    private final String reason;
    private final long expected;
    private final long found;
    private final long index;
    private final double expectedValue;
    private final double foundValue;

    /**
     * Makes an exception from its parts.
     *
     * @param kind the error kind
     * @param position the position (from 0) of the argument in the C call, or -1
     * @param field the name of the input at fault, or an empty string
     * @param reason a short reason in words
     * @param expected the expected count, or -1
     * @param found the found count, or -1
     * @param index the index of the entry at fault, or -1
     * @param expectedValue the expected value, or NaN
     * @param foundValue the found value, or NaN
     */
    public QinfoException(ErrorKind kind, int position, String field, String reason, long expected,
            long found, long index, double expectedValue, double foundValue) {
        super(kind + (field.isEmpty() ? "" : " (" + field + ")") + (reason.isEmpty() ? "" : ": " + reason));
        this.kind = kind;
        this.position = position;
        this.field = field;
        this.reason = reason;
        this.expected = expected;
        this.found = found;
        this.index = index;
        this.expectedValue = expectedValue;
        this.foundValue = foundValue;
    }

    QinfoException(ErrorKind kind, String field, String reason) {
        this(kind, -1, field, reason, -1, -1, -1, Double.NaN, Double.NaN);
    }

    /**
     * Returns the error kind.
     *
     * @return the error kind
     */
    public ErrorKind kind() { return kind; }

    /**
     * Returns the position of the argument in the C call.
     *
     * @return the position (from 0), or -1
     */
    public int position() { return position; }

    /**
     * Returns the name of the input at fault.
     *
     * @return the name, or an empty string
     */
    public String field() { return field; }

    /**
     * Returns the reason.
     *
     * @return a short reason in words
     */
    public String reason() { return reason; }

    /**
     * Returns the expected count.
     *
     * @return the expected count, or -1
     */
    public long expected() { return expected; }

    /**
     * Returns the found count.
     *
     * @return the found count, or -1
     */
    public long found() { return found; }

    /**
     * Returns the index of the entry at fault.
     *
     * @return the index, or -1
     */
    public long index() { return index; }

    /**
     * Returns the expected value.
     *
     * @return the expected value, or NaN
     */
    public double expectedValue() { return expectedValue; }

    /**
     * Returns the found value.
     *
     * @return the found value, or NaN
     */
    public double foundValue() { return foundValue; }
}
