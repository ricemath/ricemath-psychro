using System;

namespace RiceMath.Psychro;

/// <summary>Thrown when the C library rejects an input.</summary>
public sealed class PsychroException : Exception
{
    internal PsychroException(PsychroErrorKind kind, string function, int inputIndex, string? inputName)
        : base(Describe(kind, function, inputIndex, inputName))
    {
        Kind = kind;
        Function = function;
        InputIndex = inputIndex;
        InputName = inputName;
    }

    private PsychroException(PsychroErrorKind kind, string function, string message)
        : base(message)
    {
        Kind = kind;
        Function = function;
        InputIndex = -1;
    }

    /// <summary>Gets the kind of the error.</summary>
    public PsychroErrorKind Kind { get; }

    /// <summary>Gets the C name of the function that failed, such as <c>hum_ratio_from_rel_hum_si</c>.</summary>
    public string Function { get; }

    /// <summary>Gets the number of the input that caused the error, counted from 0, or -1 when no input is named.</summary>
    public int InputIndex { get; }

    /// <summary>Gets the name of the input that caused the error, or <see langword="null"/> when no input is named.</summary>
    public string? InputName { get; }

    /// <summary>Gets the name of the kind in the words of the C library, such as <c>out_of_range</c>.</summary>
    public string KindName => KindText(Kind);

    internal static PsychroException FromCode(string function, int code, string[] inputs)
    {
        int index = code >= 256 ? (code / 256) - 1 : -1;
        string? name = index >= 0 && index < inputs.Length ? inputs[index] : null;
        PsychroErrorKind kind = code == 5
            ? PsychroErrorKind.NullOutput
            : (code & 0xff) switch
            {
                1 => PsychroErrorKind.OutOfRange,
                2 => PsychroErrorKind.InconsistentInputs,
                3 => PsychroErrorKind.NoConvergence,
                4 => PsychroErrorKind.NonFinite,
                6 => PsychroErrorKind.BadStdDev,
                7 => PsychroErrorKind.BadCorrelation,
                8 => PsychroErrorKind.Unavailable,
                _ => PsychroErrorKind.Unknown,
            };
        if (kind == PsychroErrorKind.BadStdDev)
        {
            name = name is null ? "std_dev" : "std_dev of " + name;
        }

        return new PsychroException(kind, function, name is null ? -1 : index, name);
    }

    internal static PsychroException Unavailable(string function, string output, string reason) =>
        new(PsychroErrorKind.Unavailable, function, $"unavailable in {function}: output {output}: {reason}");

    internal static PsychroException BadArgument(string function, PsychroErrorKind kind, string what) =>
        new(kind, function, $"{KindText(kind)} in {function}: {what}");

    private static string KindText(PsychroErrorKind kind) => kind switch
    {
        PsychroErrorKind.OutOfRange => "out_of_range",
        PsychroErrorKind.InconsistentInputs => "inconsistent_inputs",
        PsychroErrorKind.NoConvergence => "no_convergence",
        PsychroErrorKind.NonFinite => "non_finite",
        PsychroErrorKind.NullOutput => "null_output",
        PsychroErrorKind.BadStdDev => "bad_std_dev",
        PsychroErrorKind.BadCorrelation => "bad_correlation",
        PsychroErrorKind.Unavailable => "unavailable",
        _ => "unknown",
    };

    private static string Describe(PsychroErrorKind kind, string function, int inputIndex, string? inputName) =>
        inputName is null
            ? $"{KindText(kind)} in {function}"
            : $"{KindText(kind)} in {function}: input {inputName} (number {inputIndex})";
}
