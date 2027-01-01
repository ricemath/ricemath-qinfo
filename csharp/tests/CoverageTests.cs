namespace RiceMath.Qinfo.Tests;

using System.Text.RegularExpressions;

/// <summary>Every function of the C header has a C# method or a named reason in the README.</summary>
internal static class CoverageTests
{
    private static readonly string[] Excluded = { "rm_qinfo_error_kind", "rm_qinfo_error_kind_name" };

    internal static void Run()
    {
        string header = File.ReadAllText(Program.RepoFile("capi/include/ricemath_qinfo.h"));
        string readme = File.ReadAllText(Program.RepoFile("csharp/README.md"));
        var names = Regex.Matches(header, @"\b(rm_qinfo_\w+)\(").Select(m => m.Groups[1].Value).Distinct().ToList();
        Program.Check(names.Count > 100, "too few C functions found: " + names.Count);
        var methods = typeof(Qinfo).GetMethods().Where(m => m.IsStatic && m.DeclaringType == typeof(Qinfo)).ToList();
        var missing = new List<string>();
        foreach (string c in names)
        {
            // The number forms of this language come with their own task.
            string plain = Regex.Replace(c, "_(ratio|i64)$", "");
            string plainMethod = string.Concat(plain["rm_qinfo_".Length..].Split('_')
                .Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
            if (plain != c && names.Contains(plain) && methods.Any(m => m.Name == plainMethod))
            {
                continue;
            }

            bool f32 = c.EndsWith("_f32", StringComparison.Ordinal);
            string core = c["rm_qinfo_".Length..];
            if (f32)
            {
                core = core[..^4];
            }

            string method = string.Concat(core.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
            var found = methods.Where(m => m.Name == method).ToList();
            bool has = f32
                ? found.Any(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("Single", StringComparison.Ordinal)))
                : found.Count > 0;
            if (has)
            {
                continue;
            }

            if (Array.IndexOf(Excluded, c) >= 0 && readme.Contains("`" + c + "`", StringComparison.Ordinal))
            {
                continue;
            }

            missing.Add(c);
        }

        Program.Check(missing.Count == 0, "no method and no named reason for: " + string.Join(", ", missing));
    }
}
