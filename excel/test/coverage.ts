// Coverage: each public function of the library has an Excel function, or the page names the reason.
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { registry } from '../src/registry.ts';

const read = (p: string): string => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
const exported = [...read('wasm/js/index.d.ts').matchAll(/^export function (\w+)\(/gm)].map((m) => m[1] ?? '');
const readme = read('excel/README.md');
const json = JSON.parse(read('excel/functions.json')) as { functions: { id: string }[] };
const snake = (s: string): string => s.replace(/[A-Z]/g, (c) => `_${c.toLowerCase()}`).toUpperCase();

assert.ok(exported.length > 40, 'too few public functions found');
for (const name of exported) {
  const id = snake(name);
  const has = registry.some((r) => r.id === id) && json.functions.some((f) => f.id === id);
  const named = readme.includes(`\`${name}\``) && readme.includes('Excel cannot call');
  assert.ok(has || named, `${name}: no Excel function and no reason on the page`);
  if (has) assert.ok(readme.includes(`.${id}(`), `${id}: not on the page`);
}
assert.equal(registry.length, json.functions.length, 'functions.json and the registry differ');
console.log(`excel coverage ok: ${exported.length} functions`);
