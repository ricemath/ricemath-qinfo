import RiceMathQinfo
import XCTest

/// Replay the fixture tables of the repository, as the Java replay does, with the same tolerance.
final class ReplayTests: XCTestCase {
    /// The functions that the header has and the table has not, with the reason.
    private func noData(_ table: String, mapped: Set<String>) throws -> [String] {
        let header = try Repo.read("capi/include/ricemath_qinfo.h")
        let names = header.matches(of: /rm_qinfo_([a-z0-9_]+)\(/).map { String($0.output.1) }
            .filter { !$0.hasSuffix("_f32") }
        let inTable = Set(try Repo.read(table).split(separator: "\n").filter { !$0.hasPrefix("#") }
            .map { String($0.split(separator: "\t")[0]) })
        return names.filter { !inTable.contains($0) && !mapped.contains($0) }
    }

    func testReplayDouble() throws {
        let (rows, errors, skipped) = try DoubleReplay.replay("tests/fixtures/values.tsv", eps: Double.ulpOfOne)
        print("replay double: \(rows) rows, \(errors) error rows, no mapping in this test: \(skipped.sorted())")
        let missing = try noData("tests/fixtures/values.tsv", mapped: [])
        print("no replay data (the fixture table has no row for them): \(missing.sorted())")
    }

    func testReplayFloat() throws {
        let (rows, errors, skipped) = try FloatReplay.replay(
            "tests/fixtures/values_f32.tsv", eps: Double(Float.ulpOfOne))
        print("replay float: \(rows) rows, \(errors) error rows, no mapping in this test: \(skipped.sorted())")
    }
}
