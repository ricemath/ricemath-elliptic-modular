using System;
using System.Collections.Generic;
using System.Globalization;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

/// <summary>An output with its standard deviation, its warnings and its gradient. An output can be unavailable.</summary>
public sealed class Uncertain
{
    private readonly double value;
    private readonly double stdDev;
    private readonly string? reason;

    internal Uncertain(double value, double stdDev, string? reason, IReadOnlyList<Warning> warnings, double[] gradient)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.reason = reason;
        Warnings = warnings;
        Gradient = gradient;
    }

    /// <summary>Gets a value that tells if the output has a value and a standard deviation.</summary>
    public bool IsAvailable => reason is null;

    /// <summary>Gets the reason why the output is unavailable, or null.</summary>
    public string? Reason => reason;

    /// <summary>Gets the value. It has the bits of the plain result.</summary>
    /// <exception cref="EllipticException">The output is unavailable (kind <see cref="ErrorKind.Unavailable"/>).</exception>
    public double Value => IsAvailable ? value : throw UncertainSupport.Unavailable(reason!);

    /// <summary>Gets the standard deviation, in the unit of the value.</summary>
    /// <exception cref="EllipticException">The output is unavailable (kind <see cref="ErrorKind.Unavailable"/>).</exception>
    public double StdDev => IsAvailable ? stdDev : throw UncertainSupport.Unavailable(reason!);

    /// <summary>Gets the warnings. The list is empty when there is none.</summary>
    public IReadOnlyList<Warning> Warnings { get; }

    /// <summary>Gets the partial derivatives of this output, in the order of the inputs.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Shows the value, the standard deviation and the warnings, or the reason.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "NaN +/- NaN (unavailable: " + reason + ")";
        }

        string text = string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}");
        if (Warnings.Count > 0)
        {
            text += " (warning: " + string.Join("; ", Warnings) + ")";
        }

        return text;
    }
}

/// <summary>The three outputs of the Jacobi function sn, cn, dn with an uncertainty.</summary>
/// <param name="Sn">The output sn.</param>
/// <param name="Cn">The output cn.</param>
/// <param name="Dn">The output dn.</param>
public readonly record struct SnCnDnUncertain(Uncertain Sn, Uncertain Cn, Uncertain Dn);

internal static class UncertainSupport
{
    private const int NearLimitKind = 1;
    private const int UnavailableKind = 2;

    internal static EllipticException BadStdDev()
    {
        NativeDetail detail = default;
        return new EllipticException(ErrorKind.BadStdDev, null, "std_dev", "std_dev is negative, infinite or NaN", in detail);
    }

    internal static EllipticException Unavailable(string reason)
    {
        NativeDetail detail = default;
        return new EllipticException(ErrorKind.Unavailable, null, string.Empty, reason, in detail);
    }

    internal static void CheckLengths(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, int inputs)
    {
        NativeDetail detail = default;
        if (value.Length != inputs || stdDev.Length != inputs)
        {
            throw new EllipticException(ErrorKind.InvalidInput, null, "value", "needs " + inputs.ToString(CultureInfo.InvariantCulture) + " values and standard deviations", in detail);
        }

        if (!corr.IsEmpty && corr.Length != inputs * inputs)
        {
            throw new EllipticException(ErrorKind.BadCorrelation, null, "corr", "needs " + (inputs * inputs).ToString(CultureInfo.InvariantCulture) + " values (n x n, row-major) or none", in detail);
        }
    }

    /// <summary>A reference to the first element, or a null reference for an empty span (the C library then uses the identity).</summary>
    /// <param name="span">The span.</param>
    /// <returns>The reference.</returns>
    internal static ref readonly double Optional(ReadOnlySpan<double> span)
    {
        if (span.IsEmpty)
        {
            return ref Unsafe.NullRef<double>();
        }

        return ref MemoryMarshal.GetReference(span);
    }

    internal static Uncertain[] Build(string[] inputs, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<int> note, ReadOnlySpan<double> grad)
    {
        var result = new Uncertain[value.Length];
        int n = inputs.Length;
        for (int k = 0; k < result.Length; k++)
        {
            int kind = note[k] & 255;
            int pos = (note[k] >> 8) - 1;
            string name = pos >= 0 && pos < n ? inputs[pos] : string.Empty;
            string? reason = null;
            var warnings = new List<Warning>();
            if (kind == UnavailableKind)
            {
                reason = "the result jumps across a seam near input " + name + "; value and std_dev are NaN";
            }
            else if (kind == NearLimitKind)
            {
                warnings.Add(new Warning(Warning.NearLimit, name));
            }

            result[k] = new Uncertain(value[k], stdDev[k], reason, warnings, grad.Slice(k * n, n).ToArray());
        }

        return result;
    }
}
