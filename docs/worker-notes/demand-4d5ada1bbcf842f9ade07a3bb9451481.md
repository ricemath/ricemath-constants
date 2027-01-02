Start: review says gate failed with LTO internal compiler error (zstd) in build; likely env flake. Check state of matlab work and focused tests.
Done: generators --check clean, cargo test workspace green, capi build ok; LTO zstd ICE was a toolchain/cache flake, no source change needed.
