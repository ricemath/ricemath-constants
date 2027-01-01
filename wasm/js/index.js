// ES module of @ricemath/constants. It initializes constants.wasm at import (top-level await).
// The wasm module has no imports and no allocator calls: text goes through two fixed buffers.
export * from './number-forms.js';

let x;

/** Load the adjacent Wasm file, or replace it with caller-provided bytes. */
export async function load(bytes) {
  if (bytes === undefined) {
    const url = new URL('./constants.wasm', import.meta.url);
    if (typeof process !== 'undefined' && process.versions && process.versions.node && url.protocol === 'file:') {
      bytes = await (await import('node:fs/promises')).readFile(url);
    } else {
      const response = await fetch(url);
      if (!response.ok) throw new Error(`Cannot load constants.wasm: HTTP ${response.status}`);
      bytes = await response.arrayBuffer();
    }
  }
  const { instance } = await WebAssembly.instantiate(bytes, {});
  x = instance.exports;
}

// Keep import-time initialization for existing callers.
await load();

const KINDS = { 1: 'invalid_input', 2: 'length', 5: 'internal' };
const encoder = new TextEncoder();
const decoder = new TextDecoder();

/** The error of every function: the kind, the argument name and the reason. */
export class ConstantsError extends Error {
  constructor(kind, argument, reason) {
    super(`${argument}: ${reason}`);
    this.name = 'ConstantsError';
    this.kind = kind;
    this.argument = argument;
    this.reason = reason;
  }
}

const memory = () => new Uint8Array(x.memory.buffer);
const view = () => new DataView(x.memory.buffer);
const out = () => x.rm_output_ptr();

function fail(argument, reason, kind = 'invalid_input') {
  throw new ConstantsError(kind, argument, reason);
}

/** Throws when the last call failed. The module has no state to free: the buffers are fixed. */
function check() {
  const status = x.rm_status();
  if (status === 0) return;
  const a = x.rm_error_argument_len();
  const r = x.rm_error_reason_len();
  const m = memory().subarray(out(), out() + a + r);
  throw new ConstantsError(KINDS[status] ?? 'internal', decoder.decode(m.subarray(0, a)), decoder.decode(m.subarray(a)));
}

function whole(argument, v, max) {
  if (typeof v !== 'number' || !Number.isInteger(v) || v < 0 || v > max) {
    fail(argument, `the argument is not a whole number from 0 to ${max}`);
  }
  return v;
}

function index(c) {
  if (typeof c === 'string') return fromKey(c);
  return whole('c', c, 0xffffffff);
}

function year(argument, y) {
  return whole(argument, y, 0xffff);
}

function textIn(argument, text) {
  if (typeof text !== 'string') fail(argument, 'the argument is not a string');
  const b = encoder.encode(text);
  if (b.length > x.rm_input_cap()) fail('text', 'the text is longer than 256 bytes', 'length');
  memory().set(b, x.rm_input_ptr());
  return b.length;
}

function readText(n) {
  return decoder.decode(memory().subarray(out(), out() + n));
}

function readIndexes(n) {
  const v = view();
  const list = [];
  for (let i = 0; i < n; i += 1) list.push(v.getUint32(out() + 4 * i, true));
  return list;
}

const number = (r) => { check(); return r; };
const stdDev = () => view().getFloat64(out(), true);
const measuredOf = (value) => { check(); return { value, uncertainty: stdDev() }; };
function measuredNamed(value) { return { value, uncertainty: stdDev() }; }

export const value = (c) => number(x.rm_value(index(c)));
export const uncertainty = (c) => number(x.rm_uncertainty(index(c)));
export const relativeUncertainty = (c) => number(x.rm_relative_uncertainty(index(c)));
export const isExact = (c) => number(x.rm_is_exact(index(c))) === 1;
export const measured = (c) => measuredOf(x.rm_measured(index(c)));
export const unit = (c) => { const n = x.rm_unit(index(c)); check(); return readText(n); };
export const name = (c) => { const n = x.rm_name(index(c)); check(); return readText(n); };
export const key = (c) => { const n = x.rm_key(index(c)); check(); return readText(n); };
export function find(text) { return number(x.rm_find(textIn('text', text))); }
export function fromKey(text) { return number(x.rm_from_key(textIn('text', text))); }
export function search(text) {
  const n = x.rm_search(textIn('text', text));
  check();
  return readIndexes(n);
}
export function list() { return readIndexes(x.rm_list()); }
export const codataYear = () => x.rm_codata_year();
export function years() { return readIndexes(x.rm_years()); }
export const valueIn = (c, y) => number(x.rm_value_in(index(c), year('year', y)));
export const measuredIn = (c, y) => measuredOf(x.rm_measured_in(index(c), year('year', y)));
export const isExactIn = (c, y) => number(x.rm_is_exact_in(index(c), year('year', y))) === 1;
export const changeInSigma = (c, from, to) =>
  number(x.rm_change_in_sigma(index(c), year('from_year', from), year('to_year', to)));

export const speedOfLight = () => x.rm_speed_of_light();
export const speedOfLightU = () => measuredNamed(x.rm_speed_of_light_u());
export const planck = () => x.rm_planck();
export const planckU = () => measuredNamed(x.rm_planck_u());
export const reducedPlanck = () => x.rm_reduced_planck();
export const reducedPlanckU = () => measuredNamed(x.rm_reduced_planck_u());
export const elementaryCharge = () => x.rm_elementary_charge();
export const elementaryChargeU = () => measuredNamed(x.rm_elementary_charge_u());
export const boltzmann = () => x.rm_boltzmann();
export const boltzmannU = () => measuredNamed(x.rm_boltzmann_u());
export const avogadro = () => x.rm_avogadro();
export const avogadroU = () => measuredNamed(x.rm_avogadro_u());
export const gasConstant = () => x.rm_gas_constant();
export const gasConstantU = () => measuredNamed(x.rm_gas_constant_u());
export const gravitation = () => x.rm_gravitation();
export const gravitationU = () => measuredNamed(x.rm_gravitation_u());
export const electronMass = () => x.rm_electron_mass();
export const electronMassU = () => measuredNamed(x.rm_electron_mass_u());
export const protonMass = () => x.rm_proton_mass();
export const protonMassU = () => measuredNamed(x.rm_proton_mass_u());
export const neutronMass = () => x.rm_neutron_mass();
export const neutronMassU = () => measuredNamed(x.rm_neutron_mass_u());
export const atomicMassConstant = () => x.rm_atomic_mass_constant();
export const atomicMassConstantU = () => measuredNamed(x.rm_atomic_mass_constant_u());
export const fineStructure = () => x.rm_fine_structure();
export const fineStructureU = () => measuredNamed(x.rm_fine_structure_u());
export const vacuumPermittivity = () => x.rm_vacuum_permittivity();
export const vacuumPermittivityU = () => measuredNamed(x.rm_vacuum_permittivity_u());
export const vacuumPermeability = () => x.rm_vacuum_permeability();
export const vacuumPermeabilityU = () => measuredNamed(x.rm_vacuum_permeability_u());
export const stefanBoltzmann = () => x.rm_stefan_boltzmann();
export const stefanBoltzmannU = () => measuredNamed(x.rm_stefan_boltzmann_u());
export const rydberg = () => x.rm_rydberg();
export const rydbergU = () => measuredNamed(x.rm_rydberg_u());
export const bohrRadius = () => x.rm_bohr_radius();
export const bohrRadiusU = () => measuredNamed(x.rm_bohr_radius_u());
export const bohrMagneton = () => x.rm_bohr_magneton();
export const bohrMagnetonU = () => measuredNamed(x.rm_bohr_magneton_u());
export const faraday = () => x.rm_faraday();
export const faradayU = () => measuredNamed(x.rm_faraday_u());

// Normalize a chunk before writing INPUT: resolving text also uses that buffer.
function batch(fn, c, output, columns = []) {
  if (!(output instanceof Float64Array)) fail('out', 'must be a Float64Array');
  for (const [name, values] of [['out', output], ...columns]) {
    if (values.length !== c.length) fail(name, 'all slice lengths must equal c length', 'length');
  }
  let first;
  for (let start = 0; start < c.length; start += 16) {
    const count = Math.min(16, c.length - start);
    const rows = [];
    for (let i = 0; i < count; i += 1) {
      const row = [0, 0, 0];
      for (const [j, [name, values]] of [['c', c], ...columns].entries()) {
        try {
          row[j] = j === 0 ? index(values[start + i]) : year(name, values[start + i]);
        } catch (error) {
          if (!(error instanceof ConstantsError)) throw error;
          row[j] = 0xffffffff;
          if (!first || start + i < first.index) {
            error.index = start + i;
            first = error;
          }
        }
      }
      rows.push(row);
    }
    const v = view();
    for (let i = 0; i < count; i += 1) {
      for (let j = 0; j < 3; j += 1) v.setUint32(x.rm_input_ptr() + i * 12 + j * 4, rows[i][j], true);
    }
    const failed = x[fn](count);
    for (let i = 0; i < count; i += 1) output[start + i] = v.getFloat64(out() + 256 + i * 8, true);
    try { check(); } catch (error) {
      if (!first || start + failed < first.index) {
        error.index = start + failed;
        first = error;
      }
    }
  }
  if (first) throw first;
}

export function valueBatch(c, out) { batch('rm_value_batch', c, out); }
export function uncertaintyBatch(c, out) { batch('rm_uncertainty_batch', c, out); }
export function relativeUncertaintyBatch(c, out) { batch('rm_relative_uncertainty_batch', c, out); }
export function valueInBatch(c, year, out) { batch('rm_value_in_batch', c, out, [['year', year]]); }
export function changeInSigmaBatch(c, from, to, out) {
  batch('rm_change_in_sigma_batch', c, out, [['from_year', from], ['to_year', to]]);
}
