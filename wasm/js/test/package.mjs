// Given the built package, when packed and installed outside the repository,
// then load() and byte loading match the recorded Rust results with no build step.
import assert from 'node:assert/strict';
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, realpathSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { isAbsolute, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';
import test from 'node:test';

const packageDir = fileURLToPath(new URL('..', import.meta.url));
const root = fileURLToPath(new URL('../../..', import.meta.url));
const manifest = JSON.parse(readFileSync(join(packageDir, 'package.json'), 'utf8'));
const files = ['index.js', 'index.d.ts', 'number-forms.js', 'number-forms.d.ts', 'single.js', 'constants.wasm', 'README.md', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

function run(command, args, cwd, env = {}) {
  return execFileSync(command, args, {
    cwd, encoding: 'utf8', timeout: 15000,
    env: { ...process.env, ...env },
  });
}

test('installed archive loads adjacent Wasm and caller bytes outside the repository', { timeout: 55000 }, () => {
  const version = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version = "([^"]+)"/m)[1];
  assert.equal(manifest.name, '@ricemath/constants');
  assert.equal(manifest.version, version);
  assert.equal(Object.hasOwn(manifest, 'private'), false);
  assert.deepEqual(manifest.files, files);
  assert.deepEqual(manifest.publishConfig, { access: 'public' });
  assert.equal(manifest.engines.node, '>=22');
  assert.deepEqual(manifest.repository, {
    type: 'git', url: 'git+https://github.com/ricemath/ricemath-constants.git', directory: 'wasm/js',
  });
  const results = process.env.RICEMATH_CONSTANTS_RESULTS;
  assert.ok(results, 'RICEMATH_CONSTANTS_RESULTS names the recorded Rust results');
  const row = readFileSync(results, 'utf8').split('\n').map((line) => line.split('\t'))
    .find((fields) => fields[0] === 'constant');
  assert.ok(row, 'recorded results contain a constant');
  const [, , key, bits] = row;
  const dir = mkdtempSync(join(tmpdir(), 'constants-npm-'));
  try {
    const rel = relative(realpathSync(root), realpathSync(dir));
    assert.ok(rel === '..' || rel.startsWith('../') || isAbsolute(rel), 'install is outside the repository');
    const npmEnv = { npm_config_cache: join(dir, 'npm-cache') };
    const packed = JSON.parse(run('npm', [
      'pack', '--json', '--offline', '--ignore-scripts', '--pack-destination', dir,
    ], packageDir, npmEnv))[0];
    const expected = ['package.json', ...files].sort();
    assert.deepEqual(packed.files.map((file) => file.path).sort(), expected);
    const archive = join(dir, packed.filename);
    const entries = run('tar', ['-tzf', archive], dir).trim().split('\n').sort();
    assert.deepEqual(entries, expected.map((file) => `package/${file}`).sort());
    writeFileSync(join(dir, 'package.json'), '{"private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--ignore-scripts', archive], dir, npmEnv);
    const installed = join(dir, 'node_modules/@ricemath/constants');
    for (const file of files) {
      assert.deepEqual(readFileSync(join(installed, file)), readFileSync(join(packageDir, file)), file);
    }
    const check = `
      const check = () => {
        const view = new DataView(new ArrayBuffer(8));
        view.setFloat64(0, c.value(${JSON.stringify(key)}));
        assert.equal(view.getBigUint64(0).toString(16).padStart(16, '0'), ${JSON.stringify(bits)});
        assert.equal(c.valueInF32(${JSON.stringify(key)}, c.codataYear()), Math.fround(c.value(${JSON.stringify(key)})));
      };
    `;
    run(process.execPath, ['--input-type=module', '--eval', `
      import assert from 'node:assert/strict';
      import { readFile } from 'node:fs/promises';
      import { fileURLToPath } from 'node:url';
      import * as c from '@ricemath/constants';
      ${check}
      check(); // Existing import-time initialization still works.
      await c.load();
      check();
      const bytes = new Uint8Array(await readFile(fileURLToPath(import.meta.resolve('@ricemath/constants/constants.wasm'))));
      await c.load(bytes);
      check();
      await c.load(bytes.buffer);
      check();
      await assert.rejects(c.load(new Uint8Array()), WebAssembly.CompileError);
      check(); // A failed replacement leaves the previous instance usable.
    `], dir);
    run(process.execPath, ['--input-type=module', '--eval', `
      import assert from 'node:assert/strict';
      import { readFile } from 'node:fs/promises';
      import { fileURLToPath } from 'node:url';
      const wasmUrl = import.meta.resolve('@ricemath/constants/constants.wasm');
      const bytes = await readFile(fileURLToPath(wasmUrl));
      let fetches = 0;
      globalThis.process = undefined; // Exercise the browser branch in a fresh module.
      globalThis.fetch = async (url) => {
        assert.equal(url.href, wasmUrl);
        fetches += 1;
        return new Response(bytes);
      };
      const c = await import('@ricemath/constants');
      ${check}
      check();
      await c.load();
      check();
      assert.equal(fetches, 2);
      await c.load(new Uint8Array(bytes));
      check();
      assert.equal(fetches, 2);
      globalThis.fetch = async () => new Response(null, { status: 404 });
      await assert.rejects(c.load(), /HTTP 404/);
      check();
    `], dir);
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
});
