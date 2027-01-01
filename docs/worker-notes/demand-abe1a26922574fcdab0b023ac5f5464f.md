I will continue the batch implementation and preserve the packet scope and criteria.
I will inspect the repository rules and existing tests before changing code.
I will reproduce retained language-generator failures and add focused Rust regression coverage.
I will use focused mw-test checks; the whole gate is reserved for merge tests.
The retained Excel failure is reproducible in the generator: buffer APIs are treated as worksheet calls, which have no output-buffer parameter description. I added a Rust regression before changing the generator.
mw-test could not collect Rust tests because it passed --collect-only to Cargo. Direct focused offline Cargo tests are building. The Excel generator now explicitly documents all five buffer APIs and retains scalar worksheet range calls.
