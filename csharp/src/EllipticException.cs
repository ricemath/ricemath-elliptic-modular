using System;
using System.Text;

namespace RiceMath.EllipticModular;

/// <summary>The error of a call that the C library rejected. It holds the error kind and the error detail.</summary>
public sealed class EllipticException : Exception
{
    private const uint HasExpected = 1;
    private const uint HasFound = 2;
    private const uint HasIndex = 4;
    private const uint HasExpectedValue = 8;
    private const uint HasFoundValue = 16;

    internal EllipticException(ErrorKind kind, int? position, string field, string reason, in NativeDetail detail)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = (detail.Set & HasExpected) != 0 ? detail.Expected : null;
        Found = (detail.Set & HasFound) != 0 ? detail.Found : null;
        Index = (detail.Set & HasIndex) != 0 ? detail.Index : null;
        ExpectedValue = (detail.Set & HasExpectedValue) != 0 ? detail.ExpectedValue : null;
        FoundValue = (detail.Set & HasFoundValue) != 0 ? detail.FoundValue : null;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the C argument that caused the error, or null when it has none.</summary>
    public int? Position { get; }

    /// <summary>Gets the name of the input that caused the error, or an empty text.</summary>
    public string Field { get; }

    /// <summary>Gets the reason of the error, or an empty text.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count, when the library set it.</summary>
    public ulong? Expected { get; }

    /// <summary>Gets the found count, when the library set it.</summary>
    public ulong? Found { get; }

    /// <summary>Gets the index, when the library set it.</summary>
    public ulong? Index { get; }

    /// <summary>Gets the expected value, when the library set it.</summary>
    public double? ExpectedValue { get; }

    /// <summary>Gets the found value, when the library set it.</summary>
    public double? FoundValue { get; }

    internal static EllipticException FromNative(int code, in NativeDetail detail)
    {
        int rawKind = Native.ErrorKind(code);
        ErrorKind kind = rawKind is >= 1 and <= 10 ? (ErrorKind)rawKind : ErrorKind.UnknownError;
        int pos = (code >> 8) - 1;
        ReadOnlySpan<byte> field = detail.Field;
        ReadOnlySpan<byte> reason = detail.Reason;
        return new EllipticException(kind, pos >= 0 ? pos : null, Text(field), Text(reason), in detail);
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        return kind + (field.Length == 0 ? string.Empty : " at " + field) + (reason.Length == 0 ? string.Empty : ": " + reason);
    }
}
