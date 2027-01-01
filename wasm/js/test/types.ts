// Type check of index.d.ts: `tsc --noEmit` compiles this file; it is not run.
import * as c from '../index.js';

const v: number = c.value('planck');
const u: number = c.uncertainty(3);
const r: number = c.relativeUncertainty('planck');
const e: boolean = c.isExact(0);
const m: c.Measured = c.measured('planck');
const s: string[] = [c.unit(0), c.name(0), c.key(0)];
const i: number[] = [c.find('planck'), c.fromKey('planck'), c.codataYear()];
const l: number[][] = [c.search('mass'), c.list(), c.years()];
const vi: number = c.valueIn('planck', 2018);
const mi: c.Measured = c.measuredIn('planck', 2018);
const ei: boolean = c.isExactIn('planck', 2018);
const sg: number = c.changeInSigma('planck', 2014, 2022);
const singleNamed: number = c.speedOfLightF32();
const singleYear: number = c.valueInF32('planck', 2014);
const singleMeasured: c.Measured = c.measuredInF32('planck', 2014);
const singleChange: number = c.changeInSigmaF32('planck', 2010, 2014);
// @ts-expect-error no ratio form: no real parameter
c.planckRatio();
// @ts-expect-error a constant is an index or key, not a bigint
c.valueInF32(1n, 2014);
// @ts-expect-error years are whole numbers, not ratios
c.valueInF32('planck', { num: 2014n, den: 1n });
void [singleNamed, singleYear, singleMeasured, singleChange];
try { c.value(-1); } catch (err) {
  if (err instanceof c.ConstantsError) {
    const k: c.ErrorKind = err.kind;
    const a: string = err.argument;
    const why: string = err.reason;
    void [k, a, why];
  }
}
// @ts-expect-error a constant is a number or a key, not an object
c.value({});
// @ts-expect-error a year is a number
c.valueIn('planck', '2018');
const speedOfLightValue: number = c.speedOfLight();
const speedOfLightMeasured: c.Measured = c.speedOfLightU();
const planckValue: number = c.planck();
const planckMeasured: c.Measured = c.planckU();
const reducedPlanckValue: number = c.reducedPlanck();
const reducedPlanckMeasured: c.Measured = c.reducedPlanckU();
const elementaryChargeValue: number = c.elementaryCharge();
const elementaryChargeMeasured: c.Measured = c.elementaryChargeU();
const boltzmannValue: number = c.boltzmann();
const boltzmannMeasured: c.Measured = c.boltzmannU();
const avogadroValue: number = c.avogadro();
const avogadroMeasured: c.Measured = c.avogadroU();
const gasConstantValue: number = c.gasConstant();
const gasConstantMeasured: c.Measured = c.gasConstantU();
const gravitationValue: number = c.gravitation();
const gravitationMeasured: c.Measured = c.gravitationU();
const electronMassValue: number = c.electronMass();
const electronMassMeasured: c.Measured = c.electronMassU();
const protonMassValue: number = c.protonMass();
const protonMassMeasured: c.Measured = c.protonMassU();
const neutronMassValue: number = c.neutronMass();
const neutronMassMeasured: c.Measured = c.neutronMassU();
const atomicMassConstantValue: number = c.atomicMassConstant();
const atomicMassConstantMeasured: c.Measured = c.atomicMassConstantU();
const fineStructureValue: number = c.fineStructure();
const fineStructureMeasured: c.Measured = c.fineStructureU();
const vacuumPermittivityValue: number = c.vacuumPermittivity();
const vacuumPermittivityMeasured: c.Measured = c.vacuumPermittivityU();
const vacuumPermeabilityValue: number = c.vacuumPermeability();
const vacuumPermeabilityMeasured: c.Measured = c.vacuumPermeabilityU();
const stefanBoltzmannValue: number = c.stefanBoltzmann();
const stefanBoltzmannMeasured: c.Measured = c.stefanBoltzmannU();
const rydbergValue: number = c.rydberg();
const rydbergMeasured: c.Measured = c.rydbergU();
const bohrRadiusValue: number = c.bohrRadius();
const bohrRadiusMeasured: c.Measured = c.bohrRadiusU();
const bohrMagnetonValue: number = c.bohrMagneton();
const bohrMagnetonMeasured: c.Measured = c.bohrMagnetonU();
const faradayValue: number = c.faraday();
const faradayMeasured: c.Measured = c.faradayU();
void [v, u, r, e, m, s, i, l, vi, mi, ei, sg];
<<<<<<< HEAD
const batchOutput = new Float64Array(1);
c.valueBatch(['planck'], batchOutput);
c.uncertaintyBatch([0], batchOutput);
c.relativeUncertaintyBatch(['planck'], batchOutput);
c.valueInBatch(['planck'], [c.codataYear()], batchOutput);
c.changeInSigmaBatch(['fine_structure_constant'], [c.years()[0]], [c.codataYear()], batchOutput);
// @ts-expect-error batch output must be a double buffer
c.valueBatch(['planck'], [0]);
// @ts-expect-error batch years must be numbers
c.valueInBatch(['planck'], ['2022'], batchOutput);
=======

const loaded: Promise<void> = c.load();
const loadedBytes: Promise<void> = c.load(new Uint8Array());
const loadedBuffer: Promise<void> = c.load(new ArrayBuffer(0));
// @ts-expect-error load takes Wasm bytes, not a path
c.load('constants.wasm');
void [loaded, loadedBytes, loadedBuffer];
>>>>>>> 746f17293635938036f2ec958ea12ca9e968e45c
