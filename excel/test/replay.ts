// Replays the fixtures under Node through the Excel entry points and compares with the Rust results.
// Usage: node excel/test/replay.ts <file made by `cargo run --example rust_results`>
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { registry } from '../src/registry.ts';
import { ExcelError, invoke } from '../src/runtime.ts';

const root = (p: string): URL => new URL(`../../${p}`, import.meta.url);
const rows = (text: string, skip: number): string[][] =>
  text.split('\n').slice(skip).filter(Boolean).map((l) => l.split('\t'));
const rust = rows(readFileSync(process.argv[2] ?? '', 'utf8'), 0);
const fixture = (name: string): string[][] => rows(readFileSync(root(`tests/data/${name}`), 'utf8'), 1);

const f64 = new Float64Array(1);
const u64 = new BigUint64Array(f64.buffer);
const bits = (v: unknown): string => { f64[0] = v as number; return (u64[0] ?? 0n).toString(16).padStart(16, '0'); };
const fn = (id: string) => {
  const e = registry.find((r) => r.id === id);
  assert.ok(e, `no Excel function ${id}`);
  return (...a: unknown[]): unknown => invoke(e, a);
};
const cell = (m: unknown, r = 0, c = 0): unknown => (m as unknown[][])[r]?.[c];
let checks = 0;
const same = (got: unknown, want: unknown, what: string): void => {
  checks += 1;
  assert.equal(got, want, `${what}: got ${String(got)}, want ${String(want)}`);
};
const code = (f: () => unknown, argument: string, want: string, what: string): void => {
  checks += 1;
  try { f(); } catch (e) {
    assert.ok(e instanceof ExcelError, `${what}: not an Excel error`);
    same(e.code, want, `${what} code`);
    assert.ok(e.message.startsWith(`${argument}:`), `${what}: message "${e.message}" lacks the argument ${argument}`);
    return;
  }
  throw new Error(`${what}: no error`);
};

const [VALUE, UNC, MEASURED, VALUE_IN, SIGMA, EXACT, UNIT, NAME] =
  ['VALUE', 'UNCERTAINTY', 'MEASURED', 'VALUE_IN', 'CHANGE_IN_SIGMA', 'IS_EXACT', 'UNIT', 'NAME'].map(fn) as
  ((...a: unknown[]) => unknown)[] & [never];

// 1. Rust results, bit by bit, through ranges and through text keys.
const keys: string[] = [];
for (const r of rust) {
  if (r[0] === 'constant') {
    const i = Number(r[1]); const k = r[2] ?? '';
    keys.push(k);
    same(bits(cell(VALUE?.([[i]]))), r[3], `value ${k}`);
    same(bits(cell(VALUE?.([[k]]))), r[3], `value by key ${k}`);
    same(bits(cell(UNC?.([[i]]))), r[4], `uncertainty ${k}`);
    const m = MEASURED?.([[i]]);
    same(bits(cell(m, 0, 0)), r[3], `measured value ${k}`);
    same(bits(cell(m, 0, 1)), r[4], `measured sd ${k}`);
    same(cell(EXACT?.([[i]])) ? '1' : '0', r[6], `exact ${k}`);
    same(cell(UNIT?.([[i]])), r[7], `unit ${k}`);
    same(cell(NAME?.([[i]])), r[8], `name ${k}`);
  } else if (r[0] === 'year' && r[3] !== 'err') {
    same(bits(cell(VALUE_IN?.([[Number(r[1])]], Number(r[2])))), r[3], `value_in ${r[1]} ${r[2]}`);
  } else if (r[0] === 'sigma' && r[4] !== 'err') {
    same(bits(cell(SIGMA?.([[Number(r[1])]], Number(r[2]), Number(r[3])))), r[4], `sigma ${r[1]}`);
  } else if (r[0] === 'named') {
    const id = (r[1] ?? '').toUpperCase();
    same(bits(fn(id)()), r[2], `named ${id}`);
    const u = fn(`${id}_U`)();
    same(bits(cell(u, 0, 0)), r[2], `named ${id}_U value`);
    same(bits(cell(u, 0, 1)), r[3], `named ${id}_U sd`);
  }
}

// 2. A range gives an array of its shape; MEASURED gives one row for each cell.
const grid = VALUE?.([[keys[0], keys[1]], [keys[2], keys[3]]]) as unknown[][];
same(grid.length, 2, 'range rows');
same(grid[1]?.length, 2, 'range columns');
same((MEASURED?.([[0], [1], [2]]) as unknown[][]).length, 3, 'measured rows');
same((fn('LIST')() as unknown[][]).length, keys.length, 'list');
same(cell(fn('CODATA_YEAR')()), undefined, 'scalar result is not wrapped');

// 3. The fixtures of tests/data, with the tolerance of the Rust tests.
for (const [name, key, expected, sd] of fixture('named_constants.tsv')) {
  const want = Number(expected);
  const got = fn((name ?? '').toUpperCase())() as number;
  checks += 1;
  assert.ok(Math.abs(got - want) <= 1e-15 * Math.abs(want), `fixture ${name}: ${got} ${want}`);
  same(cell(MEASURED?.([[key]]), 0, 1), Number(sd), `fixture sd ${name}`);
}
for (const [kind, key, y, from, expected] of fixture('earlier_years.tsv')) {
  const want = Number(expected);
  const got = kind === 'value' ? cell(VALUE_IN?.([[key]], Number(y))) as number
    : cell(SIGMA?.([[key]], Number(from), Number(y))) as number;
  let tolerance = 1e-15 * Math.abs(want);
  if (kind !== 'value') {
    const m = fn('MEASURED_IN')([[key]], Number(from));
    tolerance = 3e-16 * Math.abs(cell(m, 0, 0) as number) / (cell(m, 0, 1) as number) + 1e-12 * Math.abs(want);
  }
  checks += 1;
  assert.ok(Math.abs(got - want) <= tolerance, `years ${kind} ${key} ${y}: ${got} ${want}`);
}

// 4. Errors: the Excel code and the argument name.
code(() => VALUE?.([[100000]]), 'c', '#NUM!', 'index');
code(() => VALUE?.([['no such constant']]), 'text', '#VALUE!', 'unknown key');
code(() => VALUE_IN?.([[0]], 2018), 'year', '#NUM!', 'year');
code(() => SIGMA?.([['planck']], 2022, 2014), 'from_year', '#NUM!', 'order');
code(() => fn('FIND')('no such constant'), 'text', '#VALUE!', 'find');
code(() => fn('FROM_KEY')('Planck'), 'text', '#VALUE!', 'from_key');
code(() => fn('SEARCH')('zzzz no match'), 'text', '#N/A', 'empty search');
same(cell(VALUE?.([['speed_of_light']])), 299792458, 'works after errors');

// 5. With the Office runtime present, the errors use its class.
class OfficeError extends Error {
  readonly code: string;
  constructor(c: string, m: string) { super(m); this.code = c; }
}
(globalThis as Record<string, unknown>)['CustomFunctions'] = {
  Error: OfficeError,
  ErrorCode: { invalidValue: '#VALUE!', invalidNumber: '#NUM!', notAvailable: '#N/A' },
};
try { VALUE?.([[100000]]); } catch (e) {
  same(e instanceof OfficeError, true, 'Office error class');
  same((e as OfficeError).code, '#NUM!', 'Office error code');
}

console.log(`excel replay ok: ${checks} checks`);
