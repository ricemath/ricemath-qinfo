import Dispatch
import Foundation
import RiceMathQinfo
import XCTest

/// A box that collects results from many threads.
private final class Box: @unchecked Sendable {
    private let lock = NSLock()
    private var values = [Double]()
    func add(_ v: Double) { lock.lock(); values.append(v); lock.unlock() }
    var all: [Double] { lock.lock(); defer { lock.unlock() }; return values }
}

/// The library keeps no state: calls from four threads give the right values.
final class ThreadTests: XCTestCase {
    func testFourThreadsCallPurityAndEntropy() {
        let mixed: [Double] = [0.5, 0, 0, 0, 0, 0, 0.5, 0]
        let purities = Box(), entropies = Box()
        DispatchQueue.concurrentPerform(iterations: 4) { _ in
            for _ in 0..<500 {
                if let p = try? Qinfo.purity(d: 2, rho: mixed) { purities.add(p) }
                if let s = try? Qinfo.vonNeumannEntropy(d: 2, rho: mixed) { entropies.add(s) }
            }
        }
        XCTAssertEqual(purities.all.count, 2000)
        XCTAssertEqual(entropies.all.count, 2000)
        XCTAssertTrue(purities.all.allSatisfy { abs($0 - 0.5) < 1e-12 })
        XCTAssertTrue(entropies.all.allSatisfy { abs($0 - 1.0) < 1e-12 })
    }
}
