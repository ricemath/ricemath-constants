/** Load the adjacent Wasm file, or replace it with caller-provided bytes. */
export function load(bytes?: BufferSource): Promise<void>;
export * from './number-forms.js';

/** An index in the table (from `list`), or the key of a constant. */
export type ConstantRef = number | string;

/** A value with its standard uncertainty (0 for an exact constant). */
export interface Measured {
  value: number;
  uncertainty: number;
}

/** The error kinds. */
export type ErrorKind = 'invalid_input' | 'length' | 'internal';

/** The error of every function. */
export class ConstantsError extends Error {
  /** First failed row of a batch, when applicable. */
  readonly index?: number;
  readonly kind: ErrorKind;
  /** The name of the argument, as in the Rust crate (`c`, `text`, `year`, `from_year`, `to_year`). */
  readonly argument: string;
  readonly reason: string;
  constructor(kind: ErrorKind, argument: string, reason: string);
}

/** The value of a constant. */
export function value(c: ConstantRef): number;
/** The standard uncertainty (0 when exact). */
export function uncertainty(c: ConstantRef): number;
/** The relative standard uncertainty. */
export function relativeUncertainty(c: ConstantRef): number;
/** True when the constant is exact. */
export function isExact(c: ConstantRef): boolean;
/** The value and standard uncertainty. */
export function measured(c: ConstantRef): Measured;
/** The unit as text (`1` for no unit). */
export function unit(c: ConstantRef): string;
/** The name in plain words. */
export function name(c: ConstantRef): string;
/** The key in snake case. */
export function key(c: ConstantRef): string;
/** The index of the constant that a key, symbol or name gives. */
export function find(text: string): number;
/** The index of the constant with this exact key. */
export function fromKey(text: string): number;
/** The indexes of the constants that match the text. */
export function search(text: string): number[];
/** The indexes of all constants. */
export function list(): number[];
/** The year of the main table. */
export function codataYear(): number;
/** The years of the adjustments that the package has. */
export function years(): number[];
/** The value in the adjustment of a year. */
export function valueIn(c: ConstantRef, year: number): number;
/** The value and standard uncertainty in the adjustment of a year. */
export function measuredIn(c: ConstantRef, year: number): Measured;
/** True when the constant is exact in the adjustment of a year. */
export function isExactIn(c: ConstantRef, year: number): boolean;
/** The change between two adjustments, in units of the earlier standard uncertainty. */
export function changeInSigma(c: ConstantRef, fromYear: number, toYear: number): number;

/** The value of `speed_of_light`. */
export function speedOfLight(): number;
/** The value and standard uncertainty of `speed_of_light`. */
export function speedOfLightU(): Measured;
/** The value of `planck`. */
export function planck(): number;
/** The value and standard uncertainty of `planck`. */
export function planckU(): Measured;
/** The value of `reduced_planck`. */
export function reducedPlanck(): number;
/** The value and standard uncertainty of `reduced_planck`. */
export function reducedPlanckU(): Measured;
/** The value of `elementary_charge`. */
export function elementaryCharge(): number;
/** The value and standard uncertainty of `elementary_charge`. */
export function elementaryChargeU(): Measured;
/** The value of `boltzmann`. */
export function boltzmann(): number;
/** The value and standard uncertainty of `boltzmann`. */
export function boltzmannU(): Measured;
/** The value of `avogadro`. */
export function avogadro(): number;
/** The value and standard uncertainty of `avogadro`. */
export function avogadroU(): Measured;
/** The value of `gas_constant`. */
export function gasConstant(): number;
/** The value and standard uncertainty of `gas_constant`. */
export function gasConstantU(): Measured;
/** The value of `gravitation`. */
export function gravitation(): number;
/** The value and standard uncertainty of `gravitation`. */
export function gravitationU(): Measured;
/** The value of `electron_mass`. */
export function electronMass(): number;
/** The value and standard uncertainty of `electron_mass`. */
export function electronMassU(): Measured;
/** The value of `proton_mass`. */
export function protonMass(): number;
/** The value and standard uncertainty of `proton_mass`. */
export function protonMassU(): Measured;
/** The value of `neutron_mass`. */
export function neutronMass(): number;
/** The value and standard uncertainty of `neutron_mass`. */
export function neutronMassU(): Measured;
/** The value of `atomic_mass_constant`. */
export function atomicMassConstant(): number;
/** The value and standard uncertainty of `atomic_mass_constant`. */
export function atomicMassConstantU(): Measured;
/** The value of `fine_structure`. */
export function fineStructure(): number;
/** The value and standard uncertainty of `fine_structure`. */
export function fineStructureU(): Measured;
/** The value of `vacuum_permittivity`. */
export function vacuumPermittivity(): number;
/** The value and standard uncertainty of `vacuum_permittivity`. */
export function vacuumPermittivityU(): Measured;
/** The value of `vacuum_permeability`. */
export function vacuumPermeability(): number;
/** The value and standard uncertainty of `vacuum_permeability`. */
export function vacuumPermeabilityU(): Measured;
/** The value of `stefan_boltzmann`. */
export function stefanBoltzmann(): number;
/** The value and standard uncertainty of `stefan_boltzmann`. */
export function stefanBoltzmannU(): Measured;
/** The value of `rydberg`. */
export function rydberg(): number;
/** The value and standard uncertainty of `rydberg`. */
export function rydbergU(): Measured;
/** The value of `bohr_radius`. */
export function bohrRadius(): number;
/** The value and standard uncertainty of `bohr_radius`. */
export function bohrRadiusU(): Measured;
/** The value of `bohr_magneton`. */
export function bohrMagneton(): number;
/** The value and standard uncertainty of `bohr_magneton`. */
export function bohrMagnetonU(): Measured;
/** The value of `faraday`. */
export function faraday(): number;
/** The value and standard uncertainty of `faraday`. */
export function faradayU(): Measured;

/** Write scalar results into caller-owned doubles; complete all rows before throwing the first indexed error. Length errors leave output unchanged. */
export function valueBatch(c: readonly ConstantRef[], out: Float64Array): void;
export function uncertaintyBatch(c: readonly ConstantRef[], out: Float64Array): void;
export function relativeUncertaintyBatch(c: readonly ConstantRef[], out: Float64Array): void;
export function valueInBatch(c: readonly ConstantRef[], year: readonly number[], out: Float64Array): void;
export function changeInSigmaBatch(c: readonly ConstantRef[], from: readonly number[], to: readonly number[], out: Float64Array): void;
