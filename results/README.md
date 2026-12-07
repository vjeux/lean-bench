# Results

Each file is the output of `lean-bench run` (see the top-level README for the format).

| file | toolchain | programs | runs |
|---|---|---|---|
| [`v4.35.0.json`](v4.35.0.json) | `leanprover/lean4:v4.35.0` (commit `eb6cafb7290e`) | all 20 | best of 3 |
| [`v4.34.0-core.json`](v4.34.0-core.json) | `leanprover/lean4:v4.34.0` (commit `293d5d0c0c3f`) | the 14 core programs | best of 3 |
| [`v4.35.0-run2.json`](v4.35.0-run2.json) | `leanprover/lean4:v4.35.0`, run interleaved with `grh-perf.json` | all 20 | best of 3 |
| [`grh-perf.json`](grh-perf.json) | [vjeux/lean4@`grh-perf`](https://github.com/vjeux/lean4/tree/grh-perf) (`016be87`, githash of v4.35.0) | all 20 | best of 3 |
| [`base-eb6cafb.json`](base-eb6cafb.json) | unmodified v4.35.0 (`eb6cafb`) built like `grh-perf`, run interleaved with `grh-perf-run2.json` | 19 (no `core/compiled`) | best of 3 |
| [`grh-perf-run2.json`](grh-perf-run2.json) | `grh-perf` again, run interleaved with `base-eb6cafb.json` | 19 (no `core/compiled`) | best of 3 |

Comparisons written by `lean-bench compare --json`:

- [`grh-perf-vs-stock.json`](grh-perf-vs-stock.json): `v4.35.0-run2.json` → `grh-perf.json`
  (patches and build configuration).
- [`grh-perf-vs-base.json`](grh-perf-vs-base.json): `base-eb6cafb.json` → `grh-perf-run2.json`
  (patches only).

Compare two files with `lean-bench compare base.json other.json`.

## Machine

All results here were measured on the same machine:

- CPU: AMD EPYC (Genoa), a KVM virtual machine with 40 vCPUs (one thread per core),
  L2 1 MiB per core, L3 32 MiB
- Memory: 98 GiB
- OS: CentOS Stream 9, Linux 6.16, btrfs on a virtual disk
- A shared development machine: other services were running, so each program was run three
  times and the fastest run is reported.
