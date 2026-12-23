package com.ricemath.psychro;

/** The kind of an error that the C library reports. */
public enum ErrorKind {
    /** An input is outside the range that the function accepts. */
    OUT_OF_RANGE("out_of_range"),
    /** The inputs do not agree with each other. */
    INCONSISTENT_INPUTS("inconsistent_inputs"),
    /** An iterative search did not converge. */
    NO_CONVERGENCE("no_convergence"),
    /** An input is NaN or infinite. */
    NON_FINITE("non_finite"),
    /** An output pointer was null. The Java methods never cause this. */
    NULL_OUTPUT("null_output"),
    /** A standard deviation is negative or not finite. */
    BAD_STD_DEV("bad_std_dev"),
    /** A correlation matrix is invalid. */
    BAD_CORRELATION("bad_correlation"),
    /** A jump makes an output unavailable. */
    UNAVAILABLE("unavailable"),
    /** A kind that this version of the Java package does not know. */
    UNKNOWN("unknown");

    private final String text;

    ErrorKind(String text) {
        this.text = text;
    }

    /**
     * Returns the name of the kind as the C library and the other languages write it.
     *
     * @return the name, such as out_of_range
     */
    public String kindName() {
        return text;
    }

    static ErrorKind fromCode(int code) {
        if (code == 5) {
            return NULL_OUTPUT;
        }
        return switch (code & 0xff) {
            case 1 -> OUT_OF_RANGE;
            case 2 -> INCONSISTENT_INPUTS;
            case 3 -> NO_CONVERGENCE;
            case 4 -> NON_FINITE;
            case 6 -> BAD_STD_DEV;
            case 7 -> BAD_CORRELATION;
            case 8 -> UNAVAILABLE;
            default -> UNKNOWN;
        };
    }
}
