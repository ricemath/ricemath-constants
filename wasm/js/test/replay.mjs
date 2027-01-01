// Replays the fixtures of tests/data/ under Node and compares with the Rust results.
// Usage: node replay.mjs <file made by `cargo run --example rust_results`>
import { readFileSync } from 'node:fs';
import * as c from '../index.js';

const data = (name) => readFileSync(new URL(`../../../tests/data/${name}`, import.meta.url), 'utf8')
  .split('\n').slice(1).filter(Boolean).map((l) => l.split('\t'));
const rust = readFileSync(process.argv[2], 'utf8').split('\n').filter(Boolean).map((l) => l.split('\t'));

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bits = (v) => { f64[0] = v; return u64[0].toString(16).padStart(16, '0'); };
let checks = 0;
function same(got, want, what) {
  checks += 1;
  if (got !== want) throw new Error(`${what}: got ${got}, Rust ${want}`);
}
function throwsAt(fn, argument, what) {
  checks += 1;
  try { fn(); } catch (e) {
    if (e instanceof c.ConstantsError && (argument === null ? e.argument : e.argument === argument) && e.reason) return;
    throw new Error(`${what}: wrong error ${e}`);
  }
  throw new Error(`${what}: no error`);
}

// 1. Everything Rust prints is the same in WebAssembly, bit by bit.
const names = new Map();
for (const r of rust) {
  if (r[0] === 'constant') {
    const i = Number(r[1]);
    const m = c.measured(i);
    same(bits(m.value), r[3], `value ${r[2]}`);
    same(bits(m.uncertainty), r[4], `uncertainty ${r[2]}`);
    same(bits(c.value(i)), r[3], `value() ${r[2]}`);
    same(bits(c.uncertainty(i)), r[4], `uncertainty() ${r[2]}`);
    same(bits(c.relativeUncertainty(i)), r[5], `relative ${r[2]}`);
    same(c.isExact(i) ? '1' : '0', r[6], `exact ${r[2]}`);
    same(c.unit(i), r[7], `unit ${r[2]}`);
    same(c.name(i), r[8], `name ${r[2]}`);
    same(c.key(i), r[2], `key ${r[2]}`);
    same(c.fromKey(r[2]), i, `fromKey ${r[2]}`);
    names.set(r[2], i);
  } else if (r[0] === 'year') {
    const i = Number(r[1]); const y = Number(r[2]);
    if (r[3] === 'err') {
      throwsAt(() => c.valueIn(i, y), null, `valueIn ${i} ${y}`);
      throwsAt(() => c.measuredIn(i, y), null, `measuredIn ${i} ${y}`);
      throwsAt(() => c.isExactIn(i, y), null, `isExactIn ${i} ${y}`);
    } else {
      const m = c.measuredIn(i, y);
      same(bits(m.value), r[3], `measuredIn ${i} ${y}`);
      same(bits(m.uncertainty), r[4], `measuredIn sd ${i} ${y}`);
      same(bits(c.valueIn(i, y)), r[3], `valueIn ${i} ${y}`);
      same(c.isExactIn(i, y) ? '1' : '0', r[5], `isExactIn ${i} ${y}`);
    }
  } else if (r[0] === 'sigma') {
    const i = Number(r[1]); const a = Number(r[2]); const b = Number(r[3]);
    if (r[4] === 'err') throwsAt(() => c.changeInSigma(i, a, b), null, `sigma ${i} ${a} ${b}`);
    else same(bits(c.changeInSigma(i, a, b)), r[4], `sigma ${i} ${a} ${b}`);
  } else if (r[0] === 'named') {
    const camel = r[1].replace(/_([a-z])/g, (_, ch) => ch.toUpperCase());
    same(bits(c[camel]()), r[2], `named ${r[1]}`);
    const m = c[`${camel}U`]();
    same(bits(m.value), r[2], `named ${r[1]} value`);
    same(bits(m.uncertainty), r[3], `named ${r[1]} sd`);
  } else if (r[0] === 'year_main') {
    same(c.codataYear(), Number(r[1]), 'codataYear');
  } else if (r[0] === 'years') {
    same(JSON.stringify(c.years()), r[1].replace(/ /g, ''), 'years');
  }
}
same(c.list().length, names.size, 'list length');
same(JSON.stringify(c.list()), JSON.stringify([...names.values()]), 'list');
same(JSON.stringify(c.search('')), JSON.stringify(c.list()), 'search empty');

// 2. The fixtures from tools/oracle, with the tolerance of the Rust tests.
for (const [fn, key, expected, sd] of data('named_constants.tsv')) {
  const camel = fn.replace(/_([a-z])/g, (_, ch) => ch.toUpperCase());
  const want = Number(expected);
  const got = c[camel]();
  checks += 1;
  if (Math.abs(got - want) > 1e-15 * Math.abs(want)) throw new Error(`fixture ${fn}: ${got} ${want}`);
  same(c.measured(c.find(key)).uncertainty, Number(sd), `fixture sd ${fn}`);
}
for (const [key, expected] of data('codata_relations.tsv')) {
  // The Rust bits are compared in part 1; here the fixture key must be a constant of the table.
  same(c.key(c.fromKey(key)), key, `table ${key}`);
  void expected;
}
let years = 0;
for (const [kind, key, y, from, expected] of data('earlier_years.tsv')) {
  const want = Number(expected);
  const got = kind === 'value' ? c.valueIn(key, Number(y)) : c.changeInSigma(key, Number(from), Number(y));
  checks += 1;
  let tolerance = 1e-15 * Math.abs(want);
  if (kind !== 'value') {
    const m = c.measuredIn(key, Number(from)); // the same tolerance as tests/earlier_years.rs
    tolerance = 3e-16 * Math.abs(m.value) / m.uncertainty + 1e-12 * Math.abs(want);
  }
  if (!(Math.abs(got - want) <= tolerance)) throw new Error(`years ${kind} ${key} ${y}: ${got} ${want}`);
  years += 1;
}

// 3. Input that Rust rejects: the exception names the argument and the reason.
throwsAt(() => c.value(100000), 'c', 'index');
throwsAt(() => c.value(-1), 'c', 'negative');
throwsAt(() => c.value(1.5), 'c', 'fraction');
throwsAt(() => c.valueIn(0, 2018), 'year', 'year');
throwsAt(() => c.valueIn(0, 70000), 'year', 'big year');
throwsAt(() => c.changeInSigma('planck', 2022, 2014), 'from_year', 'order');
throwsAt(() => c.changeInSigma('planck', 2014, 2018), 'to_year', 'to');
throwsAt(() => c.find('no such constant'), 'text', 'find');
throwsAt(() => c.fromKey('Planck'), 'text', 'fromKey');
throwsAt(() => c.find('x'.repeat(300)), 'text', 'long');
try { c.find('no such constant'); } catch (e) { same(e.kind, 'invalid_input', 'kind'); }
// The module still works after an error, and after many calls (memory is not used up).
for (let n = 0; n < 20000; n += 1) { try { c.find('nope'); } catch { /* expected */ } c.name(n % 200); }
same(c.value('speed_of_light'), 299792458, 'after errors');
console.log(`replay ok: ${checks} checks, ${years} year rows`);

// Batch results use scalar bits at chunk boundaries; errors isolate rows and
// report the first index even across chunks and input conversion failures.
for (const n of [0, 1, 63, 64, 65, 200]) {
  const ids = Array.from({ length: n }, (_, i) => c.list()[i % c.list().length]);
  const alpha = Array(n).fill('fine_structure_constant');
  const from = Array(n).fill(c.years()[0]);
  const to = Array(n).fill(c.codataYear());
  const output = new Float64Array(n);
  const calls = [
    [c.valueBatch, [ids], c.value],
    [c.uncertaintyBatch, [ids], c.uncertainty],
    [c.relativeUncertaintyBatch, [ids], c.relativeUncertainty],
    [c.valueInBatch, [ids, to], c.valueIn],
    [c.changeInSigmaBatch, [alpha, from, to], c.changeInSigma],
  ];
  for (const [batch, columns, scalar] of calls) {
    batch(...columns, output);
    for (let i = 0; i < n; i += 1) {
      same(bits(output[i]), bits(scalar(...columns.map((column) => column[i]))), `batch ${batch.name} ${n} ${i}`);
    }
    for (let column = 0; column <= columns.length; column += 1) {
      const inputs = columns.map((values) => [...values]);
      const dest = new Float64Array(n).fill(Infinity);
      const args = [...inputs, dest];
      args[column] = column === columns.length ? new Float64Array(n + 1).fill(Infinity) : [...inputs[column], 0];
      throwsAt(() => batch(...args), column === columns.length ? 'out' : column === 1 && columns.length === 2 ? 'year' : column === 1 ? 'from_year' : column === 2 ? 'to_year' : 'out', 'batch length');
      same(args.at(-1).every((v) => v === Infinity), true, 'length leaves output');
    }
    if (n === 0) continue;
    for (let column = 0; column < columns.length; column += 1) {
      for (const bad of [NaN, Infinity, -1]) {
        const inputs = columns.map((values) => [...values]);
        const at = Math.floor(n / 2);
        inputs[column][at] = bad;
        try {
          batch(...inputs, output);
          throw new Error('batch accepted invalid input');
        } catch (error) {
          same(error instanceof c.ConstantsError, true, 'batch error type');
          same(error.index, at, 'batch first index');
        }
        for (let i = 0; i < n; i += 1) {
          if (i === at) same(Number.isNaN(output[i]), true, 'bad row NaN');
          else same(bits(output[i]), bits(scalar(...columns.map((values) => values[i]))), 'neighbor bits');
        }
      }
    }
  }
}
const firstErrors = new Float64Array(65);
const ids = Array(65).fill('fine_structure_constant');
const adjustments = Array(65).fill(c.codataYear());
adjustments[1] = 0; // scalar failure before a conversion failure in the same chunk
adjustments[8] = NaN;
adjustments[64] = Infinity;
try {
  c.valueInBatch(ids, adjustments, firstErrors);
  throw new Error('batch accepted invalid years');
} catch (error) {
  same(error.index, 1, 'first scalar error precedes conversion errors');
  same(error.argument, 'year', 'first scalar argument');
}
same(Number.isNaN(firstErrors[1]) && Number.isNaN(firstErrors[8]) && Number.isNaN(firstErrors[64]), true, 'all failed years NaN');
same(bits(firstErrors[63]), bits(c.valueIn(ids[63], c.codataYear())), 'later chunk completed');
console.log(`batch replay ok: ${checks} total checks`);
