using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Fails when a function of the C header has neither a C# method nor a named reason in csharp/README.md.</summary>
internal static class CoverageTest
{
    /// <summary>Functions with no public method. The README names each one with its reason.</summary>
    private static readonly string[] NoMethod = { "error_kind", "error_kind_name" };

    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    internal static void Run(List<string> failures)
    {
        string header = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_HEADER") ?? "capi/include/ricemath_elliptic.h");
        string readme = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_README") ?? "csharp/README.md");
        var names = Regex.Matches(header, @"^[\w ]+\*? ?rm_elliptic_(\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        if (names.Count < 100)
        {
            failures.Add("coverage: found only " + names.Count + " functions in the header");
        }

        MethodInfo[] methods = typeof(Elliptic).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            if (NoMethod.Contains(name))
            {
                if (!readme.Contains("rm_elliptic_" + name, StringComparison.Ordinal))
                {
                    failures.Add("coverage: README does not name " + name + " and its reason");
                }

                continue;
            }

            bool f32 = name.EndsWith("_f32", StringComparison.Ordinal);
            string method = Pascal(f32 ? name[..^4] : name);
            bool found = methods.Any(m => m.Name == method && (!f32 || m.GetParameters().Any(p => p.ParameterType == typeof(float) || p.ParameterType == typeof(ComplexF32))));
            if (!found)
            {
                failures.Add("coverage: no C# method " + method + " for " + name);
            }
        }
    }
}
