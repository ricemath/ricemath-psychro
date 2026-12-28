import CRiceMathPsychro

/// The kind of an error that the C library reports.
public enum ErrorKind: Int32, Sendable, CaseIterable {
    case outOfRange = 1
    case inconsistentInputs = 2
    case noConvergence = 3
    case nonFinite = 4
    case nullPointer = 5
    case badStdDev = 6
    case badCorrelation = 7
    case unavailable = 8
    case tooManyRows = 9
    case badStatsSize = 10
    case badOptions = 11
    /// An argument that the Swift layer refused before it called the C library.
    case invalidArgument = 100
    /// A kind that this package does not know.
    case unknown = 0
}

/// The error that a function of this package throws.
public struct PsychroError: Error, Sendable, CustomStringConvertible {
    public let kind: ErrorKind
    public let code: Int32
    /// The number of the input that caused the error, counted from 0, or nil.
    public let inputIndex: Int?
    public let function: String

    public init(kind: ErrorKind, code: Int32, inputIndex: Int?, function: String) {
        self.kind = kind
        self.code = code
        self.inputIndex = inputIndex
        self.function = function
    }

    public var description: String {
        var text = "\(kind) in \(function)"
        if let index = inputIndex { text += ": input number \(index)" }
        return text
    }
}

/// Return the version text of the C library.
public func version() -> String {
    String(cString: rm_psychro_version())
}

/// Return the name that the C library gives to the kind of a status code.
public func errorKindName(code: Int32) -> String {
    String(cString: rm_psychro_error_kind_name(code))
}

func invalidArgument(_ function: String) -> PsychroError {
    PsychroError(kind: .invalidArgument, code: -1, inputIndex: nil, function: function)
}

func check(_ code: Int32, _ function: String) throws {
    if code == 0 { return }
    let raw = rm_psychro_error_kind(code)
    let kind = ErrorKind(rawValue: raw) ?? .unknown
    let index: Int? = code >= 256 ? Int(code / 256) - 1 : nil
    throw PsychroError(kind: kind, code: code, inputIndex: index, function: function)
}

/// A value with its standard deviation, as input.
public struct Measured: Sendable, Equatable {
    public var value: Double
    public var stdDev: Double
    public init(_ value: Double, _ stdDev: Double = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured { rm_measured(value: value, std_dev: stdDev) }
}

/// A `Float` value with its standard deviation, as input.
public struct MeasuredFloat: Sendable, Equatable {
    public var value: Float
    public var stdDev: Float
    public init(_ value: Float, _ stdDev: Float = 0) {
        self.value = value
        self.stdDev = stdDev
    }
    var c: rm_measured_f32 { rm_measured_f32(value: value, std_dev: stdDev) }
}

/// A result with its standard deviation and its note.
public struct MeasuredResult: Sendable, Equatable {
    public let value: Double
    public let stdDev: Double
    /// 0 is normal. Kind 1 is near the limit, kind 2 is unavailable (the value is NaN).
    public let note: Int32
    init(_ c: rm_measured_out) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    /// The words that the C library gives to the note.
    public var noteText: String { String(cString: rm_psychro_note_text(note)) }
}

/// A `Float` result with its standard deviation and its note.
public struct MeasuredResultFloat: Sendable, Equatable {
    public let value: Float
    public let stdDev: Float
    public let note: Int32
    init(_ c: rm_measured_out_f32) {
        value = c.value
        stdDev = c.std_dev
        note = c.note
    }
    public var noteText: String { String(cString: rm_psychro_note_text(note)) }
}

/// The result of a call with arrays: values, standard deviations, notes and gradients.
public struct PropagateResult<T: Sendable>: Sendable {
    public let values: [T]
    public let stdDevs: [T]
    public let notes: [Int32]
    /// The gradients, row by row: one row for each output, one column for each input.
    public let gradient: [T]
}

/// The result of a call for a whole column: one value and one status for each row.
public struct BatchResult<T: Sendable>: Sendable {
    public let values: [T]
    /// 0 for a good row. A failed row has NaN as value and the status code of the plain call.
    public let status: [Int32]
}

/// What to calculate besides the values of a column. The summary is always calculated.
public struct BatchOptions: Sendable {
    public var limits: [Double] = []
    public var histogramBins: Int = 0
    public var histogramLow: Double = 0
    public var histogramHigh: Double = 0
    public init() {}
}

/// The summary of the good rows of a column.
public struct BatchSummary: Sendable {
    public let count: UInt64
    public let failed: UInt64
    public let mean: Double
    public let stdDev: Double
    public let min: Double
    public let minRow: UInt64
    public let max: Double
    public let maxRow: UInt64
}

/// The statistics of a column.
public struct BatchStatistics: Sendable {
    public let summary: BatchSummary
    public let below: [UInt64]
    public let atOrAbove: [UInt64]
    public let histogram: [UInt64]
    public let histogramBelow: UInt64
    public let histogramAbove: UInt64

    static let empty = BatchStatistics(
        summary: BatchSummary(count: 0, failed: 0, mean: 0, stdDev: 0, min: 0, minRow: 0,
                              max: 0, maxRow: 0),
        below: [], atOrAbove: [], histogram: [], histogramBelow: 0, histogramAbove: 0)
}

func copyIn<T>(_ values: [T]) -> UnsafeMutablePointer<T> {
    let p = UnsafeMutablePointer<T>.allocate(capacity: Swift.max(1, values.count))
    p.initialize(from: values, count: values.count)
    return p
}

func zeros<T: BinaryFloatingPoint>(_ n: Int, _ type: T.Type) -> UnsafeMutablePointer<T> {
    let p = UnsafeMutablePointer<T>.allocate(capacity: Swift.max(1, n))
    p.initialize(repeating: 0, count: Swift.max(1, n))
    return p
}

func runPropagate<T: BinaryFloatingPoint & Sendable>(
    function: String, inputs n: Int, outputs m: Int,
    value: [T], stdDev: [T], correlation: [T]?,
    call: (UnsafePointer<T>, UnsafePointer<T>, UnsafePointer<T>?, UnsafeMutablePointer<T>,
           UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>, UnsafeMutablePointer<T>) -> Int32
) throws -> PropagateResult<T> {
    guard value.count == n, stdDev.count == n else { throw invalidArgument(function) }
    if let c = correlation, c.count != n * n { throw invalidArgument(function) }
    let v = copyIn(value), s = copyIn(stdDev)
    let c: UnsafeMutablePointer<T>? = correlation.map { copyIn($0) }
    let ov = zeros(m, T.self), os = zeros(m, T.self), og = zeros(m * n, T.self)
    let on = UnsafeMutablePointer<Int32>.allocate(capacity: Swift.max(1, m))
    on.initialize(repeating: 0, count: Swift.max(1, m))
    defer {
        v.deallocate(); s.deallocate(); c?.deallocate()
        ov.deallocate(); os.deallocate(); og.deallocate(); on.deallocate()
    }
    try check(call(v, s, c, ov, os, on, og), function)
    return PropagateResult(
        values: Array(UnsafeBufferPointer(start: ov, count: m)),
        stdDevs: Array(UnsafeBufferPointer(start: os, count: m)),
        notes: Array(UnsafeBufferPointer(start: on, count: m)),
        gradient: Array(UnsafeBufferPointer(start: og, count: m * n)))
}

func runBatch<T: BinaryFloatingPoint & Sendable>(
    function: String, inputs: [[T]],
    call: (Int, [UnsafePointer<T>], UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>) -> Int32
) throws -> BatchResult<T> {
    let (values, status, _) = try runBatchStats(
        function: function, inputs: inputs, options: nil
    ) { n, ins, out, st, _, _ in call(n, ins, out, st) }
    return BatchResult(values: values, status: status)
}

func runBatchStats<T: BinaryFloatingPoint & Sendable>(
    function: String, inputs: [[T]], options: BatchOptions?, firstRow: UInt64 = 0,
    call: (Int, [UnsafePointer<T>], UnsafeMutablePointer<T>, UnsafeMutablePointer<Int32>,
           UInt64, UnsafeMutablePointer<RmBatchStats>?) -> Int32
) throws -> ([T], [Int32], BatchStatistics?) {
    let n = inputs.first?.count ?? 0
    guard inputs.allSatisfy({ $0.count == n }) else { throw invalidArgument(function) }
    let ins = inputs.map { UnsafePointer(copyIn($0)) }
    let out = zeros(n, T.self)
    let status = UnsafeMutablePointer<Int32>.allocate(capacity: Swift.max(1, n))
    status.initialize(repeating: 0, count: Swift.max(1, n))
    var counts: UnsafeMutablePointer<UInt64>?
    defer {
        ins.forEach { UnsafeMutablePointer(mutating: $0).deallocate() }
        out.deallocate(); status.deallocate(); counts?.deallocate()
    }
    var stats = RmBatchStats()
    var wanted: BatchOptions?
    if let o = options {
        wanted = o
        guard o.limits.count <= 8, o.histogramBins >= 0, o.histogramBins <= 256 else {
            throw invalidArgument(function)
        }
        try check(rm_psychro_stats_init(&stats, MemoryLayout<RmBatchStats>.size), function)
        stats.flags = 1
        if !o.limits.isEmpty {
            stats.flags |= 2
            stats.n_limits = UInt32(o.limits.count)
            withUnsafeMutableBytes(of: &stats.limit) { raw in
                for (i, x) in o.limits.enumerated() { raw.storeBytes(of: x, toByteOffset: i * 8, as: Double.self) }
            }
        }
        if o.histogramBins > 0 {
            stats.flags |= 4
            stats.bins = o.histogramBins
            stats.low = o.histogramLow
            stats.high = o.histogramHigh
            counts = UnsafeMutablePointer<UInt64>.allocate(capacity: o.histogramBins)
            counts?.initialize(repeating: 0, count: o.histogramBins)
            stats.counts = counts
        }
    }
    let code: Int32 = options == nil
        ? call(n, ins, out, status, firstRow, nil)
        : withUnsafeMutablePointer(to: &stats) { call(n, ins, out, status, firstRow, $0) }
    try check(code, function)
    let values = Array(UnsafeBufferPointer(start: out, count: n))
    let codes = Array(UnsafeBufferPointer(start: status, count: n))
    guard let o = wanted else { return (values, codes, nil) }
    let s = stats.summary
    let summary = BatchSummary(
        count: s.count, failed: s.failed, mean: s.mean, stdDev: s.std_dev,
        min: s.min, minRow: s.min_row, max: s.max, maxRow: s.max_row)
    var below: [UInt64] = [], above: [UInt64] = []
    withUnsafeBytes(of: &stats.below) { raw in
        for i in 0..<o.limits.count { below.append(raw.load(fromByteOffset: i * 8, as: UInt64.self)) }
    }
    withUnsafeBytes(of: &stats.at_or_above) { raw in
        for i in 0..<o.limits.count { above.append(raw.load(fromByteOffset: i * 8, as: UInt64.self)) }
    }
    let hist = counts.map { Array(UnsafeBufferPointer(start: $0, count: o.histogramBins)) } ?? []
    let result = BatchStatistics(
        summary: summary, below: below, atOrAbove: above, histogram: hist,
        histogramBelow: stats.hist_below, histogramAbove: stats.hist_above)
    return (values, codes, result)
}
