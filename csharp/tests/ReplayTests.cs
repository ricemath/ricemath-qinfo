namespace RiceMath.Qinfo.Tests;

using System.Globalization;
using System.Text;

/// <summary>Replays the repository's own test table (tests/fixtures/values.tsv) through the C# methods.</summary>
internal static class ReplayTests
{
    internal static void Run()
    {
        string[] lines = File.ReadAllLines(Program.RepoFile("tests/fixtures/values.tsv"));
        double eps = Math.Pow(2, -52);
        int rows = 0;
        int errors = 0;
        var skipped = new SortedSet<string>();
        var failures = new StringBuilder();
        foreach (string line in lines)
        {
            if (line.StartsWith('#') || line.StartsWith("function\t", StringComparison.Ordinal) || line.Length == 0)
            {
                continue;
            }

            string[] c = line.Split('\t');
            string want = c[5];
            double[] o = Nums(c[6]);
            string at = $"{c[0]} {c[1]} {c[2]} ints={c[3]}";
            double[]? y;
            try
            {
                y = Row(c[0], c[1], Ints(c[3]), Nums(c[4]));
            }
            catch (QinfoException e)
            {
                if ((want.StartsWith("InvalidInput:", StringComparison.Ordinal) && e.Kind == ErrorKind.InvalidInput
                        && e.Field == want["InvalidInput:".Length..])
                    || (want == "NoValue" && e.Kind == ErrorKind.NoValue))
                {
                    errors++;
                    rows++;
                }
                else
                {
                    failures.Append($"{at}: expected {want}, got {e.Message}\n");
                }

                continue;
            }

            if (y == null)
            {
                skipped.Add(c[0]);
                continue;
            }

            rows++;
            if (want != "-")
            {
                failures.Append($"{at}: expected error {want}\n");
                continue;
            }

            if (y.Length < o.Length)
            {
                failures.Append($"{at}: result too short\n");
                continue;
            }

            double bound = double.Parse(c[8], CultureInfo.InvariantCulture) * eps * double.Parse(c[7], CultureInfo.InvariantCulture);
            double worst = 0;
            for (int k = 0; k < y.Length; k++)
            {
                double w = k < o.Length ? o[k] : 0.0;
                if (y[k].Equals(w) && (double.IsNaN(w) || double.IsInfinity(w)))
                {
                    continue;
                }

                double diff = Math.Abs(y[k] - w);
                worst = double.IsNaN(diff) ? double.PositiveInfinity : Math.Max(worst, diff);
            }

            if (!(worst <= bound))
            {
                failures.Append($"{at}: error {worst} above {bound}\n");
            }
        }

        if (rows < 400)
        {
            failures.Append($"only {rows} rows were replayed\n");
        }

        Program.Check(failures.Length == 0, failures.ToString());
        Console.WriteLine($"  replay: {rows} rows, {errors} error rows, not mapped: {string.Join(",", skipped)}");
    }

    private static double Number(string s) => s.ToLowerInvariant() switch
    {
        "nan" => double.NaN,
        "inf" or "+inf" or "infinity" => double.PositiveInfinity,
        "-inf" or "-infinity" => double.NegativeInfinity,
        _ => double.Parse(s, CultureInfo.InvariantCulture),
    };

    private static double[] Nums(string s) => s == "-" ? Array.Empty<double>() : s.Split(';').Select(Number).ToArray();

    private static int[] Ints(string s) => s == "-" ? Array.Empty<int>() : s.Split(';').Select(int.Parse).ToArray();

    private static double[] One(double v) => new[] { v };

    private static double[] Head(double[] a, int n) => a.Take(n).ToArray();

    private static double[] Tail(double[] a, int n) => a.Skip(n).ToArray();

    private static Pauli[] Paulis(string s) => s == "-" ? Array.Empty<Pauli>() : s.Select(ch => Enum.Parse<Pauli>(ch.ToString())).ToArray();

    private static double[] ChoiOf(int d, double[] kraus, int count)
    {
        int dd = d * d;
        double[] j = new double[(2 * dd * dd) + 1];
        j[0] = count;
        for (int m = 0; m < count; m++)
        {
            int baseAt = m * dd;
            for (int i = 0; i < d; i++)
            {
                for (int k = 0; k < d; k++)
                {
                    for (int jj = 0; jj < d; jj++)
                    {
                        for (int l = 0; l < d; l++)
                        {
                            int at = 1 + (2 * (((i * d) + k) * dd + (jj * d) + l));
                            int p = 2 * (baseAt + (k * d) + i);
                            int q = 2 * (baseAt + (l * d) + jj);
                            j[at] += (kraus[p] * kraus[q]) + (kraus[p + 1] * kraus[q + 1]);
                            j[at + 1] += (kraus[p + 1] * kraus[q]) - (kraus[p] * kraus[q + 1]);
                        }
                    }
                }
            }
        }

        return j;
    }

    private static double[]? Row(string f, string v, int[] i, double[] a)
    {
        int d = i.Length > 0 ? i[0] : 0;
        switch (f)
        {
            case "hermitian_eigenvalues": return Qinfo.HermitianEigenvalues(d, a);
            case "hermitian_eigen": return Qinfo.HermitianEigen(d, a).Values;
            case "psd_sqrt": return Qinfo.PsdSqrt(d, a);
            case "density_from_ket": return Qinfo.DensityFromKet(d, a);
            case "purity": return One(Qinfo.Purity(d, a));
            case "kron": return Qinfo.Kron(i[0], Head(a, 2 * i[0] * i[0]), i[1], Tail(a, 2 * i[0] * i[0]));
            case "partial_trace": return Qinfo.PartialTrace(i[0], i[1], Enum.Parse<Subsystem>(v), a);
            case "partial_transpose": return Qinfo.PartialTranspose(i[0], i[1], Enum.Parse<Subsystem>(v), a);
            case "negativity": return One(Qinfo.Negativity(i[0], i[1], a));
            case "log_negativity": return One(Qinfo.LogNegativity(i[0], i[1], a));
            case "shannon_entropy": return One(Qinfo.ShannonEntropy(a));
            case "von_neumann_entropy": return One(Qinfo.VonNeumannEntropy(d, a));
            case "renyi_entropy": return One(Qinfo.RenyiEntropy(d, a[0], Tail(a, 1)));
            case "relative_entropy": return One(Qinfo.RelativeEntropy(d, Head(a, 2 * d * d), Tail(a, 2 * d * d)));
            case "fidelity": return One(Qinfo.Fidelity(d, Head(a, 2 * d * d), Tail(a, 2 * d * d)));
            case "trace_distance": return One(Qinfo.TraceDistance(d, Head(a, 2 * d * d), Tail(a, 2 * d * d)));
            case "bures_distance": return One(Qinfo.BuresDistance(d, Head(a, 2 * d * d), Tail(a, 2 * d * d)));
            case "concurrence": return One(Qinfo.Concurrence(a));
            case "entanglement_of_formation": return One(Qinfo.EntanglementOfFormation(a));
            case "bloch_vector": return Qinfo.BlochVector(a);
            case "density_from_bloch": return Qinfo.DensityFromBloch(a);
            case "pauli_expectation": return One(Qinfo.PauliExpectation(Paulis(v), a));
            case "qubit_channel_kraus":
                return Qinfo.QubitChannelKraus(Enum.Parse<QubitChannel>(v, true), a[0]).Out;
            case "apply_kraus": return Qinfo.ApplyKraus(d, Head(a, a.Length - (2 * d * d)), Tail(a, a.Length - (2 * d * d)));
            case "depolarize": return Qinfo.Depolarize(d, a[0], Tail(a, 1));
            case "choi_from_kraus": return Qinfo.ChoiFromKraus(d, a);
            case "superoperator_from_kraus": return Qinfo.SuperoperatorFromKraus(d, a);
            case "ptm_from_kraus": return Qinfo.PtmFromKraus(d, a);
            case "kraus_from_choi":
                var counted = Qinfo.KrausFromChoi(d, a);
                return ChoiOf(d, counted.Out, (int)counted.Count);
            case "haar_state": return Qinfo.HaarState(d, a);
            case "haar_unitary": return Qinfo.HaarUnitary(d, a);
            default: return null;
        }
    }
}
