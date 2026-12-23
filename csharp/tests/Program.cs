namespace RiceMath.Qinfo.Tests;

using System.Diagnostics;
using System.Reflection;

/// <summary>The test program: it returns a non-zero exit code when a test fails.</summary>
public static class Program
{
    public static int Main(string[] args)
    {
        if (args.Length > 0 && args[0] == "missing-library")
        {
            return ErrorTests.MissingLibraryChild();
        }

        var tests = new (string Name, Action Run)[]
        {
            ("Coverage", CoverageTests.Run),
            ("Replay", ReplayTests.Run),
            ("Errors", ErrorTests.Run),
            ("Threads", ThreadTests.Run),
            ("MissingLibrary", ErrorTests.MissingLibrary),
        };
        int failed = 0;
        foreach ((string name, Action run) in tests)
        {
            var clock = Stopwatch.StartNew();
            try
            {
                run();
                Console.WriteLine($"ok {name} ({clock.ElapsedMilliseconds} ms)");
            }
            catch (Exception e)
            {
                failed++;
                Console.WriteLine($"FAIL {name}: {e.Message}");
            }
        }

        Console.WriteLine(failed == 0 ? "C# tests ok" : $"C# tests failed: {failed}");
        return failed == 0 ? 0 : 1;
    }

    internal static string RepoFile(string relative)
    {
        string? dir = Directory.GetCurrentDirectory();
        while (dir != null)
        {
            string path = Path.Combine(dir, relative);
            if (File.Exists(path))
            {
                return path;
            }

            dir = Path.GetDirectoryName(dir);
        }

        throw new FileNotFoundException("repository file not found: " + relative);
    }

    internal static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    internal static string SelfPath() => Assembly.GetEntryAssembly()!.Location;
}
