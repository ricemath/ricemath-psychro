namespace RiceMath.Psychro;

/// <summary>The kind of an error that the C library reports.</summary>
public enum PsychroErrorKind
{
    /// <summary>An input is outside the range where the function is valid.</summary>
    OutOfRange,

    /// <summary>The inputs do not agree with each other.</summary>
    InconsistentInputs,

    /// <summary>An iterative solution did not converge.</summary>
    NoConvergence,

    /// <summary>An input is NaN or infinite.</summary>
    NonFinite,

    /// <summary>The C library reports a null output pointer.</summary>
    NullOutput,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev,

    /// <summary>A correlation matrix is not valid.</summary>
    BadCorrelation,

    /// <summary>An output is unavailable because of a jump at a formula seam.</summary>
    Unavailable,

    /// <summary>The C library reports a kind that this version does not know.</summary>
    Unknown,
}
