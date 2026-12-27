# lean-bench

Benchmarks for Lean 4 toolchains. Each of the 68 benchmarks in `benchmarks/` stresses one part of
what Lean users wait for: tactics, elaboration, the kernel, the compiler and runtime, compiled
programs, real-world programs, Lake builds,
editing in the language server, proof search, Mathlib, the everyday workflow of a Mathlib user, and
restoring a build cache. A Rust runner times any number of toolchains on them, alternating between
the toolchains, and records wall time, CPU time and peak memory. It runs each toolchain only
through its `lean` and `lake` and the options the user gives, never through anything specific to
one implementation.

Any toolchain can be measured: a Lean release, a nightly, a fork or a local build. The benchmarks
target Lean v4.36.0 and Mathlib v4.36.0.

`lean-bench corpus` builds real-world Lean packages end to end instead: public repositories pinned
at commits, grouped by Lean version under [`corpora/`](corpora) (Lean v4.33.1 to v4.37.0, from
Mathlib itself to verification projects, law formalizations and every package Reservoir verified),
with each toolchain's time, memory and per-module diagnostics side by side.

`lean-bench history` measures the other half of a day's work, `lake build` after an edit: a project's
own commits, each built over the one before, and edits by hand of every kind
([A project's history](#a-projects-history)).

## Quick start

```sh
cargo build --release --manifest-path runner/Cargo.toml
runner/target/release/lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <other> --runs 3 --out-dir out
runner/target/release/lean-bench compare out/v4.36.0.json out/<other>.json
```

The first run with a toolchain prepares it, untimed, under `work/<toolchain>/`: a copy of Mathlib
for the benchmarks that need it (kind `mathlib`, or `mathlib = true`: the `mathlib`, `workflow` and
`setup` categories, `kernel-check`, the `mathlib-edit-*` benchmarks and `repl-mathlib`) and the
builds of Lake projects. Every other benchmark needs nothing but Lean core: `--filter` and
`--exclude` (substrings of names) choose what runs, and `lean-bench list` shows every benchmark.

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
| `layout-structs` | runtime | lake-exe | arrays of float structures: an `Array Vec3` built, updated in place and summed; nested `Particle` structures summed |
| `prog-cedar-authorize` | programs | lake-exe | Cedar's Lean specification (cedar-policy/cedar-spec, pinned) authorizing 300 requests against 2,500 entities and 163 policies |
| `cb-binarytrees`, `cb-binarytrees-st` | compiled | lake-exe | binary trees of depth 21, built and checked across tasks, and on one thread |
| `cb-channel`, `cb-select` | compiled | lake-exe | `Std` channels: 4 threads passing 100,000 messages; `select` over channels, 400,000 rounds |
| `cb-const-fold`, `cb-deriv` | compiled | lake-exe | constant folding of a deep expression tree; symbolic differentiation |
| `cb-hashmap`, `cb-phashmap`, `cb-treemap` | compiled | lake-exe | `Std.HashMap`, `Lean.PersistentHashMap`, `Std.TreeMap`: inserts, lookups, erasures, iteration |
| `cb-rbmap`, `cb-rbmap-checkpoint`, `cb-rbmap-fbip`, `cb-rbmap-library` | compiled | lake-exe | red-black trees of 2,000,000 keys: plain, with shared checkpoints, functional but in place, `Lean.RBMap` |
| `cb-ilean-roundtrip`, `cb-parser` | compiled | lake-exe | an `.ilean`'s JSON built, compressed and parsed back; Lean's parser on `Init/Prelude.lean`, 50 times |
| `cb-io-compute`, `cb-iterators`, `cb-sigma-iterator` | compiled | lake-exe | file IO and sorting; iterator combinators; iterators over dependent pairs, 30,000,000 steps |
| `cb-liasolver`, `cb-nat-repr`, `cb-qsort`, `cb-unionfind` | compiled | lake-exe | a linear integer arithmetic solver; `Nat.repr` of big numbers; quicksort; union-find in a state monad |
| `lake-incremental` | build | lake-inc | a no-op rebuild, then a proof-only edit of a leaf of a 40-module package |
| `lake-parallel` | build | lake-build | a cold build of a 40-module package using the module system |
| `lakefile-lean-custom` | build | lake-build | a cold and a no-op build of a `lakefile.lean` workspace with a custom target |
| `precompile-tactics` | build | lake-build | a `precompileModules` tactic library and 240 proofs using its tactics |
| `cli-proof-edit` | incremental | cli-edit | 5 one-line mid-proof edits, each checked by a fresh `lean` |
| `lsp-proof-edit` | incremental | lsp-edit | the same 5 edits in one `lean --server` session |
| `lsp-soak` | incremental | lsp-edit | a 25-edit editing session: time and the file worker's memory growth |
| `mathlib-edit-order-lsp`, `-field-lsp`, `-matrix-lsp` | incremental | lsp-edit | one-proof edits near the top, middle and bottom of Mathlib's `Order/Basic`, `Algebra/Field/Basic` and `Data/Matrix/Basic`, in one `lean --server` session |
| `mathlib-edit-order-cli`, `-field-cli`, `-matrix-cli` | incremental | cli-edit | the same edits, each checked by a fresh `lean` |
| `dsp-portfolio` | search | proof-search | Draft-Sketch-Prove: 4 holes, 7 candidate tactics each |
| `tactic-tree` | search | proof-search | a 16-step backtracking tactic tree with wrong probes |
| `repl-multi-client` | prover | multi-client | 4 concurrent server sessions sharing 24 holes of 5 candidates each |
| `repl-mathlib` | prover | repl | leanprover-community/repl, built by each toolchain: `import Mathlib`, then 100 short theorems checked in that environment |
| `library-search` | mathlib | mathlib | `import Mathlib`, then 30 `exact?`, `apply?` and `rw?` searches |
| `startup-tactics` | mathlib | mathlib | `import Mathlib`, a first `exact?`, then `aesop`, `ring`, `linarith`, `norm_num` |
| `import-lean`, `import-mathlib` | workflow | lean, mathlib | `import Lean` and `import Mathlib`, with the toolchain's caches as earlier runs left them |
| `import-lean-first`, `import-mathlib-first` | workflow | lean, mathlib | the same from an empty home: a user's first run |
| `mathlib-headers` | workflow | mathlib | five Mathlib files with different imports, each by a new `lean` from an empty home |
| `proofs-100` | workflow | mathlib | `import Mathlib` once, then 100 short proofs: a prover's batch |
| `lsp-open-mathlib` | workflow | lsp-open | the language server opening five files that import Mathlib at once |
| `lake-mathlib-edit` | workflow | lake-inc | a project requiring Mathlib: a no-op `lake build`, then a proof edit of a leaf and its rebuild |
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
| `lake-exe` | the executable of the project, built untimed in a fresh copy after its dependencies are fetched (`lake env true`; the build's wall time is recorded as `setup_s`) |
| `lsp-edit` | `lean --server`: after an untimed open, each edit (`didChange`, `waitForDiagnostics`, `$/lean/plainGoal`); also the file worker's memory growth, right after the edits and once it idled (`LEAN_BENCH_SETTLE_MS`, default 6 s) |
| `cli-edit` | after an untimed `lean <file>`, each edit followed by `lean <file>` |
| `proof-search` | `lean --server`: each probe as a `didChange` and `waitForDiagnostics` |
| `multi-client` | `clients` concurrent `lean --server` sessions, each on its own copy of the file, from all ready to the last probe checked; peak memory is the sum of the sessions' |
| `tool` | `<toolchain>/bin/<tool> <args>`, with the Mathlib project's `LEAN_PATH` when `mathlib = true` |
| `cache-restore` | in a copy of the project with fresh caches: the toolchain's fetch command (default `lake exe cache get`), then `lake build` |
| `lsp-open` | `lean --server`: `copies` copies of the file opened at once, until every copy's diagnostics are in; memory is the peak of the server's whole process tree |
| `repl` | the program `exe` of the Lake package at `repo`@`rev` (fetched and built once per toolchain), over leanprover-community/repl's JSON protocol: the first command of the file (blank-line separated) makes the environment, each other one runs in it and must answer without error or `sorry`; `steps_s` gives the environment's time and the checks' |

The `programs` benchmarks run real-world Lean code: a public package required at a pinned commit
(its `lake-manifest.json` pins every dependency), driven by a small program of the benchmark's
own, with its output checked byte for byte like the `compiled` ones.
On a machine without a network, `LEAN_BENCH_SEEDS` names a folder with a subfolder for each of them
that holds its packages as `.lake/packages` has them, checked out before.

The `compiled` benchmarks are the programs of Lean v4.36.0's own `tests/compile_bench`, each a Lake
project of one executable run with the arguments Lean's benchmark harness gives it (each file names
its source). A run counts only when the program's whole output equals the benchmark's
`expect_output` file byte for byte (`expected.out`, stock Lean's output), each `measurement: NAME
...` line cut to its name on both sides as Lean's harness does, since those lines carry the
program's own timings. A benchmark's `[env]` table sets environment variables of its timed runs
(`cb-const-fold` needs `LEAN_STACK_SIZE_KB`, as upstream).

`fresh_home = true` (kinds `lean`, `mathlib`, `tool`) starts every timed run from an empty home
(`HOME` and `XDG_CACHE_HOME`), so what a toolchain does on a user's first run is timed.
`run --fresh-home` does the same for every benchmark: no run finds what an earlier one kept there.
`files` (kinds `lean`, `mathlib`) runs several files, each by a `lean` of its own, their times added up. A
path starting with `mathlib:` (in `files`, or the `path` of `lsp-edit` and `cli-edit`) is in the
sources of the toolchain's Mathlib. A `lake-inc` benchmark with `mathlib = true` requires Mathlib
by path from `mathlib-packages/`, which the runner links to the toolchain's built Mathlib project,
so that nothing is fetched or rebuilt. The edit kinds record each step's time (`steps_s`: for
`lake-inc` the no-op build first).

`cache-restore` serves the caches itself over loopback HTTP at `throttle_mbps` with `rtt_ms` per
request (100 Mbit/s and 30 ms), so every toolchain downloads over the same network: by default
Mathlib's cache from `LEAN_BENCH_STOCK_CACHE` (default `~/.cache/mathlib`), fetched by
`lake exe cache get` with `MATHLIB_CACHE_GET_URL` naming the server. A toolchain with a cache of
its own says how it restores, by its label: `--restore-dir LABEL=DIR` (what the server serves),
`--restore-command LABEL='COMMAND'` (the fetch before `lake build`; empty when `lake build`
fetches by itself) and `--restore-env LABEL=KEY=VALUE` (the environment of both steps, `{url}`
standing for the server's address). With `LEAN_BENCH_RESTORE_LIVE=1` they download from the
published servers instead.

The server kinds (`lsp-edit`, `proof-search`, `multi-client`) wait for `textDocument/waitForDiagnostics`
after each edit. A benchmark's `wait = "progress"` (or `LEAN_BENCH_LSP_WAIT=progress` for all of them)
waits instead for `$/lean/fileProgress` to report nothing processing for the edit's version, and for that
version's diagnostics: what an editor shows as done.

The `search` and `prover` benchmarks pass `-Dserver.reportDelayMs=0` to the server: its 200 ms
delay before reporting diagnostics avoids flicker in an editor, which a prover does not need.

## Corpora

A corpus is a manifest, `corpora/<Lean version>/<tier>.json`: packages on public code hosts, each
at a full commit, with the `lake build` targets to build (default: the workspace's), the modules to
rebuild for a slice of a cached library, extra environment, and a time limit. `lean-bench corpus
list` lists them:

| corpus | packages |
|---|---|
| `v4.33.1/x86-model` | anthropics/rattle's model of x86-64 and Linux with its proofs |
| `v4.34.1/alpoge-dec14` | the 15 proof projects of Deicyde/alpoge-dec14, each on its own Mathlib |
| `v4.35.0/tier1` | flagship verification, compiler and crypto packages (anneal, lean-openssl) |
| `v4.35.0/leap-projects`, `v4.36.0/leap-projects` | the projects of zksecurity/leap's project matrix, at the commits it lists |
| `v4.36.0/tier1` | a smoke tier: compilers, kernel checkers, tactics, SMT, crypto, math, documentation |
| `v4.36.0/pl-verif` | PL and systems verification projects |
| `v4.36.0/reservoir` | the 175 packages Reservoir's CI verified on Lean v4.36.0 |
| `v4.36.0/law` | the 247 formalizations of law the Lean law map links |
| `v4.36.0/mega` | module slices of very large code bases (Mathlib, TauCeti, formal-papers, ...) |
| `v4.36.0/mathlib`, `v4.37.0/mathlib` | Mathlib from source as the workspace and as a dependency, and a new project's first build from an empty home |
| `v4.37.0/tier1` | cslib at its v4.37.0 toolchain bump |

```sh
runner/target/release/lean-bench corpus run --tier v4.36.0/leap-projects \
    --toolchain leanprover/lean4:v4.36.0 --toolchain <other> --runs 2 --jobs 16 --out-dir out
```

`corpus run` fetches each package once (its commit alone, submodules included) and prepares it
once with the first toolchain, untimed: `lake env true` fetches its dependencies, and for a
package that depends on Mathlib, Mathlib's prebuilt files come from `lake exe cache get`. In a
corpus that names a `mathlib` revision, a package on another Mathlib revision is moved to it
first, so that no toolchain rebuilds Mathlib. Lake's compiled configurations are removed, so that
each toolchain elaborates the lakefiles itself. Then each toolchain builds a copy of the prepared
tree with `lake build` from an empty home (`HOME` and `XDG_CACHE_HOME`), followed by a no-op
`lake build`; with `--warm-home`, each toolchain keeps one home across its builds instead, filled
by an untimed build of each package first (a user whose caches are already filled). A package's `cache` says where Mathlib's built files come from: `prepared` (the
default, as above), `none` (everything from source), or `timed`: each toolchain fetches them in
its timed build from the empty home with its own cache command (`--cache-command
LABEL='COMMAND'`, default `lake exe cache get`), as a new project's first build does.

Every toolchain builds at the same path (`<work-dir>/build/<package>`) and runs from a copy of
itself at the same path (`<work-dir>/toolchain`), so what a build embeds of either path is the same
for all of them. For each build the report gives:

- wall, user and system time; with `--runs N`, the mean of N runs, the toolchains taking turns in
  ABBA order (in the given order on odd rounds, reversed on even ones);
- peak memory of the whole process tree, sampled every 150 ms (`LEAN_BENCH_SAMPLE_MS`): the
  anonymous memory (the sum of the processes' proportional `Pss_Anon` and `Pss_Shmem`, so that pages
  forked processes share count once: what the build needs in RAM, without the files it maps, such
  as `.olean`s, which the system can drop and read again) and the proportional set size (`Pss`),
  the highest over the runs. Background processes a build leaves running, such as servers, are
  adopted by the runner and count too; after the build they get `LEAN_BENCH_LEFTOVER_S` (10 s) to
  finish and are then stopped, so that every run starts alike;
- the modules built and the messages each printed: a toolchain is `exact (N modules)` against the
  first toolchain when it built the same N modules and each printed the same messages, warnings
  included, Lake's progress and timings aside;
- with `--instructions`, the user-space instructions of the build (`perf stat -e instructions:u`),
  which depend less on the machine's load than time does;
- with `--compare`, the files each build wrote (traces aside), compared byte for byte with the first
  toolchain's; this is meaningful between toolchains that write the same artifact formats;
- with `--lake-probes`, what Lake's other commands cost in the built workspace: `lake env true`
  (loading it) and `lake setup-file` of the last module built (what opening that file costs).

The report is `<out-dir>/corpus-<version>-<tier>.json` and a Markdown table (`.md`), rewritten
after each package. The memory figures, the ABBA order and the per-module exactness follow the
method of zksecurity/leap's project matrix.

## A project's history

A build from nothing is rare. What somebody who works on a project waits for is `lake build` after
an edit, and how long that takes depends on the edit: a proof in a file that nobody imports, or an
instance in one that thousands of files stand on. `lean-bench history` measures it in two ways.

**The project's own commits.** `history run` builds the commit before a range, untimed, then checks
out each commit of the range over the one before and runs `lake build`. Every commit counts,
whatever it changes. For each one the results have the wall and processor time, the peak memory, the
modules built and those that failed, and what the commit changed: only comments, a proof, a new
theorem, a definition, a statement, an instance or an attribute, notation, imports, the project's
setup (`runner/src/edits.rs` reads it off the text). At the end the project is built from nothing,
and every file is compared with the one that the builds after the edits left, so that a build that's
fast because it left something stale shows.

```sh
runner/target/release/lean-bench history run --project <tree> --name leanprover-community/mathlib4 \
    --base <commit> --last <commit> --toolchain leanprover/lean4:v4.36.0 --needed --out stock.json
runner/target/release/lean-bench history compare stock.json other.json
```

`<tree>` is a working tree of the project with its packages in place and a `.git` that has the
commits; its files are overwritten. With `--needed`, the results also say how many of the built
modules had to be: those whose files came out otherwise than they were.

**Edits by hand.** Commits are what's left of a day's edits, and big ones. `history edits` makes each
edit of a list, builds, takes it back and builds again; whatever isn't as it was after that is
reported as wrong. [`edits/mathlib-v4.36.0.toml`](edits/mathlib-v4.36.0.toml) has 56 edits of Mathlib,
one of each kind in a file that 7,933 of its modules need, in one that 1,911 need, and in one that
none needs, those that don't compile among them.

`history kinds` lists what each commit of a range changes and how many files stand above it, and
builds nothing: it's how to pick a range before spending a day on it.

Run both toolchains on one machine, by turns, and compare only what built alike: `history compare`
names the commits and edits where one side failed and the other didn't.

## Results

Each run of `lean-bench run` writes one JSON file per toolchain: the toolchain (`lean --version`,
githash), the machine, and for each benchmark every run and the best one (wall, user and system
time, peak RSS, major page faults, and on Linux the peak anonymous memory and PSS of the run's
process tree, as for corpora). With several toolchains, every run of a benchmark is a round of one
run of each, and their order turns by one each round: with `--runs` as many as there are toolchains,
or a multiple, each has had each place equally often. A later run in a round is quicker by a few
percent, so `compare` refuses two results whose places differ or aren't written down, one run of each
among them; `--any-order` compares them all the same, and says so.

`lean-bench footprint` gives what each toolchain weighs: its directory's files and bytes, on disk
and as a tar through `zstd -19` (what a download would be), and the build outputs of the Mathlib
project it prepared.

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
               [--fresh-home]
               [--restore-dir LABEL=DIR]... [--restore-command LABEL=COMMAND]... [--restore-env LABEL=KEY=VALUE]...
lean-bench setup --toolchain <name or path>...      # prepare toolchains without timing anything
lean-bench compare <base.json> <other.json> [--metric wall|user|rss] [--json OUT]
lean-bench matrix <base.json> <other.json>... [--steps]   # many result files against one
lean-bench merge --out OUT <part.json>... [--replace]     # one toolchain measured on several machines
lean-bench table <results.json>                      # the benchmarks as a Markdown table with times
lean-bench list                                      # the benchmarks
lean-bench footprint --toolchain <name or path>... [--label NAME]... [--no-compress] [--json OUT]
lean-bench corpus list [--tier <version>/<tier> | --manifest FILE]
lean-bench corpus run (--tier <version>/<tier> | --manifest FILE) --toolchain <name or path>[@KEY=VALUE]...
               [--label NAME]... [--runs N] [--jobs N] [--filter S]... [--exclude S]...
               [--cache-command LABEL=COMMAND]... [--instructions] [--compare] [--lake-probes] [--warm-home]
               [--keep] [--no-noop]
               [--timeout-s SECONDS] [--work-dir DIR] [--out-dir DIR]
lean-bench history run --project DIR --name NAME --base COMMIT --last COMMIT --toolchain <name or path>[@KEY=VALUE]
               --out FILE [--label NAME] [--logs DIR] [--needed] [--check-every N | --no-check] [--resume]
               [--timeout-s SECONDS] [-- TARGET...]
lean-bench history edits --project DIR --name NAME --edits FILE --toolchain <name or path>[@KEY=VALUE]
               --out FILE [--label NAME] [--timeout-s SECONDS] [-- TARGET...]
lean-bench history kinds --repo DIR --base COMMIT --last COMMIT
lean-bench history compare <base.json> <other.json> [--slowest N]
```

## Adding a toolchain

`--toolchain` takes an elan toolchain name (`leanprover/lean4:v4.36.0`, `v4.36.0`, a fork's
`owner/repo:tag`, or a name made with `elan toolchain link`; elan installs it if needed) or a
directory holding `bin/lean` and `bin/lake`, such as a Lean build's `build/release/stage1`. The runner puts that `bin/` first on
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
