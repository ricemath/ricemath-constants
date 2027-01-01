I will continue the batch implementation and preserve the packet scope and criteria.
I will inspect the repository rules and existing tests before changing code.
I will reproduce retained language-generator failures and add focused Rust regression coverage.
I will use focused mw-test checks; the whole gate is reserved for merge tests.
The retained Excel failure is reproducible in the generator: buffer APIs are treated as worksheet calls, which have no output-buffer parameter description. I added a Rust regression before changing the generator.
mw-test could not collect Rust tests because it passed --collect-only to Cargo. Direct focused offline Cargo tests are building. The Excel generator now explicitly documents all five buffer APIs and retains scalar worksheet range calls.
The Excel regression failed with KeyError: out before the fix. After the fix, all eight batch tests, WebAssembly coverage, and all nine Excel XLL replay tests pass. I am checking C/Python batches and Excel runtime integration next.
C batch tests pass (5); targeted Python batch tests pass (3). Excel coverage accounts for 63 exports, replay passes 4857 checks, and TypeScript checking passes. MATLAB generation, bibliography, formatting and repository lint checks pass. The whole gate remains reserved for merge tests.
Finished: fixed Excel generator handling and regenerated its page; added two Rust regressions. Final batch tests pass (8), focused Clippy passes, and WebAssembly replay passes 19805 total checks. No whole gate was run, as required; merge tests must verify criterion 3.
