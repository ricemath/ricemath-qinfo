namespace RiceMath.Qinfo;

/// <summary>One of the two parts of a bipartite system.</summary>
public enum Subsystem
{
    /// <summary>The first part.</summary>
    A = 0,

    /// <summary>The second part.</summary>
    B = 1,
}

/// <summary>A Pauli operator of one qubit.</summary>
public enum Pauli
{
    /// <summary>The identity.</summary>
    I = 0,

    /// <summary>Pauli X.</summary>
    X = 1,

    /// <summary>Pauli Y.</summary>
    Y = 2,

    /// <summary>Pauli Z.</summary>
    Z = 3,
}

/// <summary>A noise channel of one qubit.</summary>
public enum QubitChannel
{
    /// <summary>Bit flip.</summary>
    BitFlip = 0,

    /// <summary>Phase flip.</summary>
    PhaseFlip = 1,

    /// <summary>Bit and phase flip.</summary>
    BitPhaseFlip = 2,

    /// <summary>Depolarizing noise.</summary>
    Depolarizing = 3,

    /// <summary>Amplitude damping.</summary>
    AmplitudeDamping = 4,

    /// <summary>Phase damping.</summary>
    PhaseDamping = 5,
}

/// <summary>The kind of an error.</summary>
public enum ErrorKind
{
    /// <summary>An input is not valid (length, range or shape).</summary>
    InvalidInput = 1,

    /// <summary>The function has no value for this input.</summary>
    NoValue = 2,

    /// <summary>A pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The native library stopped on an internal fault.</summary>
    Panic = 4,

    /// <summary>An error of an unknown kind.</summary>
    UnknownError = 5,

    /// <summary>The native library file or one of its symbols was not found.</summary>
    LibraryNotFound = 6,
}

/// <summary>A list of matrices and the number the function returns.</summary>
/// <typeparam name="T">The real type, <see cref="double"/> or <see cref="float"/>.</typeparam>
/// <param name="Count">The number of operators, or the output dimension.</param>
/// <param name="Out">The complex entries as interleaved re, im pairs, row-major.</param>
public readonly record struct Counted<T>(long Count, T[] Out);

/// <summary>The eigenvalues and eigenvectors of a Hermitian matrix.</summary>
/// <typeparam name="T">The real type, <see cref="double"/> or <see cref="float"/>.</typeparam>
/// <param name="Values">The eigenvalues, ascending.</param>
/// <param name="Vectors">The eigenvectors as interleaved re, im pairs, row-major.</param>
public readonly record struct Eigen<T>(T[] Values, T[] Vectors);
