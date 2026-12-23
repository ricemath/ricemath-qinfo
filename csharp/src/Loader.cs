namespace RiceMath.Qinfo;

using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

/// <summary>Finds the native library: the file named by RICEMATH_QINFO_LIB, the package library, then the system search.</summary>
internal static class Loader
{
    internal const string Variable = "RICEMATH_QINFO_LIB";

    internal static string FileName
    {
        get
        {
            if (OperatingSystem.IsWindows())
            {
                return "ricemath_qinfo_capi.dll";
            }

            return OperatingSystem.IsMacOS() ? "libricemath_qinfo_capi.dylib" : "libricemath_qinfo_capi.so";
        }
    }

    [ModuleInitializer]
    internal static void Register() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static string Rid()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture switch
        {
            Architecture.Arm64 => "arm64",
            Architecture.X64 => "x64",
            Architecture.X86 => "x86",
            _ => "unknown",
        };
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != Native.Library)
        {
            return IntPtr.Zero;
        }

        string? env = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(env))
        {
            if (NativeLibrary.TryLoad(env, out IntPtr handle))
            {
                return handle;
            }

            throw new QinfoException(ErrorKind.LibraryNotFound, Variable, $"the file named by {Variable} ({env}) could not be loaded; expected a file named {FileName}");
        }

        string[] roots = { AppContext.BaseDirectory, Path.GetDirectoryName(assembly.Location) ?? string.Empty };
        foreach (string root in roots)
        {
            foreach (string candidate in new[] { Path.Combine(root, "runtimes", Rid(), "native", FileName), Path.Combine(root, FileName) })
            {
                if (File.Exists(candidate) && NativeLibrary.TryLoad(candidate, out IntPtr handle))
                {
                    return handle;
                }
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, path, out IntPtr system))
        {
            return system;
        }

        throw new QinfoException(ErrorKind.LibraryNotFound, Variable, $"the native library was not found; set {Variable} to the full path of {FileName}, or put {FileName} in the package or on the library search path");
    }
}
