import XCTest

@testable import RiceMathConstants

/// The `F32` forms: one call for each form, compared with the plain function rounded one time.
final class F32FormsTests: XCTestCase {
    func testNamedForms() throws {
        // Each pair is a plain function and its `F32` form; the test finds them by the table `randomCalls`.
        for name in ["speed_of_light", "planck", "avogadro", "gravitation", "fine_structure", "faraday"] {
            guard case .d(let plain)? = try randomCalls[name]?([]), case .f(let form)? = try randomCalls[name + "_f32"]?([]) else {
                XCTFail("no call for \(name)")
                continue
            }
            XCTAssertEqual(form.bitPattern, Float(plain).bitPattern, name)
        }
        XCTAssertEqual(try Codata.speedOfLightF32(), Float(299_792_458))
    }

    func testYearForms() throws {
        let planck = try Codata.fromKey("planck")
        XCTAssertEqual(try Codata.valueInF32(planck, 2014), Float(try Codata.valueIn(planck, 2014)))
        let m = try Codata.measuredInF32(planck, 2014)
        let plain = try Codata.measuredIn(planck, 2014)
        XCTAssertEqual(m.value, Float(plain.value))
        XCTAssertEqual(m.stdDev, Float(plain.stdDev))
        XCTAssertEqual(try Codata.changeInSigmaF32(planck, 2010, 2014), Float(try Codata.changeInSigma(planck, 2010, 2014)))
    }

    /// A value above the range of single precision is not a fault of the wrapper: the C library answers, Swift throws or returns.
    func testErrors() throws {
        XCTAssertNotNil(throwing { try Codata.valueInF32(0, 2018) })
        XCTAssertNotNil(throwing { try Codata.valueInF32(-1, 2014) })
        XCTAssertNotNil(throwing { try Codata.measuredInF32(0, 70000) })
        XCTAssertNotNil(throwing { try Codata.changeInSigmaF32(0, 2010, 2018) })
    }

    func throwing<T>(_ body: () throws -> T) -> ConstantsError? {
        do { _ = try body() } catch let e as ConstantsError { return e } catch { XCTFail("other error \(error)") }
        return nil
    }
}
