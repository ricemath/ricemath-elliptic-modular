namespace RiceMath.EllipticModular;

/// <summary>The C struct of the same name.</summary>
public readonly record struct SnCnDn(double Sn, double Cn, double Dn);

/// <summary>The C struct of the same name.</summary>
public readonly record struct SnCnDnF32(float Sn, float Cn, float Dn);

/// <summary>The C struct of the same name.</summary>
public readonly record struct Complex(double Re, double Im);

/// <summary>The C struct of the same name.</summary>
public readonly record struct ComplexF32(float Re, float Im);

/// <summary>The C struct of the same name.</summary>
public readonly record struct SnCnDnComplex(Complex Sn, Complex Cn, Complex Dn);

/// <summary>The C struct of the same name.</summary>
public readonly record struct SnCnDnComplexF32(ComplexF32 Sn, ComplexF32 Cn, ComplexF32 Dn);

/// <summary>The C struct of the same name.</summary>
public readonly record struct Theta(Complex Theta1, Complex Theta2, Complex Theta3, Complex Theta4);

/// <summary>The C struct of the same name.</summary>
public readonly record struct ThetaF32(ComplexF32 Theta1, ComplexF32 Theta2, ComplexF32 Theta3, ComplexF32 Theta4);

/// <summary>The C struct of the same name.</summary>
public readonly record struct Reduced(Complex Tau, long A, long B, long C, long D, byte EtaRoot);

/// <summary>The C struct of the same name.</summary>
public readonly record struct ReducedF32(ComplexF32 Tau, long A, long B, long C, long D, byte EtaRoot);

/// <summary>The C struct of the same name.</summary>
public readonly record struct I128(ulong Lo, long Hi);

/// <summary>The C struct of the same name.</summary>
public readonly record struct Fraction(I128 Num, I128 Den);

/// <summary>The C struct of the same name.</summary>
public readonly record struct Point(int Infinity, ulong X, ulong Y);

/// <summary>The C struct of the same name.</summary>
public readonly record struct LValue(double Value, double TailBound);
