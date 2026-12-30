import XCTest

/// Every function of the C headers has a call in the wrapper, or a line with a reason in the table.
final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionIsWrappedOrExplained() throws {
        let header = try Repo.read("capi/include/ricemath_qinfo.h")
        let names = Set(header.matches(of: /(rm_qinfo_[a-z0-9_]+)\(/).map { String($0.output.1) })
        XCTAssertFalse(names.isEmpty, "the header has no function name")
        let folder = Repo.root.appendingPathComponent("swift/Sources/RiceMathQinfo")
        let files = try FileManager.default.contentsOfDirectory(atPath: folder.path)
            .filter { $0.hasSuffix(".swift") }
        XCTAssertFalse(files.isEmpty, "the wrapper has no source file")
        var source = ""
        for file in files { source += try Repo.read("swift/Sources/RiceMathQinfo/\(file)") }
        var explained = [String: String]()
        for line in try Repo.read("swift/not-in-this-package.tsv").split(separator: "\n") {
            let parts = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(parts.count, 2, "a line of not-in-this-package.tsv needs a function and a reason")
            if parts.count == 2 { explained[parts[0]] = parts[1] }
        }
        var missing = [String]()
        for name in names.sorted() where !source.contains("\(name)(") && explained[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no line in the table for: \(missing)")
        for name in explained.keys where !names.contains(name) {
            XCTFail("not-in-this-package.tsv names \(name), which the header does not have")
        }
        for name in explained.keys where source.contains("\(name)(") {
            XCTFail("\(name) has a call in the wrapper and a line in the table")
        }
    }
}
