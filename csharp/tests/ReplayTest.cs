using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Replays the value and reduction tables of tests/fixtures against the C# methods.</summary>
internal static class ReplayTest
{
    private static double Num(string s)
    {
        switch (s.ToLowerInvariant())
        {
            case "nan":
                return double.NaN;
            case "inf":
                return double.PositiveInfinity;
            case "-inf":
                return double.NegativeInfinity;
            default:
                return double.Parse(s, CultureInfo.InvariantCulture);
        }
    }

    private static double Hypot(double x, double y)
    {
        double m = Math.Max(Math.Abs(x), Math.Abs(y));
        if (m == 0.0 || double.IsNaN(m) || double.IsInfinity(m))
        {
            return m;
        }

        return m * Math.Sqrt(Math.Pow(x / m, 2) + Math.Pow(y / m, 2));
    }

    private static double Opt(string s) => s == "-" ? 0.0 : Num(s);

    private static double[] Parts(Complex z) => new[] { z.Re, z.Im };

    private static double[] Parts(ComplexF32 z) => new double[] { z.Re, z.Im };

    private static double[] Real(double x) => new[] { x, 0.0 };

    private static double[] Call64(string f, double a, double ai, double b, double bi)
    {
        var z = new Complex(a, ai);
        var q = new Complex(b, bi);
        return f switch
        {
            "ellipk" => Real(Elliptic.Ellipk(a)),
            "ellipe" => Real(Elliptic.Ellipe(a)),
            "nome" => Real(Elliptic.Nome(a)),
            "parameter_from_nome" => Real(Elliptic.ParameterFromNome(a)),
            "jacobi_sn" => Real(Elliptic.JacobiSn(a, b)),
            "jacobi_cn" => Real(Elliptic.JacobiCn(a, b)),
            "jacobi_dn" => Real(Elliptic.JacobiDn(a, b)),
            "jacobi_am" => Real(Elliptic.JacobiAm(a, b)),
            "jacobi_sn_complex" => Parts(Elliptic.JacobiSnComplex(z, b)),
            "jacobi_cn_complex" => Parts(Elliptic.JacobiCnComplex(z, b)),
            "jacobi_dn_complex" => Parts(Elliptic.JacobiDnComplex(z, b)),
            "theta1" => Parts(Elliptic.Theta1(z, q)),
            "theta2" => Parts(Elliptic.Theta2(z, q)),
            "theta3" => Parts(Elliptic.Theta3(z, q)),
            "theta4" => Parts(Elliptic.Theta4(z, q)),
            "dedekind_eta" => Parts(Elliptic.DedekindEta(z)),
            "eisenstein_e4" => Parts(Elliptic.EisensteinE4(z)),
            "eisenstein_e6" => Parts(Elliptic.EisensteinE6(z)),
            "modular_discriminant" => Parts(Elliptic.ModularDiscriminant(z)),
            "klein_j" => Parts(Elliptic.KleinJ(z)),
            _ => throw new InvalidOperationException("unknown fixture function " + f),
        };
    }

    private static double[] Call32(string f, double a, double ai, double b, double bi)
    {
        float fa = (float)a;
        float fb = (float)b;
        var z = new ComplexF32(fa, (float)ai);
        var q = new ComplexF32(fb, (float)bi);
        return f switch
        {
            "ellipk" => Real(Elliptic.Ellipk(fa)),
            "ellipe" => Real(Elliptic.Ellipe(fa)),
            "nome" => Real(Elliptic.Nome(fa)),
            "parameter_from_nome" => Real(Elliptic.ParameterFromNome(fa)),
            "jacobi_sn" => Real(Elliptic.JacobiSn(fa, fb)),
            "jacobi_cn" => Real(Elliptic.JacobiCn(fa, fb)),
            "jacobi_dn" => Real(Elliptic.JacobiDn(fa, fb)),
            "jacobi_am" => Real(Elliptic.JacobiAm(fa, fb)),
            "jacobi_sn_complex" => Parts(Elliptic.JacobiSnComplex(z, fb)),
            "jacobi_cn_complex" => Parts(Elliptic.JacobiCnComplex(z, fb)),
            "jacobi_dn_complex" => Parts(Elliptic.JacobiDnComplex(z, fb)),
            "theta1" => Parts(Elliptic.Theta1(z, q)),
            "theta2" => Parts(Elliptic.Theta2(z, q)),
            "theta3" => Parts(Elliptic.Theta3(z, q)),
            "theta4" => Parts(Elliptic.Theta4(z, q)),
            "dedekind_eta" => Parts(Elliptic.DedekindEta(z)),
            "eisenstein_e4" => Parts(Elliptic.EisensteinE4(z)),
            "eisenstein_e6" => Parts(Elliptic.EisensteinE6(z)),
            "modular_discriminant" => Parts(Elliptic.ModularDiscriminant(z)),
            "klein_j" => Parts(Elliptic.KleinJ(z)),
            _ => throw new InvalidOperationException("unknown fixture function " + f),
        };
    }

    private static bool ErrorMatches(EllipticException e, string expected)
    {
        string[] p = expected.Split(':', 2);
        ErrorKind kind = p[0] switch
        {
            "NoValue" => ErrorKind.NoValue,
            "InvalidInput" => ErrorKind.InvalidInput,
            "Unsupported" => ErrorKind.Unsupported,
            _ => throw new InvalidOperationException("unknown error " + expected),
        };
        return e.Kind == kind && (p.Length < 2 || p[1] == e.Field);
    }

    private static List<string[]> Rows(string file)
    {
        var rows = new List<string[]>();
        bool header = true;
        foreach (string line in File.ReadAllLines(file))
        {
            if (line.Length == 0 || line.StartsWith('#'))
            {
                continue;
            }

            if (header)
            {
                header = false;
                continue;
            }

            rows.Add(line.Split('\t'));
        }

        return rows;
    }

    private static int Values(string file, bool f32, List<string> failures)
    {
        double eps = Math.ScaleB(1.0, f32 ? -23 : -52);
        int count = 0;
        foreach (string[] r in Rows(file))
        {
            count++;
            string label = Path.GetFileName(file) + ": " + string.Join(' ', r);
            string err = r[10];
            try
            {
                double[] y = f32 ? Call32(r[0], Opt(r[1]), Opt(r[2]), Opt(r[3]), Opt(r[4])) : Call64(r[0], Opt(r[1]), Opt(r[2]), Opt(r[3]), Opt(r[4]));
                if (err != "-")
                {
                    failures.Add(label + " should fail with " + err);
                    continue;
                }

                double dist = Hypot(y[0] - Num(r[5]), y[1] - Opt(r[6]));
                if (!(dist <= Num(r[8]) * eps * Num(r[7])))
                {
                    failures.Add(label + " got " + y[0] + " " + y[1]);
                }
            }
            catch (EllipticException e)
            {
                if (err == "-" || !ErrorMatches(e, err))
                {
                    failures.Add(label + " threw " + e.Message);
                }
            }
        }

        return count;
    }

    private static int Reductions(string file, bool f32, List<string> failures)
    {
        double eps = Math.ScaleB(1.0, f32 ? -23 : -52);
        int count = 0;
        foreach (string[] r in Rows(file))
        {
            count++;
            string label = Path.GetFileName(file) + ": " + string.Join(' ', r);
            try
            {
                double tre = Num(r[0]);
                double tim = Num(r[1]);
                double[] t;
                long a, b, c, d;
                int root;
                if (f32)
                {
                    ReducedF32 x = Elliptic.ReduceTau(new ComplexF32((float)tre, (float)tim));
                    t = Parts(x.Tau);
                    (a, b, c, d, root) = (x.A, x.B, x.C, x.D, x.EtaRoot);
                    ComplexF32 fac = Elliptic.AutomorphyFactor(x, new ComplexF32((float)tre, (float)tim));
                    if (float.IsNaN(fac.Re))
                    {
                        failures.Add(label + " automorphy factor is NaN");
                    }
                }
                else
                {
                    Reduced x = Elliptic.ReduceTau(new Complex(tre, tim));
                    t = Parts(x.Tau);
                    (a, b, c, d, root) = (x.A, x.B, x.C, x.D, x.EtaRoot);
                    Complex fac = Elliptic.AutomorphyFactor(x, new Complex(tre, tim));
                    double re = (c * tre) + d;
                    double im = c * tim;
                    if (Math.Sqrt(Math.Pow(fac.Re - re, 2) + Math.Pow(fac.Im - im, 2)) > 1e-9 * (1 + Math.Abs(c * tre)))
                    {
                        failures.Add(label + " automorphy factor " + fac);
                    }
                }

                if (r[12] != "-")
                {
                    failures.Add(label + " should fail with " + r[12]);
                    continue;
                }

                double dist = Hypot(t[0] - Num(r[2]), t[1] - Num(r[3]));
                if (!(dist <= Num(r[10]) * eps * Num(r[9])))
                {
                    failures.Add(label + " got " + t[0] + " " + t[1]);
                }

                if ((a * d) - (b * c) != 1)
                {
                    failures.Add(label + " determinant is not 1");
                }

                if (r[11] == "1" && (a != long.Parse(r[4], CultureInfo.InvariantCulture) || b != long.Parse(r[5], CultureInfo.InvariantCulture)
                    || c != long.Parse(r[6], CultureInfo.InvariantCulture) || d != long.Parse(r[7], CultureInfo.InvariantCulture)
                    || root != int.Parse(r[8], CultureInfo.InvariantCulture)))
                {
                    failures.Add(label + " matrix differs");
                }
            }
            catch (EllipticException e)
            {
                if (r[12] == "-")
                {
                    failures.Add(label + " threw " + e.Message);
                }
            }
        }

        return count;
    }

    internal static string FixtureDir() => Environment.GetEnvironmentVariable("RICEMATH_FIXTURES") ?? "tests/fixtures";

    /// <summary>Replays all four tables and returns the number of rows.</summary>
    internal static int Run(List<string> failures)
    {
        string dir = FixtureDir();
        int n = Values(Path.Combine(dir, "values.tsv"), false, failures);
        n += Values(Path.Combine(dir, "values_f32.tsv"), true, failures);
        n += Reductions(Path.Combine(dir, "reduce.tsv"), false, failures);
        n += Reductions(Path.Combine(dir, "reduce_f32.tsv"), true, failures);
        if (n < 1000)
        {
            failures.Add("too few rows replayed: " + n);
        }

        return n;
    }
}
