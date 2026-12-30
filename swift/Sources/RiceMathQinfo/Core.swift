import CRiceMathQinfo

/// The call engine. It makes the buffers of one call, tries again with the size that the library
/// reports when an output buffer is too short, and turns a status code into a `QinfoError`.
/// It keeps no state, so calls are safe from many threads.
enum Core {
    private static let maxEntries = 1 << 26
    private static let maxTries = 40
    private static let initialSize = 0

    /// Make the C complex array of a list of re, im pairs.
    static func complexIn(_ list: [Double], _ field: String) throws -> [rm_qinfo_complex] {
        try checkPairs(list.count, field)
        return stride(from: 0, to: list.count, by: 2).map {
            rm_qinfo_complex(re: list[$0], im: list[$0 + 1])
        }
    }

    /// Make the C complex array of a list of re, im pairs, in single precision.
    static func complexIn(_ list: [Float], _ field: String) throws -> [rm_qinfo_complex_f32] {
        try checkPairs(list.count, field)
        return stride(from: 0, to: list.count, by: 2).map {
            rm_qinfo_complex_f32(re: list[$0], im: list[$0 + 1])
        }
    }

    /// Make the list of re, im pairs of a C complex array.
    static func flat(_ list: [rm_qinfo_complex]) -> [Double] {
        list.flatMap { [$0.re, $0.im] }
    }

    /// Make the list of re, im pairs of a C complex array, in single precision.
    static func flat(_ list: [rm_qinfo_complex_f32]) -> [Float] {
        list.flatMap { [$0.re, $0.im] }
    }

    /// Fail when a list has not the length that the function needs.
    static func exact<R>(_ list: [R], _ length: Int, _ field: String) throws {
        guard list.count == length else {
            throw QinfoError(
                kind: .invalidInput, position: nil, field: field,
                reason: "the list must have \(length) numbers", expected: length,
                found: list.count, index: nil, expectedValue: nil, foundValue: nil)
        }
    }

    private static func checkPairs(_ count: Int, _ field: String) throws {
        guard count % 2 == 0 else {
            throw QinfoError(
                kind: .invalidInput, position: nil, field: field,
                reason: "a complex list holds re, im pairs, so its length must be even",
                expected: nil, found: count, index: nil, expectedValue: nil, foundValue: nil)
        }
    }

    private static func text<T>(_ tuple: T) -> String {
        withUnsafeBytes(of: tuple) { raw in
            String(decoding: raw.prefix { $0 != 0 }, as: UTF8.self)
        }
    }

    /// Call `body` with buffer sizes, and again with larger sizes while the library says "too short".
    static func retry(
        _ names: [String],
        _ body: (_ sizes: [Int], _ detail: UnsafeMutablePointer<rm_qinfo_error_detail>) -> Int32
    ) throws {
        var sizes = [Int](repeating: initialSize, count: names.count)
        for _ in 0..<maxTries {
            var detail = rm_qinfo_error_detail()
            let status = withUnsafeMutablePointer(to: &detail) { body(sizes, $0) }
            if status == 0 { return }
            let kind = ErrorKind(rawValue: rm_qinfo_error_kind(status)) ?? .unknownError
            let field = text(detail.field)
            let reason = text(detail.reason)
            let expected = Int(truncatingIfNeeded: detail.expected)
            let hasExpected = detail.set & UInt32(RM_QINFO_DETAIL_EXPECTED) != 0
            if kind == .invalidInput, let at = names.firstIndex(of: field), sizes[at] < maxEntries,
               hasExpected && expected > sizes[at] || reason.contains("too short") {
                sizes[at] = hasExpected && expected > sizes[at] ? expected : max(sizes[at] * 2, 1)
                continue
            }
            throw makeError(kind, status, detail, field, reason)
        }
        throw QinfoError(
            kind: .unknownError, position: nil, field: "",
            reason: "buffer size did not settle after \(maxTries) tries", expected: nil,
            found: nil, index: nil, expectedValue: nil, foundValue: nil)
    }

    private static func makeError(
        _ kind: ErrorKind, _ status: Int32, _ detail: rm_qinfo_error_detail,
        _ field: String, _ reason: String
    ) -> QinfoError {
        func has(_ flag: Int32) -> Bool { detail.set & UInt32(flag) != 0 }
        return QinfoError(
            kind: kind, position: status >= 256 ? Int(status >> 8) - 1 : nil,
            field: field, reason: reason,
            expected: has(RM_QINFO_DETAIL_EXPECTED) ? Int(truncatingIfNeeded: detail.expected) : nil,
            found: has(RM_QINFO_DETAIL_FOUND) ? Int(truncatingIfNeeded: detail.found) : nil,
            index: has(RM_QINFO_DETAIL_INDEX) ? Int(truncatingIfNeeded: detail.index) : nil,
            expectedValue: has(RM_QINFO_DETAIL_EXPECTED_VALUE) ? detail.expected_value : nil,
            foundValue: has(RM_QINFO_DETAIL_FOUND_VALUE) ? detail.found_value : nil)
    }
}
