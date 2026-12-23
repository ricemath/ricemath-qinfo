namespace RiceMath.Qinfo;

using System.Runtime.InteropServices;
using System.Text;

/// <summary>The C error detail: the layout of rm_qinfo_error_detail.</summary>
[StructLayout(LayoutKind.Sequential)]
internal unsafe struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public fixed byte Field[32];
    public fixed byte Reason[128];
}

/// <summary>Checks, buffer sizes and the turn of a status code into an exception.</summary>
internal static unsafe class Core
{
    private const long MaxEntries = 1L << 26;
    private const int MaxTries = 40;

    internal static nuint Size(string name, int value)
    {
        if (value < 0)
        {
            throw new QinfoException(ErrorKind.InvalidInput, name, "a size must not be negative");
        }

        return (nuint)value;
    }

    internal static void CheckComplex(string name, int length)
    {
        if (length % 2 != 0)
        {
            throw new QinfoException(ErrorKind.InvalidInput, name, "a complex array holds re,im pairs, so its length must be even");
        }
    }

    internal static void CheckLength(string name, int length, int want)
    {
        if (length != want)
        {
            throw new QinfoException(ErrorKind.InvalidInput, -1, name, $"the length must be {want}", want, length, -1, double.NaN, double.NaN);
        }
    }

    internal static int Length(nuint entries, int per) => checked((int)entries * per);

    /// <summary>Returns when the call can be repeated with larger buffers; otherwise throws.</summary>
    internal static void Fail(int status, in ErrorDetail detail, int attempt, string[] names, nuint[] sizes)
    {
        string field = Text(detail.Field, 32);
        string reason = Text(detail.Reason, 128);
        ErrorKind kind = KindOf(status);
        bool expectedSet = (detail.Set & 1) != 0;
        int at = Array.IndexOf(names, field);
        if (kind == ErrorKind.InvalidInput && at >= 0 && sizes[at] < MaxEntries && attempt < MaxTries
            && ((expectedSet && detail.Expected > sizes[at]) || reason.Contains("too short", StringComparison.Ordinal)))
        {
            sizes[at] = expectedSet && detail.Expected > sizes[at] ? (nuint)detail.Expected : sizes[at] * 2;
            return;
        }

        throw new QinfoException(
            kind,
            status >= 256 ? (status >> 8) - 1 : -1,
            field,
            reason,
            expectedSet ? (long)detail.Expected : -1,
            (detail.Set & 2) != 0 ? (long)detail.Found : -1,
            (detail.Set & 4) != 0 ? (long)detail.Index : -1,
            (detail.Set & 8) != 0 ? detail.ExpectedValue : double.NaN,
            (detail.Set & 16) != 0 ? detail.FoundValue : double.NaN);
    }

    private static ErrorKind KindOf(int status)
    {
        int kind = Native.rm_qinfo_error_kind(status);
        return kind is >= 1 and <= 5 ? (ErrorKind)kind : ErrorKind.UnknownError;
    }

    private static string Text(byte* p, int max)
    {
        int n = 0;
        while (n < max && p[n] != 0)
        {
            n++;
        }

        return Encoding.UTF8.GetString(p, n);
    }
}
