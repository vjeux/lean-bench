# lean-bench

Benchmarks for Lean 4 toolchains. Each of the 29 benchmarks in `benchmarks/` stresses one part of
what Lean users wait for: tactics, elaboration, the kernel, the compiler and runtime, Lake builds,
editing in the language server, proof search, Mathlib, and restoring a build cache. A Rust runner
times any number of toolchains on them, alternating between the toolchains, and records wall time,
CPU time and peak memory.

Any toolchain can be measured: a Lean release, a nightly, a fork or a local build. The benchmarks
target Lean v4.36.0 and Mathlib v4.36.0.

## Quick start

```sh
cargo build --release --manifest-path runner/Cargo.toml
runner/target/release/lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <other> --runs 3 --out-dir out
runner/target/release/lean-bench compare out/v4.36.0.json out/<other>.json
```

The first run with a toolchain prepares it, untimed, under `work/<toolchain>/`: a copy of Mathlib
for the benchmarks that need it (`library-search`, `startup-tactics`, `kernel-check`,
`cold-cache-restore`) and the builds of Lake projects. Every other benchmark needs nothing but
Lean core (`--exclude` the four above to skip Mathlib).

## The benchmarks

| benchmark | category | kind | what it runs |
|---|---|---|---|
| `bv-lrat` | tactics | lean | `bv_decide`: 80 small goals and large LRAT certificate checks |
| `bv-sat` | tactics | lean | `bv_decide` on hard UNSAT problems |
| `grind` | tactics | lean | `grind` and `omega`: E-matching, congruence closure, rings, linear arithmetic |
| `simp` | tactics | lean | `simp`: rewriting, discrimination trees, AC normalization, `simp_all` |
| `doomed-tc-search` | elaboration | lean | failing instance searches with fallbacks, coercions, AC-ordered `simp` |
| `generated-data-heavy` | elaboration | lean | a generated 10,000-entry table compiled to code; 200 types deriving 5 classes |
| `parser-macro` | elaboration | lean | syntax categories, `macro_rules`, notations, a large macro-expanded file |
| `pretty-print` | elaboration | lean | the delaborator and formatter on rich dependent declarations |
| `recursion-match` | elaboration | lean | the match compiler, structural and well-founded mutual recursion |
| `structures` | elaboration | lean | structure diamonds, instance unification, postponed instance problems |
| `big-proof` | kernel | lean | hundreds of bulky proof slabs assembled into one theorem (high memory) |
| `kernel-check` | kernel | tool | `leanchecker --fresh` on the import closure of a Mathlib module |
| `kernel-reduce` | kernel | lean | `decide +kernel`, interval certificates, deep `let` chains, structure eta |
| `codegen` | compiler | lean | the compiler on long `do` blocks, `let` chains and specializations |
| `interpreter` | runtime | lean | `#eval` of CPU-heavy pure programs |
| `native-runtime` | runtime | lake-exe | a compiled executable: allocation, big-number GCD, `ByteArray` loops |
| `lake-incremental` | build | lake-inc | a no-op rebuild, then a proof-only edit of a leaf of a 40-module package |
| `lake-parallel` | build | lake-build | a cold build of a 40-module package using the module system |
| `lakefile-lean-custom` | build | lake-build | a cold and a no-op build of a `lakefile.lean` workspace with a custom target |
| `precompile-tactics` | build | lake-build | a `precompileModules` tactic library and 240 proofs using its tactics |
| `cli-proof-edit` | incremental | cli-edit | 5 one-line mid-proof edits, each checked by a fresh `lean` |
| `lsp-proof-edit` | incremental | lsp-edit | the same 5 edits in one `lean --server` session |
| `lsp-soak` | incremental | lsp-edit | a 25-edit editing session: time and the file worker's memory growth |
| `dsp-portfolio` | search | proof-search | Draft-Sketch-Prove: 4 holes, 7 candidate tactics each |
| `tactic-tree` | search | proof-search | a 16-step backtracking tactic tree with wrong probes |
| `repl-multi-client` | prover | multi-client | 4 concurrent server sessions sharing 24 holes of 5 candidates each |
| `library-search` | mathlib | mathlib | `import Mathlib`, then 30 `exact?`, `apply?` and `rw?` searches |
| `startup-tactics` | mathlib | mathlib | `import Mathlib`, a first `exact?`, then `aesop`, `ring`, `linarith`, `norm_num` |
| `cold-cache-restore` | setup | cache-restore | a Mathlib project's cold start from a remote cache, then its first `lake build` |

Each benchmark is a folder: its `bench.toml` (kind, category, description, source, and the edits
or probes of interactive ones) and its input files. `benchmarks/_mathlib/` is the Lake project
requiring Mathlib that the Mathlib benchmarks share.

## How each kind runs

| kind | timed |
|---|---|
| `lean` | `lean <file>`, after reading the toolchain's `.olean` files into the page cache (untimed) |
| `mathlib` | `lean <file>` with the `LEAN_PATH` of the toolchain's Mathlib project (each toolchain first runs two untimed `import Mathlib`) |
| `lake-build` | `lake build` in a fresh copy of the project; with `noop = true`, a second, no-op `lake build` too |
| `lake-inc` | after an untimed build: a no-op `lake build`, then edits of `edit_file`, each followed by `lake build` |
| `lake-exe` | the executable of the project, built untimed |
| `lsp-edit` | `lean --server`: after an untimed open, each edit (`didChange`, `waitForDiagnostics`, `$/lean/plainGoal`); also the file worker's memory growth, right after the edits and once it idled (`LEAN_BENCH_SETTLE_MS`, default 6 s) |
| `cli-edit` | after an untimed `lean <file>`, each edit followed by `lean <file>` |
| `proof-search` | `lean --server`: each probe as a `didChange` and `waitForDiagnostics`; a server advertising `experimental.sleanSnapshotRpc` checks them on proof-state snapshots instead (`LEAN_BENCH_SNAPSHOT_MODE`: `holes`, `tree` or `off`) |
| `multi-client` | `clients` concurrent `lean --server` sessions, each on its own copy of the file, from all ready to the last probe checked; peak memory is the sum of the sessions' |
| `tool` | `<toolchain>/bin/<tool> <args>`, with the Mathlib project's `LEAN_PATH` when `mathlib = true` |
| `cache-restore` | in a copy of the project with fresh caches: stock Lean runs `lake exe cache get` then `lake build`; a slean release runs `lake build` with `SLEAN_CDN` |

`cache-restore` serves the caches itself over loopback HTTP at `throttle_mbps` with `rtt_ms` per
request (100 Mbit/s and 30 ms), from `LEAN_BENCH_STOCK_CACHE` (default `~/.cache/mathlib`) and
`LEAN_BENCH_SLEAN_CDN` (a CDN channel directory), so both download over the same network. With
`LEAN_BENCH_RESTORE_LIVE=1` they download from the published servers instead.

The server kinds (`lsp-edit`, `proof-search`, `multi-client`) wait for `textDocument/waitForDiagnostics`
after each edit. A benchmark's `wait = "progress"` (or `LEAN_BENCH_LSP_WAIT=progress` for all of them)
waits instead for `$/lean/fileProgress` to report nothing processing for the edit's version, and for that
version's diagnostics: what an editor shows as done.

The `search` and `prover` benchmarks pass `-Dserver.reportDelayMs=0` to the server: its 200 ms
delay before reporting diagnostics avoids flicker in an editor, which a prover does not need.

## Results

Each run of `lean-bench run` writes one JSON file per toolchain: the toolchain (`lean --version`,
githash), the machine, and for each benchmark every run and the best one (wall, user and system
time, peak RSS, major page faults). With several toolchains, `run` alternates between them for
every benchmark and run, in the given order on odd-numbered runs and in reverse on even-numbered
ones, so that no toolchain always runs first.

`compare` prints the ratio of each benchmark (other / base, for time and peak memory), the
geometric mean of each category and of all benchmarks, and the everyday compilation geometric
mean: every benchmark but `interpreter` and the `search` and `prover` categories, whose ratios
measure a JIT or a server's session machinery more than compilation.

Published results are in [`results/`](results/README.md).

## Command reference

```
lean-bench run --toolchain <name or path>[@KEY=VALUE]... [--runs N] [--out-dir DIR | --out FILE...]
               [--filter S]... [--exclude S]... [--label NAME]... [--machine-id ID] [--timeout SECONDS]
               [--mathlib-cache auto|never] [--mathlib-from <toolchain>] [--lean-arg ARG]... [--no-warm]
lean-bench setup --toolchain <name or path>...      # prepare toolchains without timing anything
lean-bench compare <base.json> <other.json> [--metric wall|user|rss] [--json OUT]
lean-bench matrix <base.json> <other.json>... [--steps]   # many result files against one
lean-bench merge --out OUT <part.json>... [--replace]     # one toolchain measured on several machines
lean-bench table <results.json>                      # the benchmarks as a Markdown table with times
lean-bench list                                      # the benchmarks
```

## Adding a toolchain

`--toolchain` takes an elan toolchain name (`leanprover/lean4:v4.36.0`, `v4.36.0`, or
`vjeux/slean:v4.36.0-slean.1.2.0`; elan installs it if needed) or a directory holding `bin/lean` and
`bin/lake`, such as a Lean build's `build/release/stage1`. The runner puts that `bin/` first on
`PATH` and clears `LEAN_PATH` and the related variables, so `lean-toolchain` files are not
consulted. `@KEY=VALUE` sets an environment variable for everything the toolchain runs, so one
build can be measured with and without a switch, as two toolchains.

The Mathlib benchmarks need Mathlib's `.olean` files from the toolchain's Lean build (Lean checks
its githash). `--mathlib-cache auto` (the default) downloads Mathlib's prebuilt files, which exist
for Lean releases and for forks built at a release commit; `--mathlib-from <toolchain>` copies
Mathlib from another prepared toolchain with the same githash; `--mathlib-cache never` builds
Mathlib from source.

## Adding a benchmark

Add a folder under `benchmarks/` with its input files and a `bench.toml` giving its `kind`,
`category`, `description` and `source`, the `path` of its input file (default: the folder itself,
for a Lake project), and `expect` for output to check. `lean-bench list` checks it. A benchmark
should run for 5 to 60 seconds, be deterministic, pass on every toolchain measured, and stress
mostly one thing that no other benchmark covers.

## License

Apache License 2.0 ([LICENSE](LICENSE)). Some benchmarks include files adapted from the Lean 4
repository, also under the Apache License 2.0; [NOTICE](NOTICE) lists them.
