import Foundation

/// The root folder of the repository, found from the place of this file.
let repositoryRoot: URL = URL(fileURLWithPath: #filePath)
    .deletingLastPathComponent().deletingLastPathComponent()
    .deletingLastPathComponent().deletingLastPathComponent()

/// Turn a result of a function (a number, or a struct of numbers) into a list of numbers.
func flatten(_ result: Any) -> [Double] {
    if let x = result as? Double { return [x] }
    if let x = result as? Float { return [Double(x)] }
    if let x = result as? Int32 { return [Double(x)] }
    if let x = result as? Bool { return [x ? 1 : 0] }
    return Mirror(reflecting: result).children.flatMap { flatten($0.value) }
}

/// Read a number as the C library writes it, also inf, -inf and nan.
func number(_ text: String) -> Double {
    switch text.lowercased() {
    case "inf", "+inf", "infinity": return .infinity
    case "-inf", "-infinity": return -.infinity
    case "nan", "+nan", "-nan": return .nan
    default: return Double(text) ?? .nan
    }
}

/// The names of the C functions in the five headers, read when the test runs.
func headerFunctions() throws -> [String] {
    let names = ["ricemath_psychro.h", "ricemath_psychro_comfort.h",
                 "ricemath_psychro_comfort_uncertain.h", "ricemath_psychro_uncertain.h",
                 "ricemath_psychro_whole_task.h"]
    var found: [String] = []
    let comment = try NSRegularExpression(pattern: "/\\*.*?\\*/", options: [.dotMatchesLineSeparators])
    let decl = try NSRegularExpression(pattern: "(?:int32_t|const char \\*)\\s*(rm_psychro\\w+)\\(")
    for name in names {
        let url = repositoryRoot.appendingPathComponent("capi/generated/" + name)
        var text = try String(contentsOf: url, encoding: .utf8)
        text = comment.stringByReplacingMatches(
            in: text, range: NSRange(text.startIndex..., in: text), withTemplate: "")
        for m in decl.matches(in: text, range: NSRange(text.startIndex..., in: text)) {
            if let r = Range(m.range(at: 1), in: text) { found.append(String(text[r])) }
        }
    }
    return found
}

/// The text of all wrapper sources of the library.
func wrapperSources() throws -> String {
    let dir = repositoryRoot.appendingPathComponent("swift/Sources/RiceMathPsychro")
    let files = try FileManager.default.contentsOfDirectory(atPath: dir.path)
        .filter { $0.hasSuffix(".swift") }.sorted()
    return try files.map { try String(contentsOf: dir.appendingPathComponent($0), encoding: .utf8) }
        .joined(separator: "\n")
}

/// The functions with a line in swift/not-in-this-package.tsv, with their reasons.
func notInThisPackage() throws -> [String: String] {
    let url = repositoryRoot.appendingPathComponent("swift/not-in-this-package.tsv")
    var table: [String: String] = [:]
    for line in try String(contentsOf: url, encoding: .utf8).split(separator: "\n") {
        let cells = line.split(separator: "\t", maxSplits: 1).map(String.init)
        if cells.count == 2, !cells[1].isEmpty { table[cells[0]] = cells[1] }
    }
    return table
}

/// A function that holds a value from several threads.
final class Collector: @unchecked Sendable {
    private let lock = NSLock()
    private var items: [Double] = []
    func add(_ x: Double) { lock.lock(); items.append(x); lock.unlock() }
    var all: [Double] { lock.lock(); defer { lock.unlock() }; return items }
}
