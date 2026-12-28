import RiceMathQinfo
import XCTest

/// Errors are thrown as `QinfoError` with a kind, a field and a reason.
final class ErrorTests: XCTestCase {
    func testWrongSizeThrowsInvalidInputWithTheField() {
        XCTAssertThrowsError(try Qinfo.purity(d: 2, rho: [1.0, 0.0])) { error in
            guard let e = error as? QinfoError else { return XCTFail("not a QinfoError: \(error)") }
            XCTAssertEqual(e.kind, .invalidInput)
            XCTAssertEqual(e.field, "rho")
            XCTAssertFalse(e.reason.isEmpty)
        }
    }

    func testOddComplexListIsRefusedBeforeTheCall() {
        XCTAssertThrowsError(try Qinfo.purity(d: 2, rho: [1.0])) { error in
            XCTAssertEqual((error as? QinfoError)?.kind, .invalidInput)
            XCTAssertEqual((error as? QinfoError)?.field, "rho")
        }
    }

    func testBlochListMustHaveThreeNumbers() {
        XCTAssertThrowsError(try Qinfo.densityFromBloch(r: [0.0, 0.0])) { error in
            XCTAssertEqual((error as? QinfoError)?.field, "r")
        }
        XCTAssertThrowsError(try Qinfo.densityFromBloch(r: [Float(0), 0])) { error in
            XCTAssertEqual((error as? QinfoError)?.kind, .invalidInput)
        }
    }

    func testBuffersGrowWhenTheFirstSizeIsTooShort() throws {
        let d = 8
        var a = [Double](repeating: 0, count: 2 * d * d)
        for k in 0..<d { a[2 * (k * d + k)] = Double(k + 1) }
        let eigen = try Qinfo.hermitianEigen(d: d, a: a)
        XCTAssertEqual(eigen.values.count, d)
        XCTAssertEqual(eigen.vectors.count, 2 * d * d)
        for (k, v) in eigen.values.enumerated() { XCTAssertEqual(v, Double(k + 1), accuracy: 1e-12) }
    }

    func testFloatAndDoubleFormsAgree() throws {
        let mixed: [Double] = [0.5, 0, 0, 0, 0, 0, 0.5, 0]
        let single = try Qinfo.purity(d: 2, rho: mixed.map { Float($0) })
        XCTAssertEqual(Double(single), try Qinfo.purity(d: 2, rho: mixed), accuracy: 1e-6)
    }

    func testVersionIsNotEmpty() {
        XCTAssertFalse(Qinfo.version().isEmpty)
    }
}
