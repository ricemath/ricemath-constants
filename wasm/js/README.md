# @ricemath/constants

**Languages:** [Rust](https://github.com/ricemath/ricemath-constants/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-constants/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-constants/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-constants/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-constants/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-constants/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-constants/blob/main/perl/README.md) | [Java](https://github.com/ricemath/ricemath-constants/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-constants/blob/main/ada/README.md) | [Kotlin](https://github.com/ricemath/ricemath-constants/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-constants/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-constants/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-constants/blob/main/matlab/README.md) | [C# and .NET](https://github.com/ricemath/ricemath-constants/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-constants/blob/main/excel/README.md) | [PHP](https://github.com/ricemath/ricemath-constants/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-constants/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-constants/blob/main/vb/README.md) | [Blood](https://github.com/ricemath/ricemath-constants/blob/main/blood/README.md)







The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. It runs in Node and in web pages (WebAssembly, no other dependency).

## Install

When the package is published, install it with `npm install @ricemath/constants`.

The package is an ES module (Node 22 or later, or a browser that supports top-level `await`). It loads `constants.wasm` from its own folder when you import it.

## Example

```js
import * as c from '@ricemath/constants';

await c.load();

console.log(c.value('speed_of_light'));
console.log(c.measured('fine_structure_constant'));
console.log(c.unit('speed_of_light'), c.find('hbar'), c.key(c.find('hbar')));
try {
  c.valueIn('planck', 2018);
} catch (e) {
  console.log(e.name, e.kind, e.argument, '-', e.reason);
}
```

Output:

```text
299792458
{ value: 0.0072973525643, uncertainty: 1.1e-12 }
m s-1 9 hbar
ConstantsError invalid_input year - the library has no adjustment of this year, see `years()`
```

## Arguments and results

A constant is a `number` (its index in `list()`) or a `string` (its key, for example `'planck'`). Numbers are plain JavaScript `number` values; text is `string`; lists are `number[]`. No function in this package gives an integer above 2^53, so `bigint` is not used. A year is a whole number from 0 to 65535. The module gives its memory back after each call, also after an error: it has two fixed buffers and no allocator.

## Number types

The usual functions return JavaScript `number` values with double precision.
The ending `F32` gives a single-precision result, still stored as a JavaScript
`number`. It rounds once with `Math.fround`. For a measured result, it rounds
both the value and its uncertainty. A finite result outside the single-precision
range throws `ConstantsError`; very small results may round to zero.

```js
console.log(c.speedOfLight());    // 299792458
console.log(c.speedOfLightF32()); // 299792448
```

The arguments stay the same: a constant is a key or an index, and a year is a
whole number. No function has a real parameter, so there are no integer and ratio
forms. A `bigint` or `{ num, den }` is not an accepted index or year. In particular,
`2n ** 53n + 1n` and a ratio with denominator zero are rejected there.

Functions that return an index, a year, text, a flag or a list have no `F32` form:
`find`, `fromKey`, `search`, `list`, `codataYear`, `years`, `isExact`, `isExactIn`,
`unit`, `name` and `key`. The general getters `value`, `uncertainty`,
`relativeUncertainty`, `measured` and the named `U` getters also have no `F32`
form; use their usual forms to keep double precision.
The existing lists and measured objects require no new allocation in the
WebAssembly library.

## Errors

Every error is a `ConstantsError` (it extends `Error`) with three fields:

- `kind`: `'invalid_input'`, `'length'` (text longer than 256 bytes) or `'internal'`.
- `argument`: the name of the argument, as in the Rust crate: `c`, `text`, `year`, `from_year` or `to_year`.
- `reason`: a short sentence.

## Functions

- `value(c)`, `uncertainty(c)`, `relativeUncertainty(c)`: numbers. The uncertainty of an exact constant is 0.
- `isExact(c)`: `boolean`.
- `measured(c)`: `{ value, uncertainty }`.
- `unit(c)`, `name(c)`, `key(c)`: `string`. A number with no unit has the unit `'1'`.
- `find(text)`: the index of the constant that a key, symbol or name gives (case is ignored). It throws when no constant, or two constants, match.
- `fromKey(text)`: the index of the constant with this exact key.
- `search(text)`: `number[]`, the indexes of the constants that match. An empty text matches all.
- `list()`: `number[]`, the indexes of all constants.
- `codataYear()`: the year of the main table.
- `years()`: `number[]`, the years of the adjustments in the package.
- `valueIn(c, year)`, `measuredIn(c, year)`, `isExactIn(c, year)`: as above, for the adjustment of that year.
- `changeInSigma(c, fromYear, toYear)`: the change of a constant between two adjustments, in units of the earlier standard uncertainty.
- Named constants (value only): `speedOfLight()`, `planck()`, `reducedPlanck()`, `elementaryCharge()`, `boltzmann()`, `avogadro()`, `gasConstant()`, `gravitation()`, `electronMass()`, `protonMass()`, `neutronMass()`, `atomicMassConstant()`, `fineStructure()`, `vacuumPermittivity()`, `vacuumPermeability()`, `stefanBoltzmann()`, `rydberg()`, `bohrRadius()`, `bohrMagneton()`, `faraday()`.
- The same with their uncertainty, as `{ value, uncertainty }`: `speedOfLightU()`, `planckU()`, `reducedPlanckU()`, `elementaryChargeU()`, `boltzmannU()`, `avogadroU()`, `gasConstantU()`, `gravitationU()`, `electronMassU()`, `protonMassU()`, `neutronMassU()`, `atomicMassConstantU()`, `fineStructureU()`, `vacuumPermittivityU()`, `vacuumPermeabilityU()`, `stefanBoltzmannU()`, `rydbergU()`, `bohrRadiusU()`, `bohrMagnetonU()`, `faradayU()`.

`await load()` loads `constants.wasm` next to the wrapper in Node or a browser.
`await load(bytes)` accepts an `ArrayBuffer` or a typed array instead. Existing calls
without `load()` also work: the module initializes when imported.

TypeScript types are in `index.d.ts`.

## Licence

MIT OR Apache-2.0, at your option.

## Release notes

### 0.1.0

- First release for JavaScript and TypeScript: all the constants of CODATA 2022 with value, uncertainty, unit and exact flag.
- Lookup by key and search; the adjustments of 2014 and 2010; `changeInSigma`.
- TypeScript types in `index.d.ts`.

## Batch calls

`valueBatch`, `uncertaintyBatch`, `relativeUncertaintyBatch`, `valueInBatch`
and `changeInSigmaBatch` write results into a caller-owned `Float64Array`.
They take one array per input, with the output last. All lengths must agree.
For example:

```js
const output = new Float64Array(2);
c.valueBatch(['planck', 'speed_of_light'], output);
```

Each result has the bits of the scalar call. Invalid rows get NaN; later rows
are still evaluated, and the first error is thrown with its zero-based `index`.
A length error leaves the output unchanged. The wrapper uses fixed buffers in
chunks of up to 16 rows. These batch calls have no f32, integer or ratio forms:
they take identifiers and years and write doubles.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-constants/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
