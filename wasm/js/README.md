<!-- user-page -->
# @ricemath/constants

The recommended values of the fundamental physical constants (CODATA), each with its standard uncertainty, its unit and a flag that says if it is exact. It runs in Node and in web pages (WebAssembly, no other dependency).

## Install

```sh
npm install ./path/to/ricemath-constants/wasm/js
```

The package is an ES module (Node 18 or later, or a browser that supports top-level `await`). It loads `constants.wasm` from its own folder when you import it.

## Example

```js
import * as c from '@ricemath/constants';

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

TypeScript types are in `index.d.ts`.

## Licence

MIT OR Apache-2.0, at your option.
