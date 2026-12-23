using System;
using System.Collections.Generic;
using System.Threading;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Four threads call the library at the same time and get the results of one thread.</summary>
internal static class ThreadsTest
{
    private static double Sample(int i)
    {
        double m = (i % 97) / 100.0;
        double u = (i % 13) * 0.25;
        Complex tau = new(0.1 * (i % 7), 1.0 + (0.1 * (i % 5)));
        return Elliptic.Ellipk(m) + Elliptic.JacobiSn(u, m) + Elliptic.KleinJ(tau).Re + Elliptic.Theta3(new Complex(u, 0), new Complex(0.2, 0.1)).Im;
    }

    internal static void Run(List<string> failures)
    {
        const int Count = 2000;
        var expected = new double[Count];
        for (int i = 0; i < Count; i++)
        {
            expected[i] = Sample(i);
        }

        var bad = new int[4];
        var threads = new Thread[4];
        for (int t = 0; t < threads.Length; t++)
        {
            int id = t;
            threads[t] = new Thread(() =>
            {
                for (int i = 0; i < Count; i++)
                {
                    try
                    {
                        if (Sample(i) != expected[i])
                        {
                            bad[id]++;
                        }

                        _ = Elliptic.Ellipk(double.NaN);
                    }
                    catch (EllipticException)
                    {
                        // The NaN call fails on purpose; it must not disturb the other threads.
                    }
                }
            });
            threads[t].Start();
        }

        foreach (Thread th in threads)
        {
            th.Join();
        }

        for (int t = 0; t < bad.Length; t++)
        {
            if (bad[t] != 0)
            {
                failures.Add("threads: thread " + t + " got " + bad[t] + " wrong results");
            }
        }
    }
}
