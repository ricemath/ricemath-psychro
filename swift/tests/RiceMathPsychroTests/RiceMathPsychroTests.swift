import Foundation
import RiceMathPsychro
import XCTest

final class CoverageTests: XCTestCase {
    func testEveryHeaderFunctionHasACallOrAReason() throws {
        let names = try headerFunctions()
        XCTAssertFalse(names.isEmpty, "no function was found in the C headers")
        let sources = try wrapperSources()
        let reasons = try notInThisPackage()
        var missing: [String] = []
        for name in names where !sources.contains("\(name)(") && reasons[name] == nil {
            missing.append(name)
        }
        XCTAssertTrue(missing.isEmpty, "no Swift call and no reason for: \(missing.joined(separator: ", "))")
        for name in reasons.keys where !names.contains(name) {
            XCTFail("swift/not-in-this-package.tsv names a function that the headers do not have: \(name)")
        }
    }
}

final class ReplayTests: XCTestCase {
    func testReplayOfTheJavaData() throws {
        guard let path = ProcessInfo.processInfo.environment["RICEMATH_REPLAY_TABLE"] else {
            XCTFail("the variable RICEMATH_REPLAY_TABLE is not set")
            return
        }
        let text = try String(contentsOfFile: path, encoding: .utf8)
        var failures: [String] = []
        var seen = Set<String>()
        var values = 0, errors = 0
        for line in text.split(separator: "\n") {
            let t = line.split(whereSeparator: { $0 == " " || $0 == "\t" }).map(String.init)
            guard t.count >= 5, t[0] == "V" || t[0] == "E" else { continue }
            let f32 = t[4] == "f32"
            let key = t[2] + "_" + t[3] + (f32 ? "/f32" : "")
            guard let call = replayTable[key] else {
                failures.append("\(t[1]): no function \(key)")
                continue
            }
            seen.insert(key)
            let nin = replayInputCount(key)
            let input = (0..<nin).map { number(t[5 + $0]) }
            do {
                let got = try call(input)
                if t[0] == "E" { failures.append("\(t[1]): expected an error, got a value"); continue }
                failures += compare(got, t, nin: nin, f32: f32)
                values += 1
            } catch let e as PsychroError {
                let code = Int32(t[5 + nin]) ?? -1
                let index: Int? = code >= 256 ? Int(code / 256) - 1 : nil
                if t[0] == "V" || e.kind.rawValue != code & 0xff || e.inputIndex != index {
                    failures.append("\(t[1]): error \(e.kind)/\(String(describing: e.inputIndex)) want \(code)")
                }
                errors += 1
            }
        }
        for key in replayTable.keys.sorted() where !seen.contains(key) {
            print("no replay data: \(key): the replay table has no row for this function")
        }
        print("replay: \(values) value rows, \(errors) error rows")
        XCTAssertTrue(failures.isEmpty, failures.prefix(20).joined(separator: "\n"))
        XCTAssertGreaterThan(values, 0)
    }

    private func replayInputCount(_ key: String) -> Int {
        replayInputs[key] ?? 0
    }

    private func compare(_ gotIn: [Double], _ t: [String], nin: Int, f32: Bool) -> [String] {
        var got = gotIn
        var out: [String] = []
        let tol = number(t[5 + nin])
        let n = Int(t[6 + nin]) ?? 0
        for j in 0..<n {
            let k = Int(t[7 + nin + 4 * j]) ?? 0
            var want = number(t[8 + nin + 4 * j])
            let den = number(t[9 + nin + 4 * j]) * abs(want) + number(t[10 + nin + 4 * j])
            if f32 { want = Double(Float(want)); got[k] = Double(Float(got[k])) }
            let d = abs(got[k] - want)
            let e = den > 0 ? d / den : d
            if !(e <= tol) || (want.isNaN != got[k].isNaN) {
                out.append("\(t[1]) output \(k): got \(got[k]) want \(want)")
            }
        }
        return out
    }
}

final class ErrorTests: XCTestCase {
    func testOutOfRangeNamesTheInput() {
        XCTAssertThrowsError(try humRatioFromRelHumSi(tDryBulb: 20.0, relHum: 2.0, pressure: 101_325.0)) {
            let e = $0 as? PsychroError
            XCTAssertEqual(e?.kind, .outOfRange)
            XCTAssertEqual(e?.inputIndex, 1)
            XCTAssertEqual(e?.description, "outOfRange in hum_ratio_from_rel_hum_si: input number 1")
        }
    }

    func testBadStdDevAndBadArguments() throws {
        let bad = Measured(20.0, -1.0)
        XCTAssertThrowsError(try satVapPresSi(tDryBulb: bad)) {
            XCTAssertEqual(($0 as? PsychroError)?.kind, .badStdDev)
        }
        XCTAssertThrowsError(try satVapPresSiPropagate(value: [1.0, 2.0], stdDev: [0.1, 0.1])) {
            XCTAssertEqual(($0 as? PsychroError)?.kind, .invalidArgument)
        }
        XCTAssertThrowsError(try dryAirDensitySiBatch(tDryBulb: [1.0, 2.0], pressure: [101_325.0])) {
            XCTAssertEqual(($0 as? PsychroError)?.kind, .invalidArgument)
        }
    }
}

final class FormTests: XCTestCase {
    func testMeasuredWithZeroDeviationAgreesWithPlain() throws {
        let plain = try calcFromRelHumSi(tDryBulb: 25.0, relHum: 0.5, pressure: 101_325.0)
        let m = try calcFromRelHumSi(
            tDryBulb: Measured(25.0), relHum: Measured(0.5), pressure: Measured(101_325.0))
        XCTAssertEqual(m.tWetBulb.value, plain.tWetBulb, accuracy: 1e-9)
        XCTAssertEqual(m.tWetBulb.stdDev, 0, accuracy: 1e-12)
        XCTAssertEqual(m.tWetBulb.note, 0)
    }

    func testMeasuredResultHasAStdDev() throws {
        let m = try satVapPresSi(tDryBulb: Measured(25.0, 0.5))
        XCTAssertGreaterThan(m.stdDev, 0)
        _ = m.noteText
    }

    func testFloatAgreesWithDouble() throws {
        let d = try satVapPresSi(tDryBulb: 25.0)
        let f = try satVapPresSi(tDryBulb: Float(25.0))
        XCTAssertEqual(Double(f), d, accuracy: d * 1e-5)
    }

    func testPropagateAgreesWithPlain() throws {
        let plain = try satVapPresSi(tDryBulb: 25.0)
        let p = try satVapPresSiPropagate(value: [25.0], stdDev: [0.5])
        XCTAssertEqual(p.values.count, 1)
        XCTAssertEqual(p.values[0], plain, accuracy: plain * 1e-12)
        XCTAssertEqual(p.gradient.count, 1)
        XCTAssertGreaterThan(p.stdDevs[0], 0)
    }

    func testBatchAgreesWithPlainAndKeepsFailedRows() throws {
        let temps = [10.0, 20.0, 30.0, 40.0]
        let pressures = [101_325.0, 101_325.0, 101_325.0, -1.0]
        let column = try dryAirDensitySiBatch(tDryBulb: temps, pressure: pressures)
        XCTAssertEqual(column.values.count, 4)
        for i in 0..<3 {
            XCTAssertEqual(column.values[i], try dryAirDensitySi(tDryBulb: temps[i], pressure: 101_325.0))
            XCTAssertEqual(column.status[i], 0)
        }
        XCTAssertNotEqual(column.status[3], 0)
        XCTAssertTrue(column.values[3].isNaN)
    }

    func testBatchStatistics() throws {
        var options = BatchOptions()
        options.limits = [1.2]
        options.histogramBins = 4
        options.histogramLow = 0
        options.histogramHigh = 2
        let p = [101_325.0, 101_325.0, 101_325.0, -1.0]
        let r = try dryAirDensitySiBatchStatistics(
            tDryBulb: [10.0, 20.0, 30.0, 40.0], pressure: p, options: options)
        XCTAssertEqual(r.statistics.summary.count, 3)
        XCTAssertEqual(r.statistics.summary.failed, 1)
        XCTAssertEqual(r.statistics.below.count, 1)
        XCTAssertEqual(r.statistics.histogram.count, 4)
        XCTAssertEqual(r.statistics.histogram.reduce(0, +) + r.statistics.histogramBelow
            + r.statistics.histogramAbove, 3)
    }

    func testStructResultAndVersion() throws {
        let s = try airStateSi(tDryBulb: 25.0, kind: 0, second: 0.5, pressure: 101_325.0)
        XCTAssertEqual(s.relHum, 0.5, accuracy: 1e-9)
        XCTAssertFalse(version().isEmpty)
        XCTAssertEqual(errorKindName(code: 1), "out_of_range")
    }
}

final class ThreadTests: XCTestCase {
    func testFourThreadsGiveTheSameAnswer() async throws {
        let want = try calcFromRelHumSi(tDryBulb: 25.0, relHum: 0.5, pressure: 101_325.0).tWetBulb
        let sums = Collector()
        await withTaskGroup(of: Void.self) { group in
            for _ in 0..<4 {
                group.addTask {
                    var last = 0.0
                    for _ in 0..<2000 {
                        last = (try? calcFromRelHumSi(tDryBulb: 25.0, relHum: 0.5, pressure: 101_325.0).tWetBulb) ?? -1
                    }
                    sums.add(last)
                }
            }
        }
        XCTAssertEqual(sums.all.count, 4)
        for x in sums.all { XCTAssertEqual(x, want) }
    }
}
