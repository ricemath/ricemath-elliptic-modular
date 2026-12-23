using System.Runtime.CompilerServices;

namespace RiceMath.EllipticModular;

/// <summary>Text field of 32 bytes in the C error detail.</summary>
[InlineArray(32)]
internal struct Bytes32
{
    private byte element;
}

/// <summary>Text field of 128 bytes in the C error detail.</summary>
[InlineArray(128)]
internal struct Bytes128
{
    private byte element;
}

/// <summary>The C struct <c>rm_elliptic_error_detail</c>.</summary>
internal struct NativeDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Bytes32 Field;
    public Bytes128 Reason;
}
