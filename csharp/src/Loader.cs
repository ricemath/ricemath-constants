using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Constants;

internal static class Loader
{
    internal const string LibraryName = "ricemath_constants_capi";
    internal const string EnvironmentVariable = "RICEMATH_CONSTANTS_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_constants_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_constants_capi.dylib"
        : "libricemath_constants_capi.so";

    [ModuleInitializer]
    internal static void Init() => NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? path)
    {
        if (name != LibraryName)
        {
            return IntPtr.Zero;
        }
        var fromEnvironment = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromEnvironment))
        {
            if (NativeLibrary.TryLoad(fromEnvironment, out var handle))
            {
                return handle;
            }
            throw Missing($"the file named by {EnvironmentVariable} ('{fromEnvironment}') could not be loaded");
        }
        var packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeInformation.RuntimeIdentifier, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out var packagedHandle))
        {
            return packagedHandle;
        }
        if (NativeLibrary.TryLoad(FileName, assembly, path, out var systemHandle))
        {
            return systemHandle;
        }
        throw Missing("the library was not found in the package or on the system search path");
    }

    private static DllNotFoundException Missing(string why) =>
        new($"Cannot load the C library of RiceMath.Constants: {why}. Set the environment variable {EnvironmentVariable} to the path of the file {FileName}.");
}
