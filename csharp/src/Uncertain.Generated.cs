using System;
using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

public static partial class Elliptic
{
    /// <summary>K(m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllipkPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 1);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[1];
        NativeDetail detail = default;
        int code = Native.EllipkPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>K(m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain Ellipk(Measured m)
    {
        Uncertain[] r = EllipkPropagate([m.Value], [m.StdDev]);
        return r[0];
    }

    /// <summary>E(m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllipePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 1);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[1];
        NativeDetail detail = default;
        int code = Native.EllipePropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>E(m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain Ellipe(Measured m)
    {
        Uncertain[] r = EllipePropagate([m.Value], [m.StdDev]);
        return r[0];
    }

    /// <summary>The elliptic nome with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] NomePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 1);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[1];
        NativeDetail detail = default;
        int code = Native.NomePropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>The elliptic nome with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain Nome(Measured m)
    {
        Uncertain[] r = NomePropagate([m.Value], [m.StdDev]);
        return r[0];
    }

    /// <summary>The parameter of a nome with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] ParameterFromNomePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 1);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[1];
        NativeDetail detail = default;
        int code = Native.ParameterFromNomePropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "q" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>The parameter of a nome with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="q">The measured input q.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain ParameterFromNome(Measured q)
    {
        Uncertain[] r = ParameterFromNomePropagate([q.Value], [q.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi sn(u | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiSnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiSnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi sn(u | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiSn(Measured u, Measured m)
    {
        Uncertain[] r = JacobiSnPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi cn(u | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiCnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiCnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi cn(u | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiCn(Measured u, Measured m)
    {
        Uncertain[] r = JacobiCnPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi dn(u | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiDnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiDnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi dn(u | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiDn(Measured u, Measured m)
    {
        Uncertain[] r = JacobiDnPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi am(u | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiAmPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiAmPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi am(u | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiAm(Measured u, Measured m)
    {
        Uncertain[] r = JacobiAmPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi (sn, cn, dn)(u | m) with standard deviations, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiSnCnDnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[3];
        Span<double> outStdDev = stackalloc double[3];
        Span<int> outNote = stackalloc int[3];
        Span<double> outGrad = stackalloc double[6];
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi (sn, cn, dn)(u | m) with standard deviations, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static SnCnDnUncertain JacobiSnCnDn(Measured u, Measured m)
    {
        Uncertain[] r = JacobiSnCnDnPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return new SnCnDnUncertain(r[0], r[1], r[2]);
    }

    /// <summary>Carlson RF(x, y, z) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] CarlsonRfPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 3);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[3];
        NativeDetail detail = default;
        int code = Native.CarlsonRfPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "y", "z" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Carlson RF(x, y, z) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="y">The measured input y.</param>
    /// <param name="z">The measured input z.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain CarlsonRf(Measured x, Measured y, Measured z)
    {
        Uncertain[] r = CarlsonRfPropagate([x.Value, y.Value, z.Value], [x.StdDev, y.StdDev, z.StdDev]);
        return r[0];
    }

    /// <summary>Carlson RD(x, y, z) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] CarlsonRdPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 3);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[3];
        NativeDetail detail = default;
        int code = Native.CarlsonRdPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "y", "z" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Carlson RD(x, y, z) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="y">The measured input y.</param>
    /// <param name="z">The measured input z.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain CarlsonRd(Measured x, Measured y, Measured z)
    {
        Uncertain[] r = CarlsonRdPropagate([x.Value, y.Value, z.Value], [x.StdDev, y.StdDev, z.StdDev]);
        return r[0];
    }

    /// <summary>Carlson RC(x, y) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] CarlsonRcPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.CarlsonRcPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "y" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Carlson RC(x, y) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="y">The measured input y.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain CarlsonRc(Measured x, Measured y)
    {
        Uncertain[] r = CarlsonRcPropagate([x.Value, y.Value], [x.StdDev, y.StdDev]);
        return r[0];
    }

    /// <summary>F(phi | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllipfPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.EllipfPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "phi", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>F(phi | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="phi">The measured input phi.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain Ellipf(Measured phi, Measured m)
    {
        Uncertain[] r = EllipfPropagate([phi.Value, m.Value], [phi.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>E(phi | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllipeIncompletePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.EllipeIncompletePropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "phi", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>E(phi | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="phi">The measured input phi.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain EllipeIncomplete(Measured phi, Measured m)
    {
        Uncertain[] r = EllipeIncompletePropagate([phi.Value, m.Value], [phi.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Carlson RJ(x, y, z, p) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] CarlsonRjPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 4);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[4];
        NativeDetail detail = default;
        int code = Native.CarlsonRjPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "y", "z", "p" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Carlson RJ(x, y, z, p) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="y">The measured input y.</param>
    /// <param name="z">The measured input z.</param>
    /// <param name="p">The measured input p.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain CarlsonRj(Measured x, Measured y, Measured z, Measured p)
    {
        Uncertain[] r = CarlsonRjPropagate([x.Value, y.Value, z.Value, p.Value], [x.StdDev, y.StdDev, z.StdDev, p.StdDev]);
        return r[0];
    }

    /// <summary>Carlson RG(x, y, z) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] CarlsonRgPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 3);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[3];
        NativeDetail detail = default;
        int code = Native.CarlsonRgPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "y", "z" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Carlson RG(x, y, z) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="y">The measured input y.</param>
    /// <param name="z">The measured input z.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain CarlsonRg(Measured x, Measured y, Measured z)
    {
        Uncertain[] r = CarlsonRgPropagate([x.Value, y.Value, z.Value], [x.StdDev, y.StdDev, z.StdDev]);
        return r[0];
    }

    /// <summary>Pi(n | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllippiPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.EllippiPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "n", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Pi(n | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="n">The measured input n.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain Ellippi(Measured n, Measured m)
    {
        Uncertain[] r = EllippiPropagate([n.Value, m.Value], [n.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Pi(n; phi | m) with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] EllippiIncompletePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 3);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[3];
        NativeDetail detail = default;
        int code = Native.EllippiIncompletePropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "n", "phi", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Pi(n; phi | m) with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="n">The measured input n.</param>
    /// <param name="phi">The measured input phi.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain EllippiIncomplete(Measured n, Measured phi, Measured m)
    {
        Uncertain[] r = EllippiIncompletePropagate([n.Value, phi.Value, m.Value], [n.StdDev, phi.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi (sn, cn, dn) for every finite m, with standard deviations, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiSnCnDnAnyMPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[3];
        Span<double> outStdDev = stackalloc double[3];
        Span<int> outNote = stackalloc int[3];
        Span<double> outGrad = stackalloc double[6];
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnAnyMPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi (sn, cn, dn) for every finite m, with standard deviations, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static SnCnDnUncertain JacobiSnCnDnAnyM(Measured u, Measured m)
    {
        Uncertain[] r = JacobiSnCnDnAnyMPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return new SnCnDnUncertain(r[0], r[1], r[2]);
    }

    /// <summary>Jacobi sn for every finite m, with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiSnAnyMPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiSnAnyMPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi sn for every finite m, with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiSnAnyM(Measured u, Measured m)
    {
        Uncertain[] r = JacobiSnAnyMPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi cn for every finite m, with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiCnAnyMPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiCnAnyMPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi cn for every finite m, with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiCnAnyM(Measured u, Measured m)
    {
        Uncertain[] r = JacobiCnAnyMPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi dn for every finite m, with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiDnAnyMPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiDnAnyMPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi dn for every finite m, with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiDnAnyM(Measured u, Measured m)
    {
        Uncertain[] r = JacobiDnAnyMPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Inverse Jacobi sn with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiArcsnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiArcsnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Inverse Jacobi sn with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiArcsn(Measured x, Measured m)
    {
        Uncertain[] r = JacobiArcsnPropagate([x.Value, m.Value], [x.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Inverse Jacobi cn with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiArccnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiArccnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Inverse Jacobi cn with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiArccn(Measured x, Measured m)
    {
        Uncertain[] r = JacobiArccnPropagate([x.Value, m.Value], [x.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Inverse Jacobi dn with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiArcdnPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiArcdnPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "x", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Inverse Jacobi dn with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="x">The measured input x.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiArcdn(Measured x, Measured m)
    {
        Uncertain[] r = JacobiArcdnPropagate([x.Value, m.Value], [x.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi epsilon with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiEpsilonPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiEpsilonPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi epsilon with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiEpsilon(Measured u, Measured m)
    {
        Uncertain[] r = JacobiEpsilonPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

    /// <summary>Jacobi zeta with a standard deviation, from arrays: one value and one standard deviation for each input, in the order of the plain method.</summary>
    /// <param name="value">The values of the inputs.</param>
    /// <param name="stdDev">The standard deviations of the inputs.</param>
    /// <param name="corr">The correlation matrix (n x n, row-major), or empty for the identity.</param>
    /// <returns>One result for each output, each with its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain[] JacobiZetaPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        UncertainSupport.CheckLengths(value, stdDev, corr, 2);
        Span<double> outValue = stackalloc double[1];
        Span<double> outStdDev = stackalloc double[1];
        Span<int> outNote = stackalloc int[1];
        Span<double> outGrad = stackalloc double[2];
        NativeDetail detail = default;
        int code = Native.JacobiZetaPropagate(
            in MemoryMarshal.GetReference(value),
            in MemoryMarshal.GetReference(stdDev),
            in UncertainSupport.Optional(corr),
            ref MemoryMarshal.GetReference(outValue),
            ref MemoryMarshal.GetReference(outStdDev),
            ref MemoryMarshal.GetReference(outNote),
            ref MemoryMarshal.GetReference(outGrad),
            ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return UncertainSupport.Build(new[] { "u", "m" }, outValue, outStdDev, outNote, outGrad);
    }

    /// <summary>Jacobi zeta with a standard deviation, with an uncertainty. Pass <c>Measured.Exact(x)</c> for an exact input.</summary>
    /// <param name="u">The measured input u.</param>
    /// <param name="m">The measured input m.</param>
    /// <returns>The result with its standard deviation, its warnings and its gradient.</returns>
    /// <exception cref="EllipticException">The library rejected the input, or no output is available.</exception>
    public static Uncertain JacobiZeta(Measured u, Measured m)
    {
        Uncertain[] r = JacobiZetaPropagate([u.Value, m.Value], [u.StdDev, m.StdDev]);
        return r[0];
    }

}
