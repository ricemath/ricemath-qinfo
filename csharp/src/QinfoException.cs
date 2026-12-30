namespace RiceMath.Qinfo;

/// <summary>The one error type of the library. It carries the kind and the fields of the C error detail.</summary>
public sealed class QinfoException : Exception
{
    /// <summary>Initializes an error of a kind with no position or counts.</summary>
    /// <param name="kind">The kind.</param>
    /// <param name="field">The name of the input at fault.</param>
    /// <param name="reason">A short reason.</param>
    public QinfoException(ErrorKind kind, string field, string reason)
        : this(kind, -1, field, reason, -1, -1, -1, double.NaN, double.NaN)
    {
    }

    /// <summary>Initializes an error with every field.</summary>
    /// <param name="kind">The kind.</param>
    /// <param name="position">The position of the argument in the C call, from 0, or -1.</param>
    /// <param name="field">The name of the input at fault.</param>
    /// <param name="reason">A short reason.</param>
    /// <param name="expected">The expected count, or -1.</param>
    /// <param name="found">The found count, or -1.</param>
    /// <param name="index">The index of the entry at fault, or -1.</param>
    /// <param name="expectedValue">The expected value, or NaN.</param>
    /// <param name="foundValue">The found value, or NaN.</param>
    public QinfoException(
        ErrorKind kind,
        int position,
        string field,
        string reason,
        long expected,
        long found,
        long index,
        double expectedValue,
        double foundValue)
        : base($"{kind}: {field}: {reason}")
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the position of the argument in the C call, from 0, or -1.</summary>
    public int Position { get; }

    /// <summary>Gets the name of the input at fault.</summary>
    public string Field { get; }

    /// <summary>Gets a short reason.</summary>
    public string Reason { get; }

    /// <summary>Gets the expected count, or -1 when the library gave none.</summary>
    public long Expected { get; }

    /// <summary>Gets the found count, or -1 when the library gave none.</summary>
    public long Found { get; }

    /// <summary>Gets the index of the entry at fault, or -1 when the library gave none.</summary>
    public long Index { get; }

    /// <summary>Gets the expected value, or NaN when the library gave none.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value, or NaN when the library gave none.</summary>
    public double FoundValue { get; }
}
