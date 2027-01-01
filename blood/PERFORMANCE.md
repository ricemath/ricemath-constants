# Blood performance (developer documentation)

This page records the baseline of the unchanged Blood port, before any library edit.
The gate compiles `blood/bench/` with `blood check`. It runs no benchmark and compares no time.

## Run

Run these in a disposable copy of `blood/`. Tool output stays in the copy and is not committed.

```sh
export BLOOD_TOOLCHAIN_AUTO=0 BLOOD_OFFLINE=1
ulimit -v 8388608
nice -n 10 blood bench --save before
nice -n 10 blood bench --compare before
nice -n 10 blood profile example.main --lines
nice -n 10 blood profile example.main --alloc
```

## Environment

- Compiler: `blood 0.0.25 (store vintage #e480e909)`, benchmarks built with -O3.
- Operating system: Linux 7.0.0-44-generic.
- Architecture: x86_64, Intel Xeon E5-2650 v4 @ 2.20GHz, 8 logical CPUs.
- Same computer for all runs. Two runs of `blood bench --save`.

## Baseline (median ns per call, two runs; a range when the runs differ by more than 10 %)

| Benchmark | Run 1 | Run 2 | Value |
|---|---|---|---|
| bench_find_symbol | 615.3 | 1180.6 | 615 to 1181 |
| bench_from_key | 742.7 | 1071.5 | 743 to 1072 |
| bench_measured | 24.43 | 15.51 | 15.5 to 24.4 |
| bench_measured_exact | 3.06 | 3.06 | 3.06 |
| bench_measured_in_2014 | 218.7 | 202.5 | 203 to 219 (spread under 10 %) |
| bench_measured_new | 3.12 | 3.62 | 3.1 to 3.6 |
| bench_planck | 20.48 | 21.98 | 20.5 to 22.0 |
| bench_relative_uncertainty | 28.46 | 21.13 | 21.1 to 28.5 |
| bench_speed_of_light | 24.84 | 15.00 | 15.0 to 24.8 |
| bench_uncertainty | 19.38 | 19.29 | 19.3 |
| bench_value | 13.13 | 16.71 | 13.1 to 16.7 |
| bench_value_in_2010 | 87.93 | 128.5 | 88 to 129 |
| bench_value_in_2014 | 99.54 | 121.8 | 100 to 122 |
| bench_value_in_2022 | 19.43 | 14.08 | 14.1 to 19.4 |

Results above 10 ns differ by noise of the shared computer; only the order of size is stable.

## Hotspots

- The lookups `find` and `from_key` (about 0.6 to 1.1 microseconds) scan all constants and compare text.
- `value_in` and `measured_in` for 2010 and 2014 (about 90 to 220 ns) scan a table of text keys. The year 2022 path is direct.
- The accessors (`value`, `uncertainty`, `measured`) cost 3 to 30 ns.

Profile evidence: `blood profile example.main --alloc` shows 4 allocations and 0 buffer copies for the example program.
`blood profile --lines` could not sample: the kernel setting `perf_event_paranoid=4` refuses `perf record`.
Line-level hotspots above come from the source and the benchmark times, not from samples.

## Coverage of the benchmarks

`blood/bench/main.blood` has one `bench_NAME` for each of these public functions: `value`, `uncertainty`,
`relative_uncertainty`, `measured`, `Measured.new`, `Measured.exact`, `value_in`, `measured_in`, `find`,
`from_key`, `speed_of_light`, `planck`. There are fewer than 40.

Omitted (no benchmark; same body shape as the covered ones):
- `unit`, `name`, `key`, `is_exact`: they return a field of the table entry.
- `search`, `list`, `years`, `codata_year`, `Measured.value`, `Measured.std_dev`: list and trivial accessors.
- The other named functions (`reduced_planck`, `elementary_charge`, ... `faraday`) and their `_u` and `_f32` forms: each one is `entry(c).value` or `measured(c)` like `speed_of_light` and `planck`.

Inputs are fixed in the source and use constants from the cases of `examples/blood_table.rs`. Each result is returned as bits of an accumulator.

## Optimization attempts

Line samples were not available (`perf_event_paranoid=4`); the attempts use `blood bench` and the source.

The baseline was reproduced on the same computer with `blood bench --save before` on the unchanged library
(`from_key` 972 ns, `find_symbol` 854 ns, `value_in_2010` 88 ns, `value_in_2014` 88 ns; these agree with the ranges above).

| Attempt | Result | Decision |
|---|---|---|
| `from_key`: compare the text length before the text in the scan. | `from_key` 580, 661, 667 ns in three runs, against 743 to 1072 ns before. The ranges overlap. One `--compare` run printed `CHECKSUM_MISMATCH` for `find_symbol`, which this change does not touch. `blood test`: 45 of 45 passed. | Not retained: the gain is not above tool noise, and the checksum message is not explained. |

Untouched modules (no measured gain, time limit of the session): `lookup`, `years`, `named`, `table_2010`, `table_2014`, `table_2022`.
Not tried: a direct index for `value_in` (2010, 2014) and an alias table without `split` in `by_alias`; both need a
reproducible measurement with a lower noise first. No library code, public name or signature changed.
