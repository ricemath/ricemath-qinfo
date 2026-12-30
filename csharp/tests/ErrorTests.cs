namespace RiceMath.Qinfo.Tests;

using System.Diagnostics;

/// <summary>Input that the C library rejects gives a QinfoException, and the process goes on.</summary>
internal static class ErrorTests
{
    internal static void Run()
    {
        var e = Expect(() => Qinfo.Purity(2, new double[2]));
        Program.Check(e.Kind == ErrorKind.InvalidInput, "kind " + e.Kind);
        Program.Check(e.Field == "rho", "field " + e.Field);
        Program.Check(e.Position >= 0, "position " + e.Position);
        Program.Check(e.Reason.Length > 0, "reason is empty");

        var f = Expect(() => Qinfo.Purity(2, new float[2]));
        Program.Check(f.Kind == ErrorKind.InvalidInput && f.Field == "rho", "f32 error " + f);

        var odd = Expect(() => Qinfo.Purity(1, new double[3]));
        Program.Check(odd.Kind == ErrorKind.InvalidInput && odd.Field == "rho", "odd length " + odd);

        var neg = Expect(() => Qinfo.Purity(-1, new double[2]));
        Program.Check(neg.Kind == ErrorKind.InvalidInput && neg.Field == "d", "negative size " + neg);

        var bloch = Expect(() => Qinfo.DensityFromBloch(new double[2]));
        Program.Check(bloch.Kind == ErrorKind.InvalidInput && bloch.Field == "r", "bloch length " + bloch);

        // Not Hermitian: the library names the entry.
        var bad = Expect(() => Qinfo.VonNeumannEntropy(2, new double[] { 1, 0, 5, 0, 0, 0, 0, 0 }));
        Program.Check(bad.Kind is ErrorKind.InvalidInput or ErrorKind.NoValue, "not hermitian " + bad);

        // A good call after the errors still works.
        double p = Qinfo.Purity(2, new double[] { 0.5, 0, 0, 0, 0, 0, 0.5, 0 });
        Program.Check(Math.Abs(p - 0.5) < 1e-15, "purity " + p);
        Program.Check(Qinfo.Version().Length > 0, "version is empty");
    }

    internal static void MissingLibrary()
    {
        var info = new ProcessStartInfo(Environment.ProcessPath!)
        {
            RedirectStandardOutput = true,
            RedirectStandardError = true,
        };
        if (Path.GetFileNameWithoutExtension(Environment.ProcessPath!) == "dotnet")
        {
            info.ArgumentList.Add(Program.SelfPath());
        }

        info.ArgumentList.Add("missing-library");
        info.Environment["RICEMATH_QINFO_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-dir", "ricemath_qinfo_capi.none");
        using var process = Process.Start(info)!;
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Program.Check(process.ExitCode == 0, "child failed: " + output + process.StandardError.ReadToEnd());
    }

    internal static int MissingLibraryChild()
    {
        try
        {
            Qinfo.Version();
            Console.WriteLine("no error");
            return 1;
        }
        catch (QinfoException e) when (e.Kind == ErrorKind.LibraryNotFound
            && e.Message.Contains("RICEMATH_QINFO_LIB", StringComparison.Ordinal)
            && e.Message.Contains("ricemath_qinfo_capi", StringComparison.Ordinal))
        {
            return 0;
        }
    }

    private static QinfoException Expect(Action action)
    {
        try
        {
            action();
        }
        catch (QinfoException e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }
}
