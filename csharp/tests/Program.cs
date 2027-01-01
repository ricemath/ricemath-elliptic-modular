using System;
using System.Collections.Generic;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Runs all tests. The exit code is not zero when one fails.</summary>
internal static class Program
{
    internal static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "--no-library")
        {
            return ErrorTest.MissingLibraryChild();
        }

        var failures = new List<string>();
        bool coverageOnly = args.Length > 0 && args[0] == "--coverage";
        int rows = coverageOnly ? 0 : ReplayTest.Run(failures);
        CoverageTest.Run(failures);
        if (!coverageOnly)
        {
            ErrorTest.Run(failures);
            ThreadsTest.Run(failures);
            UncertainTest.Run(failures);
        }
        if (failures.Count > 0)
        {
            foreach (string f in failures.GetRange(0, Math.Min(failures.Count, 30)))
            {
                Console.Error.WriteLine(f);
            }

            Console.Error.WriteLine("FAILED: " + failures.Count + " checks");
            return 1;
        }

        Console.WriteLine("csharp tests ok: " + rows + " fixture rows");
        return 0;
    }
}
