import RiceMathQinfo

let mixed: [Double] = [0.5, 0, 0, 0, 0, 0, 0.5, 0] // one qubit, half and half
print("purity", try Qinfo.purity(d: 2, rho: mixed))
print("entropy", try Qinfo.vonNeumannEntropy(d: 2, rho: mixed))
do {
    _ = try Qinfo.purity(d: 2, rho: [1.0])
} catch let error as QinfoError {
    print("error \(error.kind) in \(error.field)")
}
