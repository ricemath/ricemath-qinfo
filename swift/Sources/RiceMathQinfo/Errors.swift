import CRiceMathQinfo

/// The error of a failed call. Read `kind`, `field` and `reason`.
public struct QinfoError: Error, Sendable, CustomStringConvertible {
    /// The kind of the error.
    public let kind: ErrorKind
    /// The position of the input that is not valid, counted from 0, or nil.
    public let position: Int?
    /// The name of the input that is not valid.
    public let field: String
    /// The text that says what is wrong.
    public let reason: String
    /// The size that the function needs, or nil.
    public let expected: Int?
    /// The size that you gave, or nil.
    public let found: Int?
    /// The index of the first wrong value, or nil.
    public let index: Int?
    /// The value that the function needs, or nil.
    public let expectedValue: Double?
    /// The value that you gave, or nil.
    public let foundValue: Double?

    /// The text of the error.
    public var description: String {
        "QinfoError(\(kind), field: \(field), reason: \(reason))"
    }
}
