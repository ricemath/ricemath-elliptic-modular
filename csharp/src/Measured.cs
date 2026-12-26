namespace RiceMath.EllipticModular;

/// <summary>One input with an uncertainty: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation. 0 is an exact input. It must not be negative, infinite or NaN.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Makes an exact input: the standard deviation is 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number with the standard deviation 0.</returns>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Checks the standard deviation.</summary>
    /// <exception cref="EllipticException">The standard deviation is negative, infinite or NaN (kind <see cref="ErrorKind.BadStdDev"/>).</exception>
    public void Check()
    {
        if (!(StdDev >= 0.0 && !double.IsInfinity(StdDev)))
        {
            throw UncertainSupport.BadStdDev();
        }
    }
}

/// <summary>A note on a result that is not a failure: the nominal value is within 2 standard deviations of the limit of an input.</summary>
/// <param name="Kind">The kind of the warning, <c>near_limit</c>.</param>
/// <param name="Input">The name of the input.</param>
public readonly record struct Warning(string Kind, string Input)
{
    /// <summary>The kind text of a warning that an input is near the limit of its range.</summary>
    public const string NearLimit = "near_limit";

    /// <summary>Shows the kind and the input.</summary>
    /// <returns>The text <c>near_limit: m</c>.</returns>
    public override string ToString() => Kind + ": " + Input;
}
