I will preserve the existing batch implementation and resolve both retained merge conflicts.
I will check the MATLAB generator and WebAssembly coverage failures against the current sources.
I will use focused tests only; the full gate belongs to merge validation in this run.
Resolved conflict intent: retain Python batch calls and generated f32 imports; MATLAB already skips batch signatures. WebAssembly needs real exports to preserve its coverage check. mw-test failed because its Rust adapter sends pytest collection options; use focused cargo commands.
Added actual WebAssembly batch exports and JavaScript wrappers rather than weakening coverage; Node replay now checks all five calls, requested lengths, invalid rows, length errors and cross-chunk error order.
Rust batch tests (6), MATLAB generator check and WebAssembly coverage pass. The wasm32 build succeeds. Regenerated the merged bibliography page, which was stale; checking Node/Python runtime and strict Clippy next.
Node scalar/batch replay passes 16178 checks; all 21 Python tests pass. Strict Clippy passes. The number-form replay required documenting batch exclusions in the npm page; added the explanation and TypeScript batch examples.
All runtime tests now pass, including number-form replay, Python lint/types and language parity (86 functions, 13 languages). Moved the npm batch section before its required footer; focused final checks cover merged number forms and batch behavior. Full gate remains reserved for merge tests.
