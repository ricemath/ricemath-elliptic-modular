namespace RiceMath.EllipticModular;

/// <summary>The kind of an error of the C library.</summary>
public enum ErrorKind
{
    /// <summary>An input is outside the domain of the function.</summary>
    InvalidInput = 1,

    /// <summary>The input is valid but this library does not support it.</summary>
    Unsupported = 2,

    /// <summary>The function has no finite value at the input.</summary>
    NoValue = 3,

    /// <summary>An iteration did not converge.</summary>
    NoConvergence = 4,

    /// <summary>A pointer given to the C library was null.</summary>
    NullPointer = 5,

    /// <summary>The C library caught an internal panic.</summary>
    Panic = 6,

    /// <summary>An error of a kind that this version does not know.</summary>
    UnknownError = 7,

    /// <summary>A standard deviation is negative, infinite or NaN.</summary>
    BadStdDev = 8,

    /// <summary>A correlation matrix is not valid.</summary>
    BadCorrelation = 9,

    /// <summary>No output of an uncertain call has a value and a standard deviation.</summary>
    Unavailable = 10,
}
