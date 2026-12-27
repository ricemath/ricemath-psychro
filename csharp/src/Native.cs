using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Psychro;

/// <summary>The calls into the C library, and the loader that finds it.</summary>
internal static partial class Native
{
    internal const string Library = "ricemath_psychro_capi";
    internal const string Variable = "RICEMATH_PSYCHRO_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    /// <summary>Gets the file name of the C library on this platform.</summary>
    internal static string FileName =>
        RuntimeInformation.IsOSPlatform(OSPlatform.Windows) ? Library + ".dll"
        : RuntimeInformation.IsOSPlatform(OSPlatform.OSX) ? "lib" + Library + ".dylib"
        : "lib" + Library + ".so";

    [LibraryImport(Library, EntryPoint = "rm_psychro_version")]
    internal static partial IntPtr Version();

    internal static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? given = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(given))
        {
            if (NativeLibrary.TryLoad(given, out IntPtr fromVariable))
            {
                return fromVariable;
            }

            throw Missing($"the file named by {Variable} ({given}) cannot be loaded");
        }

        foreach (string dir in new[] { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty })
        {
            string packaged = Path.Combine(dir, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out IntPtr fromSystem))
        {
            return fromSystem;
        }

        throw Missing("no library was found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"Cannot load the psychro C library: {why}. Set the environment variable {Variable} " +
            $"to the full path of the file {FileName}, or put that file where the system finds it.");
}
