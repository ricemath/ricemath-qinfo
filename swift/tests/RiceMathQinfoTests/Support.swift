import Foundation

/// Helpers that every test file uses.
enum Repo {
    /// The root folder of the repository, found from the path of this file.
    static let root: URL = {
        var url = URL(fileURLWithPath: #filePath)
        for _ in 0..<4 { url.deleteLastPathComponent() }
        return url
    }()

    /// The text of a file of the repository. A missing file is an error, not a skip.
    static func read(_ path: String) throws -> String {
        try String(contentsOf: root.appendingPathComponent(path), encoding: .utf8)
    }
}

/// Parse a list of numbers of the fixture table: `-` is the empty list, `;` separates numbers.
func numbers(_ text: String) -> [Double] {
    if text == "-" { return [] }
    return text.split(separator: ";", omittingEmptySubsequences: false).map { part in
        switch part.lowercased() {
        case "nan": return Double.nan
        case "inf", "+inf", "infinity": return Double.infinity
        case "-inf", "-infinity": return -Double.infinity
        default: return Double(part) ?? Double.nan
        }
    }
}

/// Parse a list of integers of the fixture table.
func integers(_ text: String) -> [Int] {
    text == "-" ? [] : text.split(separator: ";").compactMap { Int($0) }
}
