namespace RiceMath.Qinfo.Tests;

/// <summary>Four threads call the library at once and get the same results.</summary>
internal static class ThreadTests
{
    internal static void Run()
    {
        double[] mixed = { 0.5, 0, 0, 0, 0, 0, 0.5, 0 };
        double[] pure = { 0.5, 0, 0.5, 0, 0.5, 0, 0.5, 0 };
        var errors = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            try
            {
                for (int i = 0; i < 300; i++)
                {
                    double a = Qinfo.Purity(2, t % 2 == 0 ? mixed : pure);
                    double want = t % 2 == 0 ? 0.5 : 1.0;
                    if (Math.Abs(a - want) > 1e-14 || Math.Abs(Qinfo.VonNeumannEntropy(2, mixed) - 1.0) > 1e-12)
                    {
                        throw new InvalidOperationException("wrong value on thread " + t);
                    }

                    try
                    {
                        _ = Qinfo.Purity(2, new double[2]);
                    }
                    catch (QinfoException)
                    {
                        // expected
                    }
                }
            }
            catch (Exception e)
            {
                lock (errors)
                {
                    errors.Add(e.Message);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Program.Check(errors.Count == 0, string.Join("; ", errors));
    }
}
