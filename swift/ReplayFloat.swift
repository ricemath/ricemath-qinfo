import RiceMathQinfo
import XCTest

// The body of this file and of the other precision is the same; only the type R differs.
// This copy replays tests/fixtures/values_f32.tsv through the Float calls.
enum FloatReplay {
    typealias R = Float

    static func head(_ a: [R], _ n: Int) -> [R] { Array(a.prefix(n)) }
    static func tail(_ a: [R], _ n: Int) -> [R] { Array(a.dropFirst(n)) }
    static func one(_ v: R) -> [Double] { [Double(v)] }
    static func wide(_ a: [R]) -> [Double] { a.map { Double($0) } }

    static func subsystem(_ s: String) -> Subsystem { s == "B" ? .b : .a }

    static func channel(_ s: String) -> QubitChannel {
        switch s {
        case "BitFlip": return .bitFlip
        case "PhaseFlip": return .phaseFlip
        case "BitPhaseFlip": return .bitPhaseFlip
        case "Depolarizing": return .depolarizing
        case "AmplitudeDamping": return .amplitudeDamping
        default: return .phaseDamping
        }
    }

    static func paulis(_ s: String) -> [Pauli] {
        s == "-" ? [] : s.map { c in
            switch c {
            case "X": return Pauli.x
            case "Y": return Pauli.y
            case "Z": return Pauli.z
            default: return Pauli.i
            }
        }
    }

    /// The Choi matrix that the Kraus operators rebuild, with the count in front.
    static func choiOf(_ d: Int, _ kraus: [R], _ count: Int) -> [Double] {
        let dd = d * d
        var j = [Double](repeating: 0, count: 2 * dd * dd + 1)
        j[0] = Double(count)
        for m in 0..<count {
            let base = m * dd
            for i in 0..<d { for k in 0..<d { for jj in 0..<d { for l in 0..<d {
                let at = 1 + 2 * ((i * d + k) * dd + jj * d + l)
                let p = 2 * (base + k * d + i)
                let q = 2 * (base + l * d + jj)
                let kp = Double(kraus[p]), kp1 = Double(kraus[p + 1])
                let kq = Double(kraus[q]), kq1 = Double(kraus[q + 1])
                j[at] += kp * kq + kp1 * kq1
                j[at + 1] += kp1 * kq - kp * kq1
            } } } }
        }
        return j
    }

    /// The values of the row, or nil when the function has no mapping here.
    static func run(_ f: String, _ v: String, _ i: [Int], _ ad: [Double]) throws -> [Double]? {
        let a = ad.map { R($0) }
        let d = i.first ?? 0
        let n2 = 2 * d * d
        switch f {
        case "hermitian_eigenvalues": return wide(try Qinfo.hermitianEigenvalues(d: d, a: a))
        case "hermitian_eigen": return wide(try Qinfo.hermitianEigen(d: d, a: a).values)
        case "psd_sqrt": return wide(try Qinfo.psdSqrt(d: d, a: a))
        case "density_from_ket": return wide(try Qinfo.densityFromKet(d: d, ket: a))
        case "purity": return one(try Qinfo.purity(d: d, rho: a))
        case "kron": return wide(try Qinfo.kron(da: i[0], a: head(a, 2 * i[0] * i[0]), db: i[1], b: tail(a, 2 * i[0] * i[0])))
        case "partial_trace": return wide(try Qinfo.partialTrace(da: i[0], db: i[1], keep: subsystem(v), rho: a))
        case "partial_transpose": return wide(try Qinfo.partialTranspose(da: i[0], db: i[1], which: subsystem(v), rho: a))
        case "negativity": return one(try Qinfo.negativity(da: i[0], db: i[1], rho: a))
        case "log_negativity": return one(try Qinfo.logNegativity(da: i[0], db: i[1], rho: a))
        case "shannon_entropy": return one(try Qinfo.shannonEntropy(p: a))
        case "von_neumann_entropy": return one(try Qinfo.vonNeumannEntropy(d: d, rho: a))
        case "renyi_entropy": return one(try Qinfo.renyiEntropy(d: d, alpha: a[0], rho: tail(a, 1)))
        case "relative_entropy": return one(try Qinfo.relativeEntropy(d: d, rho: head(a, n2), sigma: tail(a, n2)))
        case "fidelity": return one(try Qinfo.fidelity(d: d, rho: head(a, n2), sigma: tail(a, n2)))
        case "trace_distance": return one(try Qinfo.traceDistance(d: d, rho: head(a, n2), sigma: tail(a, n2)))
        case "bures_distance": return one(try Qinfo.buresDistance(d: d, rho: head(a, n2), sigma: tail(a, n2)))
        case "concurrence": return one(try Qinfo.concurrence(rho: a))
        case "entanglement_of_formation": return one(try Qinfo.entanglementOfFormation(rho: a))
        case "bloch_vector": return wide(try Qinfo.blochVector(rho: a))
        case "density_from_bloch": return wide(try Qinfo.densityFromBloch(r: a))
        case "pauli_expectation": return one(try Qinfo.pauliExpectation(paulis: paulis(v), rho: a))
        case "qubit_channel_kraus": return wide(try Qinfo.qubitChannelKraus(channel: channel(v), p: a[0]).out)
        case "apply_kraus": return wide(try Qinfo.applyKraus(d: d, kraus: head(a, a.count - n2), rho: tail(a, a.count - n2)))
        case "depolarize": return wide(try Qinfo.depolarize(d: d, p: a[0], rho: tail(a, 1)))
        case "choi_from_kraus": return wide(try Qinfo.choiFromKraus(d: d, kraus: a))
        case "superoperator_from_kraus": return wide(try Qinfo.superoperatorFromKraus(d: d, kraus: a))
        case "ptm_from_kraus": return wide(try Qinfo.ptmFromKraus(nQubits: d, kraus: a))
        case "kraus_from_choi":
            let c = try Qinfo.krausFromChoi(d: d, choi: a)
            return choiOf(d, c.out, c.count)
        case "haar_state": return wide(try Qinfo.haarState(d: d, normals: a))
        case "haar_unitary": return wide(try Qinfo.haarUnitary(d: d, normals: a))
        default: return nil
        }
    }

    /// Replay the whole table. Returns (rows replayed, error rows, functions with no mapping).
    static func replay(_ file: String, eps: Double) throws -> (Int, Int, Set<String>) {
        var rows = 0, errors = 0
        var skipped = Set<String>()
        var failures = [String]()
        for line in try Repo.read(file).split(separator: "\n", omittingEmptySubsequences: true) {
            if line.hasPrefix("#") || line.hasPrefix("function\t") { continue }
            let c = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            let want = c[5]
            let o = numbers(c[6])
            let at = "\(c[0]) \(c[1]) \(c[2]) ints=\(c[3])"
            let y: [Double]?
            do {
                y = try run(c[0], c[1], integers(c[3]), numbers(c[4]))
            } catch let e as QinfoError {
                if want.hasPrefix("InvalidInput:"), e.kind == .invalidInput,
                   e.field == String(want.dropFirst("InvalidInput:".count)) {
                    errors += 1; rows += 1
                } else if want == "NoValue", e.kind == .noValue {
                    errors += 1; rows += 1
                } else {
                    failures.append("\(at): expected \(want), got \(e)")
                }
                continue
            }
            guard let y else { skipped.insert(c[0]); continue }
            rows += 1
            if want != "-" { failures.append("\(at): expected error \(want)"); continue }
            if y.count < o.count { failures.append("\(at): result too short"); continue }
            let bound = (Double(c[8]) ?? 0) * eps * (Double(c[7]) ?? 0)
            var worst = 0.0
            for (k, got) in y.enumerated() {
                let w = k < o.count ? o[k] : 0.0
                if got == w && (w.isNaN || w.isInfinite) { continue }
                if got.isNaN && w.isNaN { continue }
                let diff = abs(got - w)
                worst = diff.isNaN ? Double.infinity : max(worst, diff)
            }
            if !(worst <= bound) { failures.append("\(at): error \(worst) above \(bound)") }
        }
        if rows < 400 { failures.append("only \(rows) rows were replayed") }
        XCTAssertTrue(failures.isEmpty, failures.prefix(20).joined(separator: "\n"))
        return (rows, errors, skipped)
    }
}
