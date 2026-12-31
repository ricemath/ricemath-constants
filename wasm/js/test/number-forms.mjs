// Given the shared inventory, every listed form is exported, typed and exercised.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import * as c from '../index.js';
import { single } from '../single.js';

const read = (path) => readFileSync(new URL(path, import.meta.url), 'utf8');
const camel = (name) => name.replace(/_([a-z])/g, (_, ch) => ch.toUpperCase());
const lines = read('../../../docs/number-forms.tsv').trimEnd().split('\n');
const columns = lines.shift().split('\t');
const rows = lines.map((line) => Object.fromEntries(line.split('\t').map((v, i) => [columns[i], v])));
const types = read('../number-forms.d.ts');
const page = read('../README.md');
const expected = [];
assert.equal(page.split('## Number types').length, 2);
assert.match(page, /no function has a real parameter/i);
assert.match(page, /integer and ratio\s+forms/i);

for (const row of rows) {
  const name = camel(row.function);
  assert.equal(row.ratio, '-', `ratio inventory changed: ${name}`);
  assert.equal(row.integer, '-', `integer inventory changed: ${name}`);
  assert.equal(c[`${name}Ratio`], undefined, name);
  assert.equal(c[`${name}Integer`], undefined, name);
  const form = `${name}F32`;
  if (row.f32 === '-') {
    assert.equal(c[form], undefined, form);
    assert.ok(page.includes(`\`${name}\``), `missing exclusion: ${name}`);
    continue;
  }
  expected.push(form);
  assert.equal(typeof c[form], 'function', form);
  assert.ok(types.includes(`export function ${form}(`), `missing type: ${form}`);
  const args = row.example === '()' ? [] : row.example.split(', ').map((arg) =>
    arg.startsWith('Constant::') ? arg.slice('Constant::'.length).replace(/([a-z])([A-Z])/g, '$1_$2').toLowerCase() : Number(arg));
  const plain = c[name](...args);
  const want = typeof plain === 'number' ? Math.fround(plain) : {
    value: Math.fround(plain.value), uncertainty: Math.fround(plain.uncertainty),
  };
  assert.deepEqual(c[form](...args), want, form);
}
assert.deepEqual(Object.keys(c).filter((name) => name.endsWith('F32')).sort(), expected.sort());
assert.equal(Object.keys(c).some((name) => /(?:Ratio|Integer)$/.test(name)), false);

// Given unsupported exact inputs, the available parameterized forms reject them.
const oversized = (2n ** 53n) + 1n;
for (const form of ['valueInF32', 'measuredInF32', 'changeInSigmaF32']) {
  for (const bad of [oversized, (2n ** 64n), { num: 1n, den: 0n }, Number.MAX_VALUE]) {
    assert.throws(() => c[form](bad, 2010, 2014), c.ConstantsError, form);
    assert.throws(() => c[form]('planck', bad, 2014), c.ConstantsError, form);
    if (form === 'changeInSigmaF32') {
      assert.throws(() => c[form]('planck', 2010, bad), c.ConstantsError, form);
    }
  }
}

// Given a result beyond f32, rounding reports overflow; IEEE special values survive.
for (const value of [Number.MAX_VALUE, -Number.MAX_VALUE]) {
  assert.throws(() => single(value), (err) => err instanceof c.ConstantsError && err.argument === 'result');
}
for (const value of [0, -0, Number.MIN_VALUE, -Number.MIN_VALUE, Infinity, -Infinity, NaN]) {
  assert.ok(Object.is(single(value), Math.fround(value)));
}
assert.equal(c.speedOfLightF32(), Math.fround(c.speedOfLight()));
assert.throws(() => c.valueInF32('planck', 2018), c.ConstantsError);
assert.throws(() => c.measuredInF32('planck', 2018), c.ConstantsError);
assert.throws(() => c.changeInSigmaF32('planck', 2022, 2014), c.ConstantsError);
console.log(`number forms ok: ${expected.length} inventory examples, exclusions and boundary errors`);
