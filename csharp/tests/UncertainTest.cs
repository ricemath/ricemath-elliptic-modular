using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Replays tests/data/uncertain_reference.tsv and checks the uncertain overloads, the warnings and the errors.</summary>
internal static class UncertainTest
{
    private static readonly double[] Sd = { 0.002, 0.004, 0.006, 0.008 };

    private static bool Same(double a, double b) => BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(b);

    private static double Plain(string f, double[] v) => f switch
    {
        "ellipk" => Elliptic.Ellipk(v[0]),
        "ellipe" => Elliptic.Ellipe(v[0]),
        "nome" => Elliptic.Nome(v[0]),
        "parameter_from_nome" => Elliptic.ParameterFromNome(v[0]),
        "jacobi_sn" => Elliptic.JacobiSn(v[0], v[1]),
        "jacobi_cn" => Elliptic.JacobiCn(v[0], v[1]),
        "jacobi_dn" => Elliptic.JacobiDn(v[0], v[1]),
        "jacobi_am" => Elliptic.JacobiAm(v[0], v[1]),
        "jacobi_sn_any_m" => Elliptic.JacobiSnAnyM(v[0], v[1]),
        "jacobi_cn_any_m" => Elliptic.JacobiCnAnyM(v[0], v[1]),
        "jacobi_dn_any_m" => Elliptic.JacobiDnAnyM(v[0], v[1]),
        "jacobi_arcsn" => Elliptic.JacobiArcsn(v[0], v[1]),
        "jacobi_arccn" => Elliptic.JacobiArccn(v[0], v[1]),
        "jacobi_arcdn" => Elliptic.JacobiArcdn(v[0], v[1]),
        "jacobi_epsilon" => Elliptic.JacobiEpsilon(v[0], v[1]),
        "jacobi_zeta" => Elliptic.JacobiZeta(v[0], v[1]),
        "ellipf" => Elliptic.Ellipf(v[0], v[1]),
        "ellipe_incomplete" => Elliptic.EllipeIncomplete(v[0], v[1]),
        "ellippi" => Elliptic.Ellippi(v[0], v[1]),
        "ellippi_incomplete" => Elliptic.EllippiIncomplete(v[0], v[1], v[2]),
        "carlson_rc" => Elliptic.CarlsonRc(v[0], v[1]),
        "carlson_rf" => Elliptic.CarlsonRf(v[0], v[1], v[2]),
        "carlson_rd" => Elliptic.CarlsonRd(v[0], v[1], v[2]),
        "carlson_rg" => Elliptic.CarlsonRg(v[0], v[1], v[2]),
        "carlson_rj" => Elliptic.CarlsonRj(v[0], v[1], v[2], v[3]),
        _ => throw new InvalidOperationException("unknown function " + f),
    };

    private static Uncertain Call(string f, Measured[] m) => f switch
    {
        "ellipk" => Elliptic.Ellipk(m[0]),
        "ellipe" => Elliptic.Ellipe(m[0]),
        "nome" => Elliptic.Nome(m[0]),
        "parameter_from_nome" => Elliptic.ParameterFromNome(m[0]),
        "jacobi_sn" => Elliptic.JacobiSn(m[0], m[1]),
        "jacobi_cn" => Elliptic.JacobiCn(m[0], m[1]),
        "jacobi_dn" => Elliptic.JacobiDn(m[0], m[1]),
        "jacobi_am" => Elliptic.JacobiAm(m[0], m[1]),
        "jacobi_sn_any_m" => Elliptic.JacobiSnAnyM(m[0], m[1]),
        "jacobi_cn_any_m" => Elliptic.JacobiCnAnyM(m[0], m[1]),
        "jacobi_dn_any_m" => Elliptic.JacobiDnAnyM(m[0], m[1]),
        "jacobi_arcsn" => Elliptic.JacobiArcsn(m[0], m[1]),
        "jacobi_arccn" => Elliptic.JacobiArccn(m[0], m[1]),
        "jacobi_arcdn" => Elliptic.JacobiArcdn(m[0], m[1]),
        "jacobi_epsilon" => Elliptic.JacobiEpsilon(m[0], m[1]),
        "jacobi_zeta" => Elliptic.JacobiZeta(m[0], m[1]),
        "ellipf" => Elliptic.Ellipf(m[0], m[1]),
        "ellipe_incomplete" => Elliptic.EllipeIncomplete(m[0], m[1]),
        "ellippi" => Elliptic.Ellippi(m[0], m[1]),
        "ellippi_incomplete" => Elliptic.EllippiIncomplete(m[0], m[1], m[2]),
        "carlson_rc" => Elliptic.CarlsonRc(m[0], m[1]),
        "carlson_rf" => Elliptic.CarlsonRf(m[0], m[1], m[2]),
        "carlson_rd" => Elliptic.CarlsonRd(m[0], m[1], m[2]),
        "carlson_rg" => Elliptic.CarlsonRg(m[0], m[1], m[2]),
        "carlson_rj" => Elliptic.CarlsonRj(m[0], m[1], m[2], m[3]),
        _ => throw new InvalidOperationException("unknown function " + f),
    };

    private static EllipticException? Catch(Action call)
    {
        try
        {
            call();
        }
        catch (EllipticException e)
        {
            return e;
        }

        return null;
    }

    private static int Replay(string path, List<string> failures)
    {
        int rows = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            var values = new List<double>();
            while (values.Count < 4 && double.TryParse(c[1 + values.Count], NumberStyles.Float, CultureInfo.InvariantCulture, out double x))
            {
                values.Add(x);
            }

            double[] v = values.ToArray();
            var m = new Measured[v.Length];
            double want = 0.0;
            for (int i = 0; i < v.Length; i++)
            {
                m[i] = new Measured(v[i], Sd[i]);
                double g = double.Parse(c[5 + i], CultureInfo.InvariantCulture);
                want += g * Sd[i] * g * Sd[i];
            }

            want = Math.Sqrt(want);
            string label = c[0] + " " + string.Join(' ', v);
            Uncertain r = Call(c[0], m);
            if (!Same(r.Value, Plain(c[0], v)))
            {
                failures.Add("uncertain: " + label + " value differs from the plain value in bits");
            }

            if (!(Math.Abs(r.StdDev - want) <= 1e-9 * want))
            {
                failures.Add("uncertain: " + label + " std_dev " + r.StdDev + " reference " + want);
            }

            if (r.Gradient.Count != v.Length)
            {
                failures.Add("uncertain: " + label + " gradient length");
            }

            rows++;
        }

        return rows;
    }

    /// <summary>Plain calls with double and float arguments compile and keep their types: no overload is ambiguous.</summary>
    private static void PlainCalls(List<string> failures)
    {
        double a = Elliptic.Ellipk(0.5);
        float b = Elliptic.Ellipk(0.5f);
        double c = Elliptic.JacobiSn(0.3, 0.5);
        float d = Elliptic.JacobiSn(0.3f, 0.5f);
        double e = Elliptic.CarlsonRf(1.0, 2.0, 3.0);
        float f = Elliptic.CarlsonRf(1.0f, 2.0f, 3.0f);
        if (!Same(a, Elliptic.Ellipk(0.5)) || b != (float)Elliptic.Ellipk(0.5f) || double.IsNaN(c + d + e + f))
        {
            failures.Add("uncertain: plain calls changed");
        }
    }

    private static void Behaviour(List<string> failures)
    {
        Uncertain exact = Elliptic.Ellipk(Measured.Exact(0.5));
        if (exact.StdDev != 0.0 || exact.Warnings.Count != 0 || !exact.IsAvailable || !Same(exact.Value, Elliptic.Ellipk(0.5)))
        {
            failures.Add("uncertain: an exact input gives std_dev 0 and the plain value");
        }

        Uncertain near = Elliptic.Ellipk(new Measured(0.99, 0.01));
        if (near.Warnings.Count != 1 || near.Warnings[0].Input != "m" || near.Warnings[0].Kind != "near_limit" || !near.ToString().Contains("near_limit: m", StringComparison.Ordinal))
        {
            failures.Add("uncertain: near_limit warning is " + near);
        }

        EllipticException? bad = Catch(() => Elliptic.Ellipk(new Measured(0.5, -1.0)));
        if (bad is null || bad.Kind != ErrorKind.BadStdDev || bad.Field != "std_dev")
        {
            failures.Add("uncertain: negative std_dev gave " + (bad?.ToString() ?? "no exception"));
        }

        EllipticException? nan = Catch(() => Elliptic.Ellipk(new Measured(0.5, double.NaN)));
        if (nan is null || nan.Kind != ErrorKind.BadStdDev)
        {
            failures.Add("uncertain: NaN std_dev gave " + (nan?.ToString() ?? "no exception"));
        }

        EllipticException? check = Catch(() => new Measured(0.5, double.PositiveInfinity).Check());
        if (check is null || check.Kind != ErrorKind.BadStdDev)
        {
            failures.Add("uncertain: Measured.Check accepted an infinite std_dev");
        }

        EllipticException? outside = Catch(() => Elliptic.Ellipk(new Measured(1.5, 0.01)));
        if (outside is null || outside.Kind != ErrorKind.InvalidInput)
        {
            failures.Add("uncertain: a value outside the range gave " + (outside?.ToString() ?? "no exception"));
        }

        EllipticException? none = Catch(() => Elliptic.CarlsonRf(new Measured(0.0, 0.1), new Measured(1.0, 0.1), new Measured(2.0, 0.1)));
        if (none is null || none.Kind != ErrorKind.Unavailable)
        {
            failures.Add("uncertain: a single unavailable output gave " + (none?.ToString() ?? "no exception"));
        }

        SnCnDnUncertain t = Elliptic.JacobiSnCnDn(new Measured(0.3, 0.002), new Measured(0.5, 0.004));
        SnCnDn p = Elliptic.JacobiSnCnDn(0.3, 0.5);
        if (!Same(t.Sn.Value, p.Sn) || !Same(t.Cn.Value, p.Cn) || !Same(t.Dn.Value, p.Dn))
        {
            failures.Add("uncertain: sn_cn_dn values differ from the plain values");
        }

        // linked inputs: u and m fully correlated give a different std_dev than independent ones
        double[] v = { 0.3, 0.5 };
        double[] s = { 0.002, 0.004 };
        Uncertain indep = Elliptic.JacobiSnPropagate(v, s)[0];
        Uncertain linked = Elliptic.JacobiSnPropagate(v, s, new[] { 1.0, 1.0, 1.0, 1.0 })[0];
        double g0 = indep.Gradient[0] * s[0];
        double g1 = indep.Gradient[1] * s[1];
        if (Math.Abs(linked.StdDev - Math.Abs(g0 + g1)) > 1e-12 || Math.Abs(indep.StdDev - Math.Sqrt((g0 * g0) + (g1 * g1))) > 1e-12)
        {
            failures.Add("uncertain: the correlation matrix does not enter the std_dev");
        }

        EllipticException? badCorr = Catch(() => Elliptic.JacobiSnPropagate(v, s, new[] { 1.0, 0.0, 1.0 }));
        if (badCorr is null || badCorr.Kind != ErrorKind.BadCorrelation)
        {
            failures.Add("uncertain: wrong correlation size gave " + (badCorr?.ToString() ?? "no exception"));
        }
    }

    internal static void Run(List<string> failures)
    {
        string path = Environment.GetEnvironmentVariable("RICEMATH_UNCERTAIN_REFERENCE") ?? "tests/data/uncertain_reference.tsv";
        int rows = Replay(path, failures);
        if (rows < 100)
        {
            failures.Add("uncertain: too few reference rows replayed: " + rows);
        }

        PlainCalls(failures);
        Behaviour(failures);
    }
}
