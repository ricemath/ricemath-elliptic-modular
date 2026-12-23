using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.EllipticModular;

/// <summary>Finds the C library: the file named by the environment variable, the package, then the system.</summary>
internal static partial class Native
{
    internal const string Variable = "RICEMATH_ELLIPTIC_MODULAR_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Library + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Library + ".dylib" : "lib" + Library + ".so";
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path) && NativeLibrary.TryLoad(path, out IntPtr handle))
        {
            return handle;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName());
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out handle))
        {
            return handle;
        }

        if (NativeLibrary.TryLoad(FileName(), assembly, searchPath, out handle))
        {
            return handle;
        }

        throw new DllNotFoundException(
            "The C library " + FileName() + " was not found. Set the environment variable " + Variable
            + " to the full path of the file " + FileName() + ", or put the file where the system finds it.");
    }
}
