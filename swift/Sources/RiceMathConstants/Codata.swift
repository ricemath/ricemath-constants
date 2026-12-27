import CRiceMathConstants

/// The recommended values of the fundamental physical constants (CODATA), as static functions.
/// A constant is an `Int` index. Every function is thread safe.
public enum Codata {
    // MARK: Constants by index

    /// The value of constant `c`, in its unit (see `unit`).
    public static func value(_ c: Int) throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_value(try index(c), &out, &detail), detail)
        return out
    }

    /// The value of constant `c`, as `Float`.
    public static func value(_ c: Int, as type: Float.Type) throws -> Float {
        Float(try value(c))
    }

    /// The standard uncertainty of `c`, in its unit. It is 0 for an exact constant.
    public static func uncertainty(_ c: Int) throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_uncertainty(try index(c), &out, &detail), detail)
        return out
    }

    /// The standard uncertainty of `c`, as `Float`.
    public static func uncertainty(_ c: Int, as type: Float.Type) throws -> Float {
        Float(try uncertainty(c))
    }

    /// The relative standard uncertainty of `c`. It has no unit.
    public static func relativeUncertainty(_ c: Int) throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_relative_uncertainty(try index(c), &out, &detail), detail)
        return out
    }

    /// The relative standard uncertainty of `c`, as `Float`.
    public static func relativeUncertainty(_ c: Int, as type: Float.Type) throws -> Float {
        Float(try relativeUncertainty(c))
    }

    /// True when `c` is exact (no uncertainty).
    public static func isExact(_ c: Int) throws -> Bool {
        var out: Int32 = 0
        var detail = rm_constants_detail()
        try check(rm_constants_is_exact(try index(c), &out, &detail), detail)
        return out != 0
    }

    /// The value and the standard uncertainty of `c`, in its unit.
    public static func measured(_ c: Int) throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_measured(try index(c), &value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and the standard uncertainty of `c`, as `Float`.
    public static func measured(_ c: Int, as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try measured(c))
    }

    // MARK: Text

    private static func string(
        _ c: Int,
        _ call: (UInt32, UnsafeMutablePointer<CChar>?, Int, UnsafeMutablePointer<Int>?, UnsafeMutablePointer<rm_constants_detail>?) -> Int32
    ) throws -> String {
        let i = try index(c)
        var capacity = 256
        while true {
            var buffer = [CChar](repeating: 0, count: capacity)
            var needed = 0
            var detail = rm_constants_detail()
            let status = call(i, &buffer, capacity, &needed, &detail)
            if status == Int32(RM_CONSTANTS_LENGTH) && needed > capacity {
                capacity = needed
                continue
            }
            try check(status, detail)
            return String(decoding: buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }, as: UTF8.self)
        }
    }

    /// The unit of `c` as text, for example `m s-1`. A number with no unit gives `1`.
    public static func unit(_ c: Int) throws -> String {
        try string(c) { rm_constants_unit($0, $1, $2, $3, $4) }
    }

    /// The name of `c` in plain words.
    public static func name(_ c: Int) throws -> String {
        try string(c) { rm_constants_name($0, $1, $2, $3, $4) }
    }

    /// The key of `c` in snake case.
    public static func key(_ c: Int) throws -> String {
        try string(c) { rm_constants_key($0, $1, $2, $3, $4) }
    }

    private static func lookup(
        _ text: String,
        _ call: (UnsafePointer<CChar>?, Int, UnsafeMutablePointer<UInt32>?, UnsafeMutablePointer<rm_constants_detail>?) -> Int32
    ) throws -> Int {
        let bytes = Array(text.utf8CString)
        var out: UInt32 = 0
        var detail = rm_constants_detail()
        let status = bytes.withUnsafeBufferPointer { call($0.baseAddress, bytes.count - 1, &out, &detail) }
        try check(status, detail)
        return Int(out)
    }

    /// The index of the constant that matches `text` (key, symbol or name).
    public static func find(_ text: String) throws -> Int {
        try lookup(text) { rm_constants_find($0, $1, $2, $3) }
    }

    /// The index of the constant with this exact key (case-sensitive).
    public static func fromKey(_ text: String) throws -> Int {
        try lookup(text) { rm_constants_from_key($0, $1, $2, $3) }
    }

    /// The indexes of the constants that match `text`. An empty text matches all.
    public static func search(_ text: String) throws -> [Int] {
        let bytes = Array(text.utf8CString)
        var capacity = 512
        while true {
            var out = [UInt32](repeating: 0, count: capacity)
            var count = 0
            var detail = rm_constants_detail()
            let status = bytes.withUnsafeBufferPointer {
                rm_constants_search($0.baseAddress, bytes.count - 1, &out, capacity, &count, &detail)
            }
            try check(status, detail)
            if count > capacity {
                capacity = count
                continue
            }
            return out.prefix(count).map { Int($0) }
        }
    }

    /// The indexes of all constants, in the order of the table.
    public static func list() throws -> [Int] {
        var capacity = 512
        while true {
            var out = [UInt32](repeating: 0, count: capacity)
            var count = 0
            var detail = rm_constants_detail()
            let status = rm_constants_list(&out, capacity, &count, &detail)
            if status == Int32(RM_CONSTANTS_LENGTH) && count > capacity {
                capacity = count
                continue
            }
            try check(status, detail)
            return out.prefix(count).map { Int($0) }
        }
    }

    // MARK: Adjustments

    /// The year of the CODATA adjustment of the main table.
    public static func codataYear() throws -> Int {
        var out: UInt16 = 0
        var detail = rm_constants_detail()
        try check(rm_constants_codata_year(&out, &detail), detail)
        return Int(out)
    }

    /// The years of the adjustments that the library has, from the oldest.
    public static func years() throws -> [Int] {
        var capacity = 64
        while true {
            var out = [UInt16](repeating: 0, count: capacity)
            var count = 0
            var detail = rm_constants_detail()
            let status = rm_constants_years(&out, capacity, &count, &detail)
            if status == Int32(RM_CONSTANTS_LENGTH) && count > capacity {
                capacity = count
                continue
            }
            try check(status, detail)
            return out.prefix(count).map { Int($0) }
        }
    }

    /// The value of `c` in the adjustment of `year`, in its unit.
    public static func valueIn(_ c: Int, _ year: Int) throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_value_in(try index(c), try RiceMathConstants.year(year), &out, &detail), detail)
        return out
    }

    /// The value of `c` in the adjustment of `year`, as `Float`.
    public static func valueIn(_ c: Int, _ year: Int, as type: Float.Type) throws -> Float {
        Float(try valueIn(c, year))
    }

    /// The value and standard uncertainty of `c` in the adjustment of `year`.
    public static func measuredIn(_ c: Int, _ year: Int) throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(
            rm_constants_measured_in(try index(c), try RiceMathConstants.year(year), &value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of `c` in the adjustment of `year`, as `Float`.
    public static func measuredIn(_ c: Int, _ year: Int, as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try measuredIn(c, year))
    }

    /// True when `c` is exact in the adjustment of `year`.
    public static func isExactIn(_ c: Int, _ year: Int) throws -> Bool {
        var out: Int32 = 0
        var detail = rm_constants_detail()
        try check(rm_constants_is_exact_in(try index(c), try RiceMathConstants.year(year), &out, &detail), detail)
        return out != 0
    }

    /// The change of `c` between two adjustments, in units of the earlier standard uncertainty.
    public static func changeInSigma(_ c: Int, _ fromYear: Int, _ toYear: Int) throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(
            rm_constants_change_in_sigma(
                try index(c), try RiceMathConstants.year(fromYear, "from_year"),
                try RiceMathConstants.year(toYear, "to_year"), &out, &detail),
            detail)
        return out
    }

    /// The change of `c` between two adjustments, as `Float`.
    public static func changeInSigma(_ c: Int, _ fromYear: Int, _ toYear: Int, as type: Float.Type) throws -> Float {
        Float(try changeInSigma(c, fromYear, toYear))
    }

    // MARK: Named constants

    /// The value of the speed of light in vacuum, in m s-1.
    public static func speedOfLight() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_speed_of_light(&out, &detail), detail)
        return out
    }

    /// The value of the speed of light in vacuum, in m s-1, as `Float`.
    public static func speedOfLight(as type: Float.Type) throws -> Float {
        Float(try speedOfLight())
    }

    /// The value and standard uncertainty of the speed of light in vacuum, both in m s-1.
    public static func speedOfLightU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_speed_of_light_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the speed of light in vacuum, both in m s-1, as `Float`.
    public static func speedOfLightU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try speedOfLightU())
    }

    /// The value of the Planck constant, in J Hz-1.
    public static func planck() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_planck(&out, &detail), detail)
        return out
    }

    /// The value of the Planck constant, in J Hz-1, as `Float`.
    public static func planck(as type: Float.Type) throws -> Float {
        Float(try planck())
    }

    /// The value and standard uncertainty of the Planck constant, both in J Hz-1.
    public static func planckU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_planck_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Planck constant, both in J Hz-1, as `Float`.
    public static func planckU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try planckU())
    }

    /// The value of the reduced Planck constant, in Js.
    public static func reducedPlanck() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_reduced_planck(&out, &detail), detail)
        return out
    }

    /// The value of the reduced Planck constant, in Js, as `Float`.
    public static func reducedPlanck(as type: Float.Type) throws -> Float {
        Float(try reducedPlanck())
    }

    /// The value and standard uncertainty of the reduced Planck constant, both in Js.
    public static func reducedPlanckU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_reduced_planck_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the reduced Planck constant, both in Js, as `Float`.
    public static func reducedPlanckU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try reducedPlanckU())
    }

    /// The value of the elementary charge, in C.
    public static func elementaryCharge() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_elementary_charge(&out, &detail), detail)
        return out
    }

    /// The value of the elementary charge, in C, as `Float`.
    public static func elementaryCharge(as type: Float.Type) throws -> Float {
        Float(try elementaryCharge())
    }

    /// The value and standard uncertainty of the elementary charge, both in C.
    public static func elementaryChargeU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_elementary_charge_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the elementary charge, both in C, as `Float`.
    public static func elementaryChargeU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try elementaryChargeU())
    }

    /// The value of the Boltzmann constant, in J K-1.
    public static func boltzmann() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_boltzmann(&out, &detail), detail)
        return out
    }

    /// The value of the Boltzmann constant, in J K-1, as `Float`.
    public static func boltzmann(as type: Float.Type) throws -> Float {
        Float(try boltzmann())
    }

    /// The value and standard uncertainty of the Boltzmann constant, both in J K-1.
    public static func boltzmannU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_boltzmann_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Boltzmann constant, both in J K-1, as `Float`.
    public static func boltzmannU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try boltzmannU())
    }

    /// The value of the Avogadro constant, in mol-1.
    public static func avogadro() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_avogadro(&out, &detail), detail)
        return out
    }

    /// The value of the Avogadro constant, in mol-1, as `Float`.
    public static func avogadro(as type: Float.Type) throws -> Float {
        Float(try avogadro())
    }

    /// The value and standard uncertainty of the Avogadro constant, both in mol-1.
    public static func avogadroU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_avogadro_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Avogadro constant, both in mol-1, as `Float`.
    public static func avogadroU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try avogadroU())
    }

    /// The value of the molar gas constant, in J mol-1 K-1.
    public static func gasConstant() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_gas_constant(&out, &detail), detail)
        return out
    }

    /// The value of the molar gas constant, in J mol-1 K-1, as `Float`.
    public static func gasConstant(as type: Float.Type) throws -> Float {
        Float(try gasConstant())
    }

    /// The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1.
    public static func gasConstantU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_gas_constant_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1, as `Float`.
    public static func gasConstantU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try gasConstantU())
    }

    /// The value of the Newtonian constant of gravitation, in m3 kg-1 s-2.
    public static func gravitation() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_gravitation(&out, &detail), detail)
        return out
    }

    /// The value of the Newtonian constant of gravitation, in m3 kg-1 s-2, as `Float`.
    public static func gravitation(as type: Float.Type) throws -> Float {
        Float(try gravitation())
    }

    /// The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2.
    public static func gravitationU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_gravitation_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2, as `Float`.
    public static func gravitationU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try gravitationU())
    }

    /// The value of the electron mass, in kg.
    public static func electronMass() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_electron_mass(&out, &detail), detail)
        return out
    }

    /// The value of the electron mass, in kg, as `Float`.
    public static func electronMass(as type: Float.Type) throws -> Float {
        Float(try electronMass())
    }

    /// The value and standard uncertainty of the electron mass, both in kg.
    public static func electronMassU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_electron_mass_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the electron mass, both in kg, as `Float`.
    public static func electronMassU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try electronMassU())
    }

    /// The value of the proton mass, in kg.
    public static func protonMass() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_proton_mass(&out, &detail), detail)
        return out
    }

    /// The value of the proton mass, in kg, as `Float`.
    public static func protonMass(as type: Float.Type) throws -> Float {
        Float(try protonMass())
    }

    /// The value and standard uncertainty of the proton mass, both in kg.
    public static func protonMassU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_proton_mass_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the proton mass, both in kg, as `Float`.
    public static func protonMassU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try protonMassU())
    }

    /// The value of the neutron mass, in kg.
    public static func neutronMass() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_neutron_mass(&out, &detail), detail)
        return out
    }

    /// The value of the neutron mass, in kg, as `Float`.
    public static func neutronMass(as type: Float.Type) throws -> Float {
        Float(try neutronMass())
    }

    /// The value and standard uncertainty of the neutron mass, both in kg.
    public static func neutronMassU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_neutron_mass_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the neutron mass, both in kg, as `Float`.
    public static func neutronMassU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try neutronMassU())
    }

    /// The value of the atomic mass constant, in kg.
    public static func atomicMassConstant() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_atomic_mass_constant(&out, &detail), detail)
        return out
    }

    /// The value of the atomic mass constant, in kg, as `Float`.
    public static func atomicMassConstant(as type: Float.Type) throws -> Float {
        Float(try atomicMassConstant())
    }

    /// The value and standard uncertainty of the atomic mass constant, both in kg.
    public static func atomicMassConstantU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_atomic_mass_constant_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the atomic mass constant, both in kg, as `Float`.
    public static func atomicMassConstantU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try atomicMassConstantU())
    }

    /// The value of the fine-structure constant, in 1.
    public static func fineStructure() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_fine_structure(&out, &detail), detail)
        return out
    }

    /// The value of the fine-structure constant, in 1, as `Float`.
    public static func fineStructure(as type: Float.Type) throws -> Float {
        Float(try fineStructure())
    }

    /// The value and standard uncertainty of the fine-structure constant, both in 1.
    public static func fineStructureU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_fine_structure_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the fine-structure constant, both in 1, as `Float`.
    public static func fineStructureU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try fineStructureU())
    }

    /// The value of the vacuum electric permittivity, in F m-1.
    public static func vacuumPermittivity() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_vacuum_permittivity(&out, &detail), detail)
        return out
    }

    /// The value of the vacuum electric permittivity, in F m-1, as `Float`.
    public static func vacuumPermittivity(as type: Float.Type) throws -> Float {
        Float(try vacuumPermittivity())
    }

    /// The value and standard uncertainty of the vacuum electric permittivity, both in F m-1.
    public static func vacuumPermittivityU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_vacuum_permittivity_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the vacuum electric permittivity, both in F m-1, as `Float`.
    public static func vacuumPermittivityU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try vacuumPermittivityU())
    }

    /// The value of the vacuum magnetic permeability, in N A-2.
    public static func vacuumPermeability() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_vacuum_permeability(&out, &detail), detail)
        return out
    }

    /// The value of the vacuum magnetic permeability, in N A-2, as `Float`.
    public static func vacuumPermeability(as type: Float.Type) throws -> Float {
        Float(try vacuumPermeability())
    }

    /// The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2.
    public static func vacuumPermeabilityU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_vacuum_permeability_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2, as `Float`.
    public static func vacuumPermeabilityU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try vacuumPermeabilityU())
    }

    /// The value of the Stefan-Boltzmann constant, in W m-2 K-4.
    public static func stefanBoltzmann() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_stefan_boltzmann(&out, &detail), detail)
        return out
    }

    /// The value of the Stefan-Boltzmann constant, in W m-2 K-4, as `Float`.
    public static func stefanBoltzmann(as type: Float.Type) throws -> Float {
        Float(try stefanBoltzmann())
    }

    /// The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4.
    public static func stefanBoltzmannU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_stefan_boltzmann_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4, as `Float`.
    public static func stefanBoltzmannU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try stefanBoltzmannU())
    }

    /// The value of the Rydberg constant, in m-1.
    public static func rydberg() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_rydberg(&out, &detail), detail)
        return out
    }

    /// The value of the Rydberg constant, in m-1, as `Float`.
    public static func rydberg(as type: Float.Type) throws -> Float {
        Float(try rydberg())
    }

    /// The value and standard uncertainty of the Rydberg constant, both in m-1.
    public static func rydbergU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_rydberg_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Rydberg constant, both in m-1, as `Float`.
    public static func rydbergU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try rydbergU())
    }

    /// The value of the Bohr radius, in m.
    public static func bohrRadius() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_bohr_radius(&out, &detail), detail)
        return out
    }

    /// The value of the Bohr radius, in m, as `Float`.
    public static func bohrRadius(as type: Float.Type) throws -> Float {
        Float(try bohrRadius())
    }

    /// The value and standard uncertainty of the Bohr radius, both in m.
    public static func bohrRadiusU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_bohr_radius_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Bohr radius, both in m, as `Float`.
    public static func bohrRadiusU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try bohrRadiusU())
    }

    /// The value of the Bohr magneton, in J T-1.
    public static func bohrMagneton() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_bohr_magneton(&out, &detail), detail)
        return out
    }

    /// The value of the Bohr magneton, in J T-1, as `Float`.
    public static func bohrMagneton(as type: Float.Type) throws -> Float {
        Float(try bohrMagneton())
    }

    /// The value and standard uncertainty of the Bohr magneton, both in J T-1.
    public static func bohrMagnetonU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_bohr_magneton_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Bohr magneton, both in J T-1, as `Float`.
    public static func bohrMagnetonU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try bohrMagnetonU())
    }

    /// The value of the Faraday constant, in C mol-1.
    public static func faraday() throws -> Double {
        var out = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_faraday(&out, &detail), detail)
        return out
    }

    /// The value of the Faraday constant, in C mol-1, as `Float`.
    public static func faraday(as type: Float.Type) throws -> Float {
        Float(try faraday())
    }

    /// The value and standard uncertainty of the Faraday constant, both in C mol-1.
    public static func faradayU() throws -> Measured {
        var value = 0.0
        var stdDev = 0.0
        var detail = rm_constants_detail()
        try check(rm_constants_faraday_u(&value, &stdDev, &detail), detail)
        return Measured(value: value, stdDev: stdDev)
    }

    /// The value and standard uncertainty of the Faraday constant, both in C mol-1, as `Float`.
    public static func faradayU(as type: Float.Type) throws -> MeasuredFloat {
        MeasuredFloat(try faradayU())
    }
}
