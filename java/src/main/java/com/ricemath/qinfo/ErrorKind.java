package com.ricemath.qinfo;

/** The kind of an error of the library. */
public enum ErrorKind {
    /** An input is not valid; the exception names the input in its field. */
    INVALID_INPUT,
    /** The input is valid but no value exists (for example, a solver did not converge). */
    NO_VALUE,
    /** A required pointer was null; this cannot happen through this Java library. */
    NULL_POINTER,
    /** The library stopped on an internal fault. */
    PANIC,
    /** An error of a kind that this version does not know. */
    UNKNOWN_ERROR,
    /** The native library could not be loaded. */
    LIBRARY_NOT_FOUND;

    static ErrorKind ofStatus(int status) {
        return switch (status & 0xFF) {
            case 1 -> INVALID_INPUT;
            case 2 -> NO_VALUE;
            case 3 -> NULL_POINTER;
            case 4 -> PANIC;
            default -> UNKNOWN_ERROR;
        };
    }
}
