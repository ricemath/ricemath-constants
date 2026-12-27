package com.ricemath.constants.kotlin

import com.ricemath.constants.Codata
import com.ricemath.constants.Measurement

/**
 * A value with its standard uncertainty, both in the unit of the constant.
 *
 * @property value the value.
 * @property stdDev the standard uncertainty; 0.0 for an exact constant.
 */
data class Measured(val value: Double, val stdDev: Double)

private fun Measurement.toMeasured(): Measured = Measured(value(), stdDev())

/** Kotlin layer over the Java class `Codata`. It does no calculation and makes no native call. */
object Constants {
    /**
     * The value of constant [constant], in its unit.
     * @param constant index of the constant.
     */
    fun value(constant: Int): Double = Codata.value(constant)

    /**
     * The standard uncertainty of [constant], in its unit; 0.0 when exact.
     * @param constant index of the constant.
     */
    fun uncertainty(constant: Int): Double = Codata.uncertainty(constant)

    /**
     * The relative standard uncertainty of [constant]; no unit.
     * @param constant index of the constant.
     */
    fun relativeUncertainty(constant: Int): Double = Codata.relativeUncertainty(constant)

    /**
     * True when [constant] is exact.
     * @param constant index of the constant.
     */
    fun isExact(constant: Int): Boolean = Codata.isExact(constant)

    /**
     * The value and standard uncertainty of [constant], in its unit.
     * @param constant index of the constant.
     */
    fun measured(constant: Int): Measured = Codata.measured(constant).toMeasured()

    /**
     * The unit of [constant] as text.
     * @param constant index of the constant.
     */
    fun unit(constant: Int): String = Codata.unit(constant)

    /**
     * The name of [constant] in plain words.
     * @param constant index of the constant.
     */
    fun name(constant: Int): String = Codata.name(constant)

    /**
     * The key of [constant] in snake case.
     * @param constant index of the constant.
     */
    fun key(constant: Int): String = Codata.key(constant)

    /**
     * The index of the constant that matches [text] (key, symbol or name).
     * @param text the text to find.
     */
    fun find(text: String): Int = Codata.find(text)

    /**
     * The index of the constant with this exact key.
     * @param key the key, case-sensitive.
     */
    fun fromKey(key: String): Int = Codata.fromKey(key)

    /**
     * The indexes of the constants that match [text]; an empty text matches all.
     * @param text the text to search.
     */
    fun search(text: String = ""): IntArray = Codata.search(text)

    /** The indexes of all constants, in the order of the table. */
    fun list(): IntArray = Codata.list()

    /** The year of the CODATA adjustment of the main table. */
    fun codataYear(): Int = Codata.codataYear()

    /** The years of the adjustments that the library has, from the oldest. */
    fun years(): IntArray = Codata.years()

    /**
     * The value of [constant] in the adjustment of [year], in its unit.
     * @param constant index of the constant.
     * @param year whole number from 0 to 65535.
     */
    fun valueIn(constant: Int, year: Int): Double = Codata.valueIn(constant, year)

    /**
     * The value and standard uncertainty of [constant] in the adjustment of [year].
     * @param constant index of the constant.
     * @param year whole number from 0 to 65535.
     */
    fun measuredIn(constant: Int, year: Int): Measured = Codata.measuredIn(constant, year).toMeasured()

    /**
     * True when [constant] is exact in the adjustment of [year].
     * @param constant index of the constant.
     * @param year whole number from 0 to 65535.
     */
    fun isExactIn(constant: Int, year: Int): Boolean = Codata.isExactIn(constant, year)

    /**
     * The change of [constant] between two adjustments, in units of the earlier standard uncertainty.
     * @param constant index of the constant.
     * @param fromYear the earlier year.
     * @param toYear the later year.
     */
    fun changeInSigma(constant: Int, fromYear: Int, toYear: Int): Double =
        Codata.changeInSigma(constant, fromYear, toYear)

    /** The value of the speed of light in vacuum, in m s-1. */
    fun speedOfLight(): Double = Codata.speedOfLight()

    /** The value and standard uncertainty of the speed of light in vacuum, both in m s-1. */
    fun speedOfLightU(): Measured = Codata.speedOfLightU().toMeasured()

    /** The value of the Planck constant, in J Hz-1. */
    fun planck(): Double = Codata.planck()

    /** The value and standard uncertainty of the Planck constant, both in J Hz-1. */
    fun planckU(): Measured = Codata.planckU().toMeasured()

    /** The value of the reduced Planck constant, in Js. */
    fun reducedPlanck(): Double = Codata.reducedPlanck()

    /** The value and standard uncertainty of the reduced Planck constant, both in Js. */
    fun reducedPlanckU(): Measured = Codata.reducedPlanckU().toMeasured()

    /** The value of the elementary charge, in C. */
    fun elementaryCharge(): Double = Codata.elementaryCharge()

    /** The value and standard uncertainty of the elementary charge, both in C. */
    fun elementaryChargeU(): Measured = Codata.elementaryChargeU().toMeasured()

    /** The value of the Boltzmann constant, in J K-1. */
    fun boltzmann(): Double = Codata.boltzmann()

    /** The value and standard uncertainty of the Boltzmann constant, both in J K-1. */
    fun boltzmannU(): Measured = Codata.boltzmannU().toMeasured()

    /** The value of the Avogadro constant, in mol-1. */
    fun avogadro(): Double = Codata.avogadro()

    /** The value and standard uncertainty of the Avogadro constant, both in mol-1. */
    fun avogadroU(): Measured = Codata.avogadroU().toMeasured()

    /** The value of the molar gas constant, in J mol-1 K-1. */
    fun gasConstant(): Double = Codata.gasConstant()

    /** The value and standard uncertainty of the molar gas constant, both in J mol-1 K-1. */
    fun gasConstantU(): Measured = Codata.gasConstantU().toMeasured()

    /** The value of the Newtonian constant of gravitation, in m3 kg-1 s-2. */
    fun gravitation(): Double = Codata.gravitation()

    /** The value and standard uncertainty of the Newtonian constant of gravitation, both in m3 kg-1 s-2. */
    fun gravitationU(): Measured = Codata.gravitationU().toMeasured()

    /** The value of the electron mass, in kg. */
    fun electronMass(): Double = Codata.electronMass()

    /** The value and standard uncertainty of the electron mass, both in kg. */
    fun electronMassU(): Measured = Codata.electronMassU().toMeasured()

    /** The value of the proton mass, in kg. */
    fun protonMass(): Double = Codata.protonMass()

    /** The value and standard uncertainty of the proton mass, both in kg. */
    fun protonMassU(): Measured = Codata.protonMassU().toMeasured()

    /** The value of the neutron mass, in kg. */
    fun neutronMass(): Double = Codata.neutronMass()

    /** The value and standard uncertainty of the neutron mass, both in kg. */
    fun neutronMassU(): Measured = Codata.neutronMassU().toMeasured()

    /** The value of the atomic mass constant, in kg. */
    fun atomicMassConstant(): Double = Codata.atomicMassConstant()

    /** The value and standard uncertainty of the atomic mass constant, both in kg. */
    fun atomicMassConstantU(): Measured = Codata.atomicMassConstantU().toMeasured()

    /** The value of the fine-structure constant, in 1. */
    fun fineStructure(): Double = Codata.fineStructure()

    /** The value and standard uncertainty of the fine-structure constant, both in 1. */
    fun fineStructureU(): Measured = Codata.fineStructureU().toMeasured()

    /** The value of the vacuum electric permittivity, in F m-1. */
    fun vacuumPermittivity(): Double = Codata.vacuumPermittivity()

    /** The value and standard uncertainty of the vacuum electric permittivity, both in F m-1. */
    fun vacuumPermittivityU(): Measured = Codata.vacuumPermittivityU().toMeasured()

    /** The value of the vacuum magnetic permeability, in N A-2. */
    fun vacuumPermeability(): Double = Codata.vacuumPermeability()

    /** The value and standard uncertainty of the vacuum magnetic permeability, both in N A-2. */
    fun vacuumPermeabilityU(): Measured = Codata.vacuumPermeabilityU().toMeasured()

    /** The value of the Stefan-Boltzmann constant, in W m-2 K-4. */
    fun stefanBoltzmann(): Double = Codata.stefanBoltzmann()

    /** The value and standard uncertainty of the Stefan-Boltzmann constant, both in W m-2 K-4. */
    fun stefanBoltzmannU(): Measured = Codata.stefanBoltzmannU().toMeasured()

    /** The value of the Rydberg constant, in m-1. */
    fun rydberg(): Double = Codata.rydberg()

    /** The value and standard uncertainty of the Rydberg constant, both in m-1. */
    fun rydbergU(): Measured = Codata.rydbergU().toMeasured()

    /** The value of the Bohr radius, in m. */
    fun bohrRadius(): Double = Codata.bohrRadius()

    /** The value and standard uncertainty of the Bohr radius, both in m. */
    fun bohrRadiusU(): Measured = Codata.bohrRadiusU().toMeasured()

    /** The value of the Bohr magneton, in J T-1. */
    fun bohrMagneton(): Double = Codata.bohrMagneton()

    /** The value and standard uncertainty of the Bohr magneton, both in J T-1. */
    fun bohrMagnetonU(): Measured = Codata.bohrMagnetonU().toMeasured()

    /** The value of the Faraday constant, in C mol-1. */
    fun faraday(): Double = Codata.faraday()

    /** The value and standard uncertainty of the Faraday constant, both in C mol-1. */
    fun faradayU(): Measured = Codata.faradayU().toMeasured()
}
