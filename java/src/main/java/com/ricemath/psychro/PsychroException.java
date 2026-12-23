package com.ricemath.psychro;

/** Thrown when the C library rejects a call. It carries the error kind and the bad input. */
public final class PsychroException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The C function that failed. */
    private final String function;
    /** The index of the bad input. */
    private final int inputIndex;
    /** The name of the bad input. */
    private final String inputName;

    PsychroException(ErrorKind kind, String function, int inputIndex, String inputName) {
        this(kind, function, inputIndex, inputName, kind.kindName() + " in " + function
                + (inputName == null ? "" : ": input " + inputName + " (number " + inputIndex + ")"));
    }

    private PsychroException(ErrorKind kind, String function, int inputIndex, String inputName,
            String message) {
        super(message);
        this.kind = kind;
        this.function = function;
        this.inputIndex = inputIndex;
        this.inputName = inputName;
    }

    static PsychroException unavailable(String function, String output, String reason) {
        return new PsychroException(ErrorKind.UNAVAILABLE, function, -1, null,
                "unavailable in " + function + ": output " + output + ": " + reason);
    }

    static PsychroException of(String function, int code, String[] inputs) {
        int index = code >= 256 ? code / 256 - 1 : -1;
        String name = index >= 0 && index < inputs.length ? inputs[index] : null;
        if ((code & 0xff) == 6) {
            name = name == null ? "std_dev" : name + ".std_dev";
        } else if ((code & 0xff) == 7) {
            name = "correlation";
        }
        return new PsychroException(ErrorKind.fromCode(code), function, name == null ? -1 : index, name);
    }

    /**
     * Returns the kind of the error.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the C name of the function, without the prefix, such as sat_vap_pres_si.
     *
     * @return the function name
     */
    public String function() {
        return function;
    }

    /**
     * Returns the place of the bad input, counted from 0.
     *
     * @return the index, or -1 when the error names no input
     */
    public int inputIndex() {
        return inputIndex;
    }

    /**
     * Returns the C name of the bad input, such as rel_hum.
     *
     * @return the input name, or null when the error names no input
     */
    public String inputName() {
        return inputName;
    }
}
