import Foundation
import XCTest

@testable import RiceMathConstants

/// Tests of the Swift package. Needs RUST_RESULTS (the file that
/// `cargo run -p ricemath-constants-wasm --example rust_results` prints); swift/gate.sh sets it.
final class RiceMathConstantsTests: XCTestCase {
    static let root: URL = {
        var dir = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
        while !FileManager.default.fileExists(atPath: dir.appendingPathComponent("capi/include/ricemath_constants.h").path) {
            let parent = dir.deletingLastPathComponent()
            if parent == dir { fatalError("repository root not found") }
            dir = parent
        }
        return dir
    }()

    func read(_ path: String) throws -> String {
        try String(contentsOf: Self.root.appendingPathComponent(path), encoding: .utf8)
    }

    func bits(_ v: Double) -> String {
        let s = String(v.bitPattern, radix: 16)
        return String(repeating: "0", count: 16 - s.count) + s
    }

    func fbits(_ s: String) -> Double { Double(bitPattern: UInt64(s, radix: 16) ?? 0) }

    func camel(_ snake: String) -> String {
        let p = snake.split(separator: "_").map(String.init)
        return p[0] + p.dropFirst().map { $0.prefix(1).uppercased() + $0.dropFirst() }.joined()
    }

    func throwing<T>(_ body: () throws -> T) -> ConstantsError? {
        do { _ = try body() } catch let e as ConstantsError { return e } catch { XCTFail("other error \(error)") }
        return nil
    }

    static var named: [(String, () throws -> Double, () throws -> Measured)] { [
        ("speed_of_light", Codata.speedOfLight, Codata.speedOfLightU),
        ("planck", Codata.planck, Codata.planckU),
        ("reduced_planck", Codata.reducedPlanck, Codata.reducedPlanckU),
        ("elementary_charge", Codata.elementaryCharge, Codata.elementaryChargeU),
        ("boltzmann", Codata.boltzmann, Codata.boltzmannU),
        ("avogadro", Codata.avogadro, Codata.avogadroU),
        ("gas_constant", Codata.gasConstant, Codata.gasConstantU),
        ("gravitation", Codata.gravitation, Codata.gravitationU),
        ("electron_mass", Codata.electronMass, Codata.electronMassU),
        ("proton_mass", Codata.protonMass, Codata.protonMassU),
        ("neutron_mass", Codata.neutronMass, Codata.neutronMassU),
        ("atomic_mass_constant", Codata.atomicMassConstant, Codata.atomicMassConstantU),
        ("fine_structure", Codata.fineStructure, Codata.fineStructureU),
        ("vacuum_permittivity", Codata.vacuumPermittivity, Codata.vacuumPermittivityU),
        ("vacuum_permeability", Codata.vacuumPermeability, Codata.vacuumPermeabilityU),
        ("stefan_boltzmann", Codata.stefanBoltzmann, Codata.stefanBoltzmannU),
        ("rydberg", Codata.rydberg, Codata.rydbergU),
        ("bohr_radius", Codata.bohrRadius, Codata.bohrRadiusU),
        ("bohr_magneton", Codata.bohrMagneton, Codata.bohrMagnetonU),
        ("faraday", Codata.faraday, Codata.faradayU),
    ] }

    // MARK: coverage

    /// The names of the header are read when the test runs. Each needs a call in the wrapper or a line in the tsv.
    func testCoverage() throws {
        let header = try read("capi/include/ricemath_constants.h")
        let wrapper = try FileManager.default.contentsOfDirectory(
            at: Self.root.appendingPathComponent("swift/Sources/RiceMathConstants"), includingPropertiesForKeys: nil)
            .filter { $0.pathExtension == "swift" }
            .map { try String(contentsOf: $0, encoding: .utf8) }.joined(separator: "\n")
        let page = try read("swift/README.md")
        var listed: [String: String] = [:]
        for line in try read("swift/not-in-this-package.tsv").split(separator: "\n") where !line.isEmpty {
            let f = line.split(separator: "\t", maxSplits: 1).map(String.init)
            XCTAssertEqual(f.count, 2, "line of not-in-this-package.tsv needs a function and a reason: \(line)")
            if f.count == 2 { listed[f[0]] = f[1] }
        }
        var names: [String] = []
        for line in header.split(separator: "\n") where line.hasPrefix("int32_t rm_constants_") {
            let rest = line.dropFirst("int32_t rm_constants_".count)
            if let end = rest.firstIndex(of: "(") { names.append(String(rest[..<end])) }
        }
        XCTAssertFalse(names.isEmpty, "the header has no function")
        for name in names {
            let called = wrapper.contains("rm_constants_\(name)(")
            let reason = listed[name]
            XCTAssertTrue(called || reason != nil, "no Swift call and no line in not-in-this-package.tsv for rm_constants_\(name)")
            XCTAssertTrue(page.contains("`\(camel(name))(") || reason != nil, "the page has no line for \(camel(name))")
            if let reason { XCTAssertTrue(page.contains(reason), "the page lacks the reason for \(name)") }
        }
        for name in listed.keys { XCTAssertTrue(names.contains(name), "tsv names a function that is not in the header: \(name)") }
    }

    // MARK: replay

    func testReplay() throws {
        guard let file = ProcessInfo.processInfo.environment["RUST_RESULTS"], !file.isEmpty else {
            XCTFail("RUST_RESULTS is not set (swift/gate.sh sets it)")
            return
        }
        let rows = try String(contentsOfFile: file, encoding: .utf8).split(separator: "\n").map { $0.split(separator: "\t", omittingEmptySubsequences: false).map(String.init) }
        var replayed = Set<String>()
        for r in rows {
            switch r[0] {
            case "constant":
                let i = Int(r[1])!
                let m = try Codata.measured(i)
                XCTAssertEqual(bits(m.value), r[3], "measured \(r[2])")
                XCTAssertEqual(bits(m.stdDev), r[4], "measured \(r[2])")
                XCTAssertEqual(bits(try Codata.value(i)), r[3], "value \(r[2])")
                XCTAssertEqual(bits(try Codata.uncertainty(i)), r[4], "uncertainty \(r[2])")
                XCTAssertEqual(bits(try Codata.relativeUncertainty(i)), r[5], "relative \(r[2])")
                XCTAssertEqual(try Codata.isExact(i), r[6] == "1", "exact \(r[2])")
                XCTAssertEqual(try Codata.unit(i), r[7], "unit \(r[2])")
                XCTAssertEqual(try Codata.name(i), r[8], "name \(r[2])")
                XCTAssertEqual(try Codata.key(i), r[2], "key \(r[2])")
                XCTAssertEqual(try Codata.fromKey(r[2]), i, "from_key \(r[2])")
                XCTAssertEqual(try Codata.find(r[2]), i, "find \(r[2])")
                // The Float form is the double result rounded to Float.
                XCTAssertEqual(try Codata.value(i, as: Float.self), Float(fbits(r[3])), "float value \(r[2])")
                XCTAssertEqual(try Codata.uncertainty(i, as: Float.self), Float(fbits(r[4])), "float uncertainty \(r[2])")
                XCTAssertEqual(try Codata.relativeUncertainty(i, as: Float.self), Float(fbits(r[5])), "float relative \(r[2])")
                let mf = try Codata.measured(i, as: Float.self)
                XCTAssertEqual(mf.value, Float(fbits(r[3])))
                XCTAssertEqual(mf.stdDev, Float(fbits(r[4])))
                replayed.formUnion(["value", "uncertainty", "relative_uncertainty", "is_exact", "measured", "unit", "name", "key", "from_key", "find"])
            case "year":
                let i = Int(r[1])!, y = Int(r[2])!
                if r[3] == "err" {
                    XCTAssertNotNil(throwing { try Codata.valueIn(i, y) }, "year err \(r[1])")
                    XCTAssertNotNil(throwing { try Codata.measuredIn(i, y) }, "year err \(r[1])")
                    XCTAssertNotNil(throwing { try Codata.isExactIn(i, y) }, "year err \(r[1])")
                } else {
                    let m = try Codata.measuredIn(i, y)
                    XCTAssertEqual(bits(m.value), r[3], "measured_in \(r[1]) \(r[2])")
                    XCTAssertEqual(bits(m.stdDev), r[4], "measured_in \(r[1]) \(r[2])")
                    XCTAssertEqual(bits(try Codata.valueIn(i, y)), r[3], "value_in \(r[1]) \(r[2])")
                    XCTAssertEqual(try Codata.isExactIn(i, y), r[5] == "1", "is_exact_in \(r[1]) \(r[2])")
                    XCTAssertEqual(try Codata.valueIn(i, y, as: Float.self), Float(fbits(r[3])))
                    XCTAssertEqual(try Codata.measuredIn(i, y, as: Float.self).stdDev, Float(fbits(r[4])))
                }
                replayed.formUnion(["value_in", "measured_in", "is_exact_in"])
            case "sigma":
                let i = Int(r[1])!, a = Int(r[2])!, b = Int(r[3])!
                if r[4] == "err" {
                    XCTAssertNotNil(throwing { try Codata.changeInSigma(i, a, b) }, "sigma err")
                } else {
                    XCTAssertEqual(bits(try Codata.changeInSigma(i, a, b)), r[4], "sigma \(r[1]) \(r[2]) \(r[3])")
                    XCTAssertEqual(try Codata.changeInSigma(i, a, b, as: Float.self), Float(fbits(r[4])))
                }
                replayed.insert("change_in_sigma")
            case "named":
                guard let entry = Self.named.first(where: { $0.0 == r[1] }) else {
                    XCTFail("no Swift call for named constant \(r[1])")
                    continue
                }
                let plain = try entry.1()
                let u = try entry.2()
                XCTAssertEqual(bits(plain), r[2], r[1])
                XCTAssertEqual(bits(u.value), r[2], r[1] + "_u")
                XCTAssertEqual(bits(u.stdDev), r[3], r[1] + "_u")
                replayed.formUnion([r[1], r[1] + "_u"])
            case "year_main":
                XCTAssertEqual(try Codata.codataYear(), Int(r[1])!, "codata_year")
                replayed.insert("codata_year")
            case "years":
                XCTAssertEqual(try Codata.years().map(String.init).joined(separator: ","), r[1].replacingOccurrences(of: " ", with: "").trimmingCharacters(in: CharacterSet(charactersIn: "[]")), "years")
                replayed.insert("years")
            default:
                break
            }
        }
        XCTAssertGreaterThan(rows.count, 1000, "enough rows replayed")
        let header = try read("capi/include/ricemath_constants.h")
        for line in header.split(separator: "\n") where line.hasPrefix("int32_t rm_constants_") {
            let name = String(line.dropFirst("int32_t rm_constants_".count).prefix { $0 != "(" })
            if !replayed.contains(name) {
                print("NO-REPLAY-DATA: \(name): the replay data has no row for it; the direct tests cover it")
            }
        }
    }

    func testFixtures() throws {
        func table(_ name: String) throws -> [[String: String]] {
            let lines = try read("tests/data/" + name).split(separator: "\n").map(String.init)
            let head = lines[0].split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
            return lines.dropFirst().filter { !$0.isEmpty }.map { line in
                let f = line.split(separator: "\t", omittingEmptySubsequences: false).map(String.init)
                return Dictionary(uniqueKeysWithValues: zip(head, f))
            }
        }
        for row in try table("named_constants.tsv") {
            let want = Double(row["expected"]!)!
            guard let entry = Self.named.first(where: { camel($0.0) == camel(row["function"]!) || $0.0 == row["function"]! }) else {
                XCTFail("no Swift call for \(row["function"]!)")
                continue
            }
            XCTAssertLessThanOrEqual(abs(try entry.1() - want), 1e-15 * abs(want), row["function"]!)
            XCTAssertEqual(try Codata.measured(try Codata.fromKey(row["key"]!)).stdDev, Double(row["uncertainty"]!)!, "uncertainty \(row["key"]!)")
        }
        for row in try table("earlier_years.tsv") {
            let want = Double(row["expected"]!)!
            let year = Int(row["year"]!)!
            let c = try Codata.fromKey(row["key"]!)
            if row["kind"] == "value" {
                XCTAssertLessThanOrEqual(abs(try Codata.valueIn(c, year) - want), 1e-15 * abs(want), "value_in \(row["key"]!)")
            } else {
                let from = Int(row["from_year"]!)!
                let m = try Codata.measuredIn(c, from)
                let tol = 3e-16 * abs(m.value) / m.stdDev + 1e-12 * abs(want)
                XCTAssertLessThanOrEqual(abs(try Codata.changeInSigma(c, from, year) - want), tol, "change_in_sigma \(row["key"]!)")
            }
        }
        for row in try table("codata_relations.tsv") {
            XCTAssertEqual(try Codata.key(try Codata.fromKey(row["key"]!)), row["key"]!)
        }
    }

    // MARK: errors

    func rejected<T>(_ argument: String, _ what: String, _ body: () throws -> T) {
        guard let e = throwing(body) else { return XCTFail("\(what) does not throw") }
        XCTAssertEqual(e.argument, argument, what)
        XCTAssertFalse(e.reason.isEmpty, what)
        XCTAssertTrue(e.description.contains(argument), what)
    }

    func testErrors() throws {
        rejected("c", "value(100000)") { try Codata.value(100000) }
        XCTAssertEqual(throwing { try Codata.value(-1) }?.kind, .invalidInput)
        rejected("year", "value_in 2018") { try Codata.valueIn(0, 2018) }
        XCTAssertEqual(throwing { try Codata.valueIn(0, 2018) }?.reason, "the library has no adjustment of this year, see `years()`")
        rejected("year", "value_in 65000") { try Codata.valueIn(0, 65000) }
        rejected("year", "value_in 65536") { try Codata.valueIn(0, 65536) }
        rejected("year", "value_in -1") { try Codata.valueIn(0, -1) }
        rejected("from_year", "sigma from") { try Codata.changeInSigma(0, 2022, 2014) }
        rejected("to_year", "sigma to") { try Codata.changeInSigma(0, 2014, 2018) }
        rejected("text", "find") { try Codata.find("no such constant") }
        rejected("text", "from_key case") { try Codata.fromKey("Planck") }
        rejected("text", "find long") { try Codata.find(String(repeating: "x", count: 300)) }
        for _ in 0..<2000 { XCTAssertNotNil(throwing { try Codata.find("nope") }) }
        XCTAssertEqual(try Codata.value(try Codata.fromKey("speed_of_light")), 299792458.0, "works after errors")
        let all = try Codata.list()
        XCTAssertEqual(try Codata.search("").count, all.count)
        XCTAssertTrue(try Codata.search("planck").contains(try Codata.fromKey("planck")))
        XCTAssertEqual(try Codata.speedOfLightU(), Measured(value: 299792458.0, stdDev: 0.0))
        XCTAssertEqual(try Codata.speedOfLightU(as: Float.self), MeasuredFloat(Measured(value: 299792458.0, stdDev: 0.0)))
        XCTAssertEqual(try Codata.speedOfLight(as: Float.self), 299792458.0)
        XCTAssertEqual(try Codata.isExact(try Codata.fromKey("speed_of_light")), true)
        XCTAssertEqual(String(format: "%.10E", try Codata.measured(try Codata.fromKey("electron_mass")).value), "9.1093837139E-31")
        XCTAssertEqual(try Codata.years().last, try Codata.codataYear())
    }

    // MARK: four threads

    func testFourThreads() throws {
        let all = try Codata.list()
        let failed = NSLock()
        nonisolated(unsafe) var count = 0
        let group = DispatchGroup()
        for _ in 0..<4 {
            group.enter()
            Thread.detachNewThread {
                var bad = 0
                for _ in 0..<20 {
                    for i in all {
                        guard let m = try? Codata.measured(i), let v = try? Codata.value(i),
                              let k = try? Codata.key(i), let back = try? Codata.fromKey(k), m.value == v, back == i
                        else { bad += 1; continue }
                    }
                    if (try? Codata.find("nope")) != nil { bad += 1 }
                }
                failed.lock(); count += bad; failed.unlock()
                group.leave()
            }
        }
        group.wait()
        XCTAssertEqual(count, 0, "4 threads: mismatches")
    }
}
