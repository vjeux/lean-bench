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
| [`versions/`](versions/) | every release from v4.24.0 to v4.36.0, v4.37.0-rc1 and rc2, `nightly-2026-12-07` and `grh-perf`, one file each, run interleaved (README, "Lean versions"), merged from the files of each machine in [`versions-parts/`](versions-parts/) | the 13 `core/` programs other than `core/compiled` | best of 3 |
| [`versions-tstack1g/`](versions-tstack1g/) | v4.24.0 to v4.30.0 and v4.35.0 with `lean --tstack=1048576` | `core/interpreter` | best of 3 |
| [`mathlib-versions/`](mathlib-versions/) | v4.35.0 with `mathlib/` and `mathlib-v4.35.0-ported/`, v4.36.0 with `mathlib-v4.36.0/` (`run1` to `run3`); v4.35.0 and v4.36.0 with the module versions `mathlib-v4.35.0-module/` and `mathlib-v4.36.0-module/` (`run4`) | the 6 `mathlib/…` programs (`run1`), `mathlib/typeclass-grh` (`run2`, `run3`), the 4 that build on v4.36.0 (`run4`) | best of 3 |
| [`versions-check/`](versions-check/) | v4.24.0, v4.35.0 and v4.37.0-rc2 again, with the warm-up of the files `lean` loads | one program per machine A, B, C | best of 3 |
| [`slean-2026-12-12/`](slean-2026-12-12/) | `leanprover/lean4:v4.36.0` and [slean](https://github.com/vjeux/slean)'s profile-guided release build (`cargo xtask slean --pgo`, main `a7fcc7f50`), run interleaved on machine E (its README has the comparison and the three programs where slean is slower) | all 20, and `search/` again with `LEAN_BENCH_SNAPSHOT_MODE=tree` | best of 3 |
| [`slean-all-rust/`](slean-all-rust/) | `leanprover/lean4:v4.36.0` and slean built all-Rust after Gate 0 (main `94fe2194a`, every port on, `cargo xtask slean --pgo`; `link-check`: no compiled Lean code linked), run interleaved in alternating order on machine E (its README has the comparison, the moves since the morning and the two programs where slean is slower) | all 20, and `search/` again with `LEAN_BENCH_SNAPSHOT_MODE=tree` | best of 3 |

Comparisons written by `lean-bench compare --json`:

- [`grh-perf-vs-stock.json`](grh-perf-vs-stock.json): `v4.35.0-run2.json` → `grh-perf.json`
  (patches and build configuration).
- [`grh-perf-vs-base.json`](grh-perf-vs-base.json): `base-eb6cafb.json` → `grh-perf-run2.json`
  (patches only).
- [`slean-2026-12-12/slean-pgo-vs-v4.36.0.json`](slean-2026-12-12/slean-pgo-vs-v4.36.0.json):
  `slean-2026-12-12/v4.36.0.json` → `slean-2026-12-12/slean-pgo-a7fcc7f50.json` (and the same for
  the `search/` files with `-search-tree`).
- [`slean-all-rust/slean-pgo-vs-v4.36.0.json`](slean-all-rust/slean-pgo-vs-v4.36.0.json):
  `slean-all-rust/v4.36.0.json` → `slean-all-rust/slean-pgo-94fe2194a.json` (and the same for the
  `search/` files with `-search-tree`).

Compare two files with `lean-bench compare base.json other.json`, or many with
`lean-bench matrix base.json other.json…`.

## Machines

The files at the top of the table were measured on one machine, A. The files in `versions/`,
`versions-parts/`, `versions-tstack1g/`, `versions-check/` and `mathlib-versions/` come from four
machines of the same type, A to D; every program in them records the machine it ran on
(`benchmarks[].machine`: its id, CPU model, cores, memory, OS and kernel), and every ratio in the
README compares runs made on one machine. All four are:

- CPU: AMD EPYC (Genoa), a KVM virtual machine with 40 vCPUs (one thread per core),
  L2 1 MiB per core, L3 32 MiB
- Memory: 98 GiB
- OS: CentOS Stream 9, Linux 6.16, btrfs on a virtual disk
- Shared development machines: other services were running, so each program was run three
  times and the fastest run is reported.

Machine E, which measured [`slean-2026-12-12/`](slean-2026-12-12/), is a smaller machine of the
same CPU: an AMD EPYC (Genoa) KVM virtual machine with 30 vCPUs and 78 GiB of memory, CentOS
Stream 9, Linux 6.16, btrfs; shared too, measured in a window agreed with its other user.
