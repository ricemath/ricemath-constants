Plan: excel/ TypeScript package over wasm/js. tools/gen_excel.py reads wasm/js/index.d.ts and writes excel/functions.json, excel/manifest.xml, excel/src/registry.ts (checked in gate).
Hand-written: excel/src/runtime.ts (broadcast, error map), excel/src/functions.ts, test replay + coverage under Node type stripping.
eslint is not installed here: gate step stops with a message (rule: do not skip).
Done: generator, runtime, tests pass (4857 checks), gate step added; eslint missing so gate stops there.
