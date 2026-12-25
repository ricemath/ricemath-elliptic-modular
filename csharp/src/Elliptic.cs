using System;
using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

/// <summary>The functions of the library. Each call is thread safe and keeps no state.</summary>
public static class Elliptic
{
    /// <summary>The complete elliptic integral of the first kind <c>K(m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipk(double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.Ellipk(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The complete elliptic integral of the first kind <c>K(m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipk(float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllipkF32(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The complete elliptic integral of the second kind <c>E(m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipe(double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.Ellipe(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The complete elliptic integral of the second kind <c>E(m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipe(float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllipeF32(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The elliptic nome <c>q(m) = exp(-pi K(1 - m) / K(m))</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Nome(double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.Nome(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The elliptic nome <c>q(m) = exp(-pi K(1 - m) / K(m))</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Nome(float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.NomeF32(m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The parameter <c>m(q) = (theta2(0, q) / theta3(0, q))^4</c> of an elliptic nome.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None ParameterFromNome(double q, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.ParameterFromNome(q, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The parameter <c>m(q) = (theta2(0, q) / theta3(0, q))^4</c> of an elliptic nome.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None ParameterFromNome(float q, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.ParameterFromNomeF32(q, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>sn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiSn(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSn(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>sn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiSn(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>cn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiCn(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCn(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>cn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiCn(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCnF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>dn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiDn(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDn(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic function <c>dn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiDn(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDnF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi amplitude <c>am(u | m)</c>, continuous in <c>u</c> (<c>am(u + 2 K(m)) = am(u) + pi</c>).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiAm(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiAm(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi amplitude <c>am(u | m)</c>, continuous in <c>u</c> (<c>am(u + 2 K(m)) = am(u) + pi</c>).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiAm(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiAmF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic functions <c>sn(u | m)</c>, <c>cn(u | m)</c> and <c>dn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDn JacobiSnCnDn(double u, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDn(u, m, out SnCnDn result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Jacobi elliptic functions <c>sn(u | m)</c>, <c>cn(u | m)</c> and <c>dn(u | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDnF32 JacobiSnCnDn(float u, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnF32(u, m, out SnCnDnF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>sn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex JacobiSnComplex(Complex z, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnComplex(z, m, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>sn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 JacobiSnComplex(ComplexF32 z, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnComplexF32(z, m, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>cn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex JacobiCnComplex(Complex z, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCnComplex(z, m, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>cn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 JacobiCnComplex(ComplexF32 z, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCnComplexF32(z, m, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>dn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex JacobiDnComplex(Complex z, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDnComplex(z, m, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>dn(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 JacobiDnComplex(ComplexF32 z, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDnComplexF32(z, m, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>(sn, cn, dn)(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDnComplex JacobiSnCnDnComplex(Complex z, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnComplex(z, m, out SnCnDnComplex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Complex Jacobi <c>(sn, cn, dn)(z | m)</c>, with <c>m = k^2</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDnComplexF32 JacobiSnCnDnComplex(ComplexF32 z, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnComplexF32(z, m, out SnCnDnComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta1 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta1(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta1(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta1 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta1(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta1F32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta2 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta2(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta2(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta2 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta2(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta2F32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta3 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta3(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta3(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta3 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta3(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta3F32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta4 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta4(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta4(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi theta4 with nome <c>q = exp(i pi tau)</c> and principal <c>q^(1/4)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta4(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta4F32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Dedekind eta, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex DedekindEta(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.DedekindEta(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Dedekind eta, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 DedekindEta(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.DedekindEtaF32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Quasi-modular Eisenstein E2, using <c>q = exp(2 pi i tau)</c> in its series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex EisensteinE2(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE2(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Quasi-modular Eisenstein E2, using <c>q = exp(2 pi i tau)</c> in its series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 EisensteinE2(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE2F32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Eisenstein E4, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex EisensteinE4(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE4(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Eisenstein E4, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 EisensteinE4(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE4F32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Eisenstein E6, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex EisensteinE6(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE6(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Eisenstein E6, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 EisensteinE6(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.EisensteinE6F32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Modular discriminant, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex ModularDiscriminant(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.ModularDiscriminant(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Modular discriminant, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 ModularDiscriminant(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.ModularDiscriminantF32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Klein j, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex KleinJ(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.KleinJ(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Klein j, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 KleinJ(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.KleinJF32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass g2 for periods 1 and tau, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassG2(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassG2(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass g2 for periods 1 and tau, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassG2(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassG2F32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass g3 for periods 1 and tau, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassG3(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassG3(tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass g3 for periods 1 and tau, using <c>q = exp(2 pi i tau)</c> in modular q-series.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassG3(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassG3F32(tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass p for periods 1 and tau; modular q-series use <c>exp(2 pi i tau)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassP(Complex z, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassP(z, tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass p for periods 1 and tau; modular q-series use <c>exp(2 pi i tau)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassP(ComplexF32 z, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassPF32(z, tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass p prime for periods 1 and tau; modular q-series use <c>exp(2 pi i tau)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassPPrime(Complex z, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassPPrime(z, tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass p prime for periods 1 and tau; modular q-series use <c>exp(2 pi i tau)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassPPrime(ComplexF32 z, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassPPrimeF32(z, tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Reduce the period ratio tau to the modular fundamental domain.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Reduced ReduceTau(Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.ReduceTau(tau, out Reduced result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Reduce the period ratio tau to the modular fundamental domain.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ReducedF32 ReduceTau(ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.ReduceTauF32(tau, out ReducedF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The factor <c>c tau + d</c> at the original period ratio tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex AutomorphyFactor(Reduced r, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.AutomorphyFactor(in r, tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The factor <c>c tau + d</c> at the original period ratio tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 AutomorphyFactor(ReducedF32 r, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.AutomorphyFactorF32(in r, tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric first-kind integral <c>RF(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRf(double x, double y, double z, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRf(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric first-kind integral <c>RF(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRf(float x, float y, float z, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRfF32(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric second-kind integral <c>RD(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRd(double x, double y, double z, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRd(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric second-kind integral <c>RD(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRd(float x, float y, float z, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRdF32(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson degenerate integral <c>RC(x, y)</c>, with the principal value for negative y.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRc(double x, double y, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRc(x, y, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson degenerate integral <c>RC(x, y)</c>, with the principal value for negative y.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRc(float x, float y, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRcF32(x, y, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the first kind <c>F(phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipf(double phi, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.Ellipf(phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the first kind <c>F(phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellipf(float phi, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllipfF32(phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the second kind <c>E(phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None EllipeIncomplete(double phi, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.EllipeIncomplete(phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the second kind <c>E(phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None EllipeIncomplete(float phi, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllipeIncompleteF32(phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric third-kind integral <c>RJ(x, y, z, p)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRj(double x, double y, double z, double p, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRj(x, y, z, p, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric third-kind integral <c>RJ(x, y, z, p)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRj(float x, float y, float z, float p, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRjF32(x, y, z, p, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric integral <c>RG(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRg(double x, double y, double z, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRg(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Carlson symmetric integral <c>RG(x, y, z)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CarlsonRg(float x, float y, float z, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.CarlsonRgF32(x, y, z, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The complete elliptic integral of the third kind <c>Pi(n | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellippi(double n, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.Ellippi(n, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The complete elliptic integral of the third kind <c>Pi(n | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None Ellippi(float n, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllippiF32(n, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the third kind <c>Pi(n; phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None EllippiIncomplete(double n, double phi, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.EllippiIncomplete(n, phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The incomplete elliptic integral of the third kind <c>Pi(n; phi | m)</c>.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None EllippiIncomplete(float n, float phi, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.EllippiIncompleteF32(n, phi, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi sn, cn, dn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDn JacobiSnCnDnAnyM(double u, double m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnAnyM(u, m, out SnCnDn result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi sn, cn, dn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static SnCnDnF32 JacobiSnCnDnAnyM(float u, float m)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnCnDnAnyMF32(u, m, out SnCnDnF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi sn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiSnAnyM(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnAnyM(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi sn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiSnAnyM(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiSnAnyMF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi cn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiCnAnyM(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCnAnyM(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi cn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiCnAnyM(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiCnAnyMF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi dn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiDnAnyM(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDnAnyM(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi dn for every finite parameter m.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiDnAnyM(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiDnAnyMF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi sn, in [-K, K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArcsn(double x, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArcsn(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi sn, in [-K, K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArcsn(float x, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArcsnF32(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi cn, in [0, 2K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArccn(double x, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArccn(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi cn, in [0, 2K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArccn(float x, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArccnF32(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi dn, in [0, K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArcdn(double x, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArcdn(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Principal inverse Jacobi dn, in [0, K].</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiArcdn(float x, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiArcdnF32(x, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi epsilon E(am(u | m) | m).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiEpsilon(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiEpsilon(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi epsilon E(am(u | m) | m).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiEpsilon(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiEpsilonF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi zeta: epsilon minus u E(m)/K(m).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiZeta(double u, double m, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiZeta(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Jacobi zeta: epsilon minus u E(m)/K(m).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None JacobiZeta(float u, float m, Span<float> out)
    {
        NativeDetail detail = default;
        int code = Native.JacobiZetaF32(u, m, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta1, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta1Prime(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta1Prime(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta1, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta1Prime(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta1PrimeF32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta2, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta2Prime(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta2Prime(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta2, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta2Prime(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta2PrimeF32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta3, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta3Prime(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta3Prime(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta3, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta3Prime(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta3PrimeF32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta4, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex Theta4Prime(Complex z, Complex q)
    {
        NativeDetail detail = default;
        int code = Native.Theta4Prime(z, q, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The z derivative of theta4, with nome modulus at most 0.6.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 Theta4Prime(ComplexF32 z, ComplexF32 q)
    {
        NativeDetail detail = default;
        int code = Native.Theta4PrimeF32(z, q, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Four theta values with continuous tau phase and modular transformation.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Theta ThetaTau(Complex z, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.ThetaTau(z, tau, out Theta result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Four theta values with continuous tau phase and modular transformation.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ThetaF32 ThetaTau(ComplexF32 z, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.ThetaTauF32(z, tau, out ThetaF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass zeta for periods 1 and tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassZeta(Complex z, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassZeta(z, tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass zeta for periods 1 and tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassZeta(ComplexF32 z, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassZetaF32(z, tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass sigma for periods 1 and tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Complex WeierstrassSigma(Complex z, Complex tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassSigma(z, tau, out Complex result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Weierstrass sigma for periods 1 and tau.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static ComplexF32 WeierstrassSigma(ComplexF32 z, ComplexF32 tau)
    {
        NativeDetail detail = default;
        int code = Native.WeierstrassSigmaF32(z, tau, out ComplexF32 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The discriminant of y^2 = x^3 + a x + b (exact).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static I128 CurveDiscriminant(long a, long b)
    {
        NativeDetail detail = default;
        int code = Native.CurveDiscriminant(a, b, out I128 result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The j-invariant as a double.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CurveJInvariant(long a, long b, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.CurveJInvariant(a, b, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The j-invariant as a reduced fraction.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Fraction CurveJInvariantFraction(long a, long b)
    {
        NativeDetail detail = default;
        int code = Native.CurveJInvariantFraction(a, b, out Fraction result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>1 when the point is on the curve over F_p.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CurveIsOnCurve(long a, long b, ulong p, Point pt, Span<int> out)
    {
        NativeDetail detail = default;
        int code = Native.CurveIsOnCurve(a, b, p, pt, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The negative of a point.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Point CurveNeg(long a, long b, ulong p, Point pt)
    {
        NativeDetail detail = default;
        int code = Native.CurveNeg(a, b, p, pt, out Point result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The sum of two points.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Point CurveAdd(long a, long b, ulong p, Point p1, Point p2)
    {
        NativeDetail detail = default;
        int code = Native.CurveAdd(a, b, p, p1, p2, out Point result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>Twice a point.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Point CurveDouble(long a, long b, ulong p, Point pt)
    {
        NativeDetail detail = default;
        int code = Native.CurveDouble(a, b, p, pt, out Point result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The point k P.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static Point CurveScalarMul(long a, long b, ulong p, Point pt, ulong k)
    {
        NativeDetail detail = default;
        int code = Native.CurveScalarMul(a, b, p, pt, k, out Point result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The number of points over F_p; work has work_len values.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CurvePointCount(long a, long b, ulong p, Span<ulong> work, Span<ulong> out)
    {
        NativeDetail detail = default;
        int code = Native.CurvePointCount(a, b, p, work, (nuint)work.Length, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The number of points over F_p by the Legendre sum.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CurvePointCountLegendre(long a, long b, ulong p, Span<ulong> out)
    {
        NativeDetail detail = default;
        int code = Native.CurvePointCountLegendre(a, b, p, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The number of points over F_p by baby and giant steps.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None CurvePointCountBsgs(long a, long b, ulong p, Span<ulong> work, Span<ulong> out)
    {
        NativeDetail detail = default;
        int code = Native.CurvePointCountBsgs(a, b, p, work, (nuint)work.Length, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Frobenius trace p + 1 - count.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None FrobeniusTrace(ulong p, ulong count, Span<long> out)
    {
        NativeDetail detail = default;
        int code = Native.FrobeniusTrace(p, count, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Sato-Tate angle acos(a_p / (2 sqrt p)).</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None SatoTateAngle(long a_p, ulong p, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.SatoTateAngle(a_p, p, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The Euler factor at s; good is 0 or 1.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None EulerFactor(long a_p, ulong p, int good, double s, Span<double> out)
    {
        NativeDetail detail = default;
        int code = Native.EulerFactor(a_p, p, good, s, out, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The constant curve point count work len of the C library.</summary>
    /// <returns>The value.</returns>
    public static ulong CurvePointCountWorkLen(ulong p) => (ulong)Native.CurvePointCountWorkLen(p);

    /// <summary>1 when n is prime, else 0.</summary>
    /// <returns>True when the C function returns a value other than 0.</returns>
    public static bool CurveIsPrime(ulong n) => Native.CurveIsPrime(n) != 0;

    /// <summary>L-series coefficients a(1) to a(n) from the traces ap; bad[i] is 0 or 1.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static None LCoefficients(ReadOnlySpan<long> ap, ReadOnlySpan<byte> bad, Span<long> out)
    {
        if (bad.Length < ap.Length)
        {
            throw new ArgumentException("bad is shorter than ap.");
        }

        NativeDetail detail = default;
        int code = Native.LCoefficients(ap, bad, (nuint)ap.Length, out, (nuint)out.Length, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The sum of a_n n^-s with a bound of the rest.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static LValue LSeries(ReadOnlySpan<long> coeffs, double s)
    {
        NativeDetail detail = default;
        int code = Native.LSeries(coeffs, (nuint)coeffs.Length, s, out LValue result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The L-series value at 1 from the conductor and the root number.</summary>
    /// <exception cref="EllipticException">The library rejected the input.</exception>
    public static LValue LValueAt1(ReadOnlySpan<long> coeffs, ulong conductor, int root_number)
    {
        NativeDetail detail = default;
        int code = Native.LValueAt1(coeffs, (nuint)coeffs.Length, conductor, root_number, out LValue result, ref detail);
        if (code != 0)
        {
            throw EllipticException.FromNative(code, in detail);
        }

        return result;
    }

    /// <summary>The constant theta q max of the C library.</summary>
    /// <returns>The value.</returns>
    public static double ThetaQMax() => Native.ThetaQMax();

    /// <summary>The constant reduce max steps of the C library.</summary>
    /// <returns>The value.</returns>
    public static ulong ReduceMaxSteps() => (ulong)Native.ReduceMaxSteps();

    /// <summary>The version text of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

}
