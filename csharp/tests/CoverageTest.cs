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

    private static readonly string[] DeferredBatches = { "ellipe_batch", "ellipk_batch", "nome_batch", "parameter_from_nome_batch" };
    private const string BatchReason = "the other languages get the batch calls with a later task";

    private static bool DeferredBatch(string name, ICollection<string> names) =>
        DeferredBatches.Contains(name) && names.Contains(name[..^"_batch".Length]);

    private static string Pascal(string snake) => string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));

    // C number forms are implemented by each language in its own task.
    private static string? DeferredForm(string name, ICollection<string> names)
    {
        foreach (string ending in new[] { "_ratio", "_i64", "_f32" })
        {
            if (name.EndsWith(ending, StringComparison.Ordinal) && names.Contains(name[..^ending.Length])
                && (ending != "_f32" || name == "euler_factor_f32" || name == "sato_tate_angle_f32"))
            {
                return ending == "_f32" ? name : "*" + ending;
            }
        }

        return null;
    }

    internal static void Run(List<string> failures)
    {
        string header = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_HEADER") ?? "capi/include/ricemath_elliptic.h");
        string readme = File.ReadAllText(Environment.GetEnvironmentVariable("RICEMATH_README") ?? "csharp/README.md");
        var names = Regex.Matches(header, @"^[\w ]+\*? ?rm_elliptic_(\w+)\(", RegexOptions.Multiline).Select(m => m.Groups[1].Value).ToList();
        if (names.Count < 100)
        {
            failures.Add("coverage: found only " + names.Count + " functions in the header");
        }

        // Batch deferrals name only these four functions and require their scalar functions.
        string[] batchBases = { "ellipe", "ellipk", "nome", "parameter_from_nome" };
        foreach (string name in DeferredBatches)
        {
            if (!DeferredBatch(name, batchBases) || DeferredBatch(name, Array.Empty<string>()))
            {
                failures.Add("coverage: batch deferral must require its scalar: " + name);
            }
        }

        foreach (string name in new[] { "ellipk", "ellipk_f32", "unknown_batch", "ellipk_batch_extra" })
        {
            if (DeferredBatch(name, batchBases))
            {
                failures.Add("coverage: ordinary function must be checked: " + name);
            }
        }

        // Regression: exclusions require a declared base and preserve existing float coverage.
        string[] bases = { "ellipk", "euler_factor", "sato_tate_angle" };
        foreach (string form in new[] { "ellipk_ratio", "ellipk_i64", "euler_factor_f32", "sato_tate_angle_f32" })
        {
            if (DeferredForm(form, bases) == null || DeferredForm(form, Array.Empty<string>()) != null)
            {
                failures.Add("coverage: form exclusion must require its base: " + form);
            }
        }

        foreach (string plain in new[] { "ellipk", "ellipk_f32", "ellipk_ratio_extra", "unknown_ratio" })
        {
            if (DeferredForm(plain, bases) != null)
            {
                failures.Add("coverage: ordinary function must be checked: " + plain);
            }
        }

        MethodInfo[] methods = typeof(Elliptic).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            if (DeferredBatch(name, names))
            {
                if (!readme.Contains("| `" + Pascal(name) + "` | " + BatchReason + " |", StringComparison.Ordinal))
                {
                    failures.Add("coverage: README has no batch deferral reason for " + name);
                }

                continue;
            }

            string? deferred = DeferredForm(name, names);
            if (deferred != null)
            {
                if (!readme.Contains("| `" + deferred + "` | the forms of this language come with its own task |", StringComparison.Ordinal))
                {
                    failures.Add("coverage: README has no deferral reason for " + name);
                }

                continue;
            }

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
