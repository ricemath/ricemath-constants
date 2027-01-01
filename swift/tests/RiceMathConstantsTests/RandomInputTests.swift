import Foundation
import XCTest

@testable import RiceMathConstants

/// A result of one call of the random-input test.
enum RandomValue: Sendable {
    case d(Double), f(Float), i(Int), u(Measured), uf(MeasuredFloat)
}

/// The limits of the random-input test.
enum RandomLimit {
    /// A form with a `native` column compares with the plain function within this relative difference.
    static let nativeRelative: Double = 1e-4
    /// The number of failed cases that one failure message lists.
    static let listed = 5
}

/// Reads the table of `python3 -I tools/random_check.py --table FILE` (`RICEMATH_RANDOM_TABLE`) and calls each
/// function of the table that this package has. `RICEMATH_RANDOM_REQUIRED=1` turns each missing part into a failure.
final class RandomInputTests: XCTestCase {
    func hex<T: FixedWidthInteger & UnsignedInteger>(_ text: Substring, _ type: T.Type) -> T? {
        T(text, radix: 16)
    }

    /// The cell of the table as a value, or nil when it has a form that this test does not know.
    func parse(_ cell: Substring) -> RandomValue? {
        if cell.hasPrefix("i:") { return Int(cell.dropFirst(2)).map { .i($0) } }
        if cell.hasPrefix("d:") { return hex(cell.dropFirst(2), UInt64.self).map { .d(Double(bitPattern: $0)) } }
        if cell.hasPrefix("f:") { return hex(cell.dropFirst(2), UInt32.self).map { .f(Float(bitPattern: $0)) } }
        if cell.hasPrefix("u:") {
            let parts = cell.dropFirst(2).split(separator: ",").map { $0.dropFirst(2) }
            guard parts.count == 2, let v = hex(parts[0], UInt64.self), let s = hex(parts[1], UInt64.self) else { return nil }
            return .u(Measured(value: Double(bitPattern: v), stdDev: Double(bitPattern: s)))
        }
        return nil
    }

    func show(_ v: RandomValue) -> String {
        switch v {
        case .d(let x): return "\(x) (bits \(String(x.bitPattern, radix: 16)))"
        case .f(let x): return "\(x) (bits \(String(x.bitPattern, radix: 16)))"
        case .i(let x): return "\(x)"
        case .u(let m): return "\(m.value) +/- \(m.stdDev)"
        case .uf(let m): return "\(m.value) +/- \(m.stdDev)"
        }
    }

    /// The result of Swift against the result of the Rust library: the same bits.
    func sameAsRust(_ actual: RandomValue, _ rust: RandomValue) -> Bool {
        switch (actual, rust) {
        case (.d(let a), .d(let b)): return a.bitPattern == b.bitPattern
        case (.f(let a), .f(let b)): return a.bitPattern == b.bitPattern
        case (.i(let a), .i(let b)): return a == b
        case (.u(let a), .u(let b)): return a.value.bitPattern == b.value.bitPattern && a.stdDev.bitPattern == b.stdDev.bitPattern
        case (.uf(let a), .u(let b)):
            return a.value.bitPattern == Float(b.value).bitPattern && a.stdDev.bitPattern == Float(b.stdDev).bitPattern
        default: return false
        }
    }

    func close(_ form: Float, _ plain: Double, native: Bool) -> Bool {
        if !native { return form.bitPattern == Float(plain).bitPattern }
        return abs(Double(form) - plain) <= RandomLimit.nativeRelative * abs(plain)
    }

    /// The form against the plain function at the same inputs. Returns nil when the function has no plain partner.
    func sameAsPlain(_ name: String, _ actual: RandomValue, _ args: [Int]) throws -> Bool? {
        var base = name
        if name.hasSuffix("_f32") { base = String(name.dropLast(4)) } else if name.hasSuffix("_u") { base = String(name.dropLast(2)) }
        guard base != name, let plainCall = randomCalls[base] else { return nil }
        let native = randomNativeForms.contains(name)
        switch (actual, try plainCall(args)) {
        case (.f(let a), .d(let p)): return close(a, p, native: native)
        case (.uf(let a), .u(let p)): return close(a.value, p.value, native: native) && close(a.stdDev, p.stdDev, native: native)
        case (.u(let a), .d(let p)): return a.value.bitPattern == p.bitPattern
        default: return false
        }
    }

    func testRandomTable() throws {
        let env = ProcessInfo.processInfo.environment
        let required = env["RICEMATH_RANDOM_REQUIRED"] == "1"
        guard let path = env["RICEMATH_RANDOM_TABLE"], !path.isEmpty else {
            if required { XCTFail("RICEMATH_RANDOM_REQUIRED=1 and RICEMATH_RANDOM_TABLE is not set") } else {
                print("random-input test: RICEMATH_RANDOM_TABLE is not set; nothing to check")
            }
            return
        }
        guard let text = try? String(contentsOfFile: path, encoding: .utf8) else {
            XCTFail("the table \(path) cannot be read")
            return
        }
        let lines = text.split(separator: "\n", omittingEmptySubsequences: true)
        guard let first = lines.first, first.hasPrefix("# seed "), let seed = UInt64(first.dropFirst(7)) else {
            XCTFail("the first line of the table is not `# seed N`")
            return
        }
        var cases = 0
        var failures: [String] = []
        var names = Set<String>()
        for line in lines.dropFirst() where !line.hasPrefix("#") {
            let cells = line.split(separator: "\t", omittingEmptySubsequences: false)
            guard let call = randomCalls[String(cells[0])] else { continue }
            let name = String(cells[0])
            let inputs = cells.dropFirst().dropLast().map { parse($0) }
            var args: [Int] = []
            for case .i(let n)? in inputs { args.append(n) }
            guard args.count == inputs.count, let rust = parse(cells[cells.count - 1]) else { continue }
            cases += 1
            names.insert(name)
            var problem: String?
            do {
                let actual = try call(args)
                if !sameAsRust(actual, rust) { problem = "Swift \(show(actual)), Rust \(show(rust))" }
                else if try sameAsPlain(name, actual, args) == false { problem = "Swift form \(show(actual)), plain function differs" }
            } catch { problem = "Swift threw \(error), Rust \(show(rust))" }
            if let problem {
                failures.append("\(name) inputs \(args): \(problem)")
            }
        }
        if cases == 0 {
            if required { XCTFail("the table has no case for swift/") } else { print("random-input test: the table has no case for swift/") }
            return
        }
        print("random-input test: seed \(seed), \(cases) cases, \(names.count) functions, \(failures.count) failures")
        if !failures.isEmpty {
            XCTFail("seed \(seed): \(failures.count) failed cases\n" + failures.prefix(RandomLimit.listed).joined(separator: "\n")
                + "\nrepeat with RICEMATH_RANDOM_SEED=\(seed)")
        }
    }
}
