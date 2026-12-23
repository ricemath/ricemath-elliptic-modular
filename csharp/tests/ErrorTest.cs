using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Reflection;

namespace RiceMath.EllipticModular.Tests;

/// <summary>Input that the C library rejects gives an exception with the kind and the fields; the process goes on.</summary>
internal static class ErrorTest
{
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

    internal static void Run(List<string> failures)
    {
        EllipticException? nan = Catch(() => Elliptic.Ellipk(double.NaN));
        if (nan is null || nan.Kind != ErrorKind.InvalidInput || nan.Field != "m" || nan.Position != 0 || nan.Reason.Length == 0)
        {
            failures.Add("error: Ellipk(NaN) gave " + (nan?.ToString() ?? "no exception"));
        }

        EllipticException? theta = Catch(() => Elliptic.Theta3(new Complex(0, 0), new Complex(0.99, 0)));
        if (theta is null || theta.Kind != ErrorKind.Unsupported || theta.Field != "q" || theta.Position != 1)
        {
            failures.Add("error: Theta3 with a large nome gave " + (theta?.ToString() ?? "no exception"));
        }

        EllipticException? f32 = Catch(() => Elliptic.JacobiSn(0.5f, float.NaN));
        if (f32 is null || f32.Kind != ErrorKind.InvalidInput)
        {
            failures.Add("error: f32 call with NaN gave " + (f32?.ToString() ?? "no exception"));
        }

        // The process goes on after an error: a good call still works.
        if (Math.Abs(Elliptic.Ellipk(0.0) - (Math.PI / 2)) > 1e-15)
        {
            failures.Add("error: Ellipk(0) is wrong after an error");
        }

        MissingLibrary(failures);
    }

    /// <summary>Runs in a child process that has no usable library; returns 3 with the message on stdout.</summary>
    internal static int MissingLibraryChild()
    {
        try
        {
            _ = Elliptic.Version();
        }
        catch (DllNotFoundException e)
        {
            Console.WriteLine(e.Message);
            return 3;
        }

        return 0;
    }

    private static void MissingLibrary(List<string> failures)
    {
        // The package carries the library, so a program that runs from the package always finds it.
        if (Directory.Exists(Path.Combine(AppContext.BaseDirectory, "runtimes")))
        {
            return;
        }

        string host = Environment.ProcessPath ?? "dotnet";
        var start = new ProcessStartInfo(host) { RedirectStandardOutput = true, UseShellExecute = false };
        if (Path.GetFileNameWithoutExtension(host) == "dotnet")
        {
            start.ArgumentList.Add(Assembly.GetExecutingAssembly().Location);
        }

        start.ArgumentList.Add("--no-library");
        start.Environment["RICEMATH_ELLIPTIC_MODULAR_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-ricemath-library");
        start.Environment.Remove("LD_LIBRARY_PATH");
        using Process? child = Process.Start(start);
        if (child is null)
        {
            failures.Add("error: cannot start the child process");
            return;
        }

        string text = child.StandardOutput.ReadToEnd();
        child.WaitForExit();
        if (child.ExitCode != 3 || !text.Contains("RICEMATH_ELLIPTIC_MODULAR_LIB", StringComparison.Ordinal) || !text.Contains("ricemath_elliptic_modular_capi", StringComparison.Ordinal))
        {
            failures.Add("error: missing library message is wrong (exit " + child.ExitCode + "): " + text);
        }
    }
}
