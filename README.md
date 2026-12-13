# lean-bench

A performance and memory benchmark suite for the [Lean 4](https://github.com/leanprover/lean4)
toolchain: **29 benchmarks** that each isolate one distinct performance or memory
regime — tactics, SAT/LRAT, elaboration, pretty-printing, type classes, kernel reduction,
high-memory big proofs, codegen, interpreter vs native runtime, `module`-system Lake builds &
early cutoff, interactive LSP & CLI mid-proof edits, AI proof search (`dsp-portfolio` &
backtracking `tactic-tree`), Mathlib startup + `exact?` library search, and (v3) a long LSP editing
session with memory growth, a `lakefile.lean` workspace, generated data with derived instances,
doomed instance searches, a multi-client prover harness, library search over all of Mathlib, a
`precompileModules` tactic package, kernel re-checking of compiled modules and a cold Mathlib cache
restore over a throttled network — plus a Rust runner
that compares **both timing (wall/user) and peak memory (Max RSS)** side-by-side across any
toolchains.

- `core/`: 13 standalone programs covering tactics, SAT/LRAT, elaboration, kernel reduction, a
  high-memory big proof (`core/big-proof`), compiler codegen, interpreter, and native runtime.
- `build/ModulePkg/`: a 40-module Lean 4.36 `module`-system Lake package with heavy unexported
  private proofs, used by `build/lake-parallel` (cold) and `build/lake-incremental` (no-op +
  private proof-only leaf edit early cutoff).
- `incremental/`: a 160-theorem edit target timed under both persistent LSP `didChange` +
  `$/lean/plainGoal` (`incremental/lsp-proof-edit`) and CLI `lean` (`incremental/cli-proof-edit`,
  measuring cold startup vs resident CLI daemons).
- `search/`: AI proof-search workloads timed over `lean --server` (and native proof-state
  snapshotting when advertised): Draft-Sketch-Prove portfolio (`search/dsp-portfolio`, 4 holes × 7
  candidate tactics = 28 probes) and a 16-step backtracking tactic tree (`search/tactic-tree`).
- `mathlib/`: a clean `v4.36.0` Lake project testing `import Mathlib` + first `exact?` library
  search (`LazyDiscrTree`) + interpreted Mathlib tactics (`aesop`, `ring`, `linarith`, `nlinarith`,
  `norm_num`, `positivity`, `field_simp`, `gcongr`).
- `runner/`: the `lean-bench` command (reports both time and peak RSS with geometric means).

## Quick start

```sh
cargo build --release --manifest-path runner/Cargo.toml
runner/target/release/lean-bench run --toolchain leanprover/lean4:v4.36.0 --runs 3 --out results/mine.json
runner/target/release/lean-bench compare results/v4.36.0.json results/mine.json
```

The first `run` with a toolchain prepares any needed Lake targets untimed under `work/<toolchain>/`.
Every program but `mathlib/*` and `verify/kernel-check` needs nothing beyond Lean core
(`--exclude mathlib --exclude verify` runs them with zero
Mathlib download).

## The 20 benchmarks

Verified on stock `leanprover/lean4:v4.36.0` (single-run validation on a shared 30-core box; peak
RSS is reported alongside wall and user time for every benchmark):

| Program | Category | Kind | What it stresses | Wall (s) | Max RSS (MiB) |
|---|---|---|---|--:|--:|
| [`core/simp`](core/Simp.lean) | tactics | `lean` | `simp` / `DiscrTree` rewriting, AC normalization, `simp_all` | 16.6 | 794 |
| [`core/grind`](core/Grind.lean) | tactics | `lean` | `grind` E-matching, ring, linear arith + `omega` Fourier-Motzkin | 26.7 | 1577 |
| [`core/bv-lrat`](core/BvLrat.lean) | tactics | `lean` | 80 small `bv_decide` goals (subprocess/FFI) + LNSym LRAT checks | 18.8 | 896 |
| [`core/bv-sat`](core/BvSat.lean) | tactics | `lean` | hard UNSAT bit-vector & pigeonhole SAT search (CaDiCaL vs Kissat) | 15.9 | 860 |
| [`core/parser-macro`](core/ParserMacro.lean) | elaboration | `lean` | syntax categories, `macro_rules`, notations, macro-heavy text | 20.2 | 1182 |
| [`core/recursion-match`](core/RecursionMatch.lean) | elaboration | `lean` | structural match compiler + well-founded mutual recursion | 25.6 | 1927 |
| [`core/pretty-print`](core/PrettyPrint.lean) | elaboration | `lean` | delaborator (`ppExpr`) & syntax formatter on rich dependent types | 5.1 | 1620 |
| [`core/structures`](core/Structures.lean) | elaboration | `lean` | algebraic `extends` diamonds + postponed metavariable-stuck TC | 12.0 | 530 |
| [`core/kernel-reduce`](core/KernelReduce.lean) | kernel | `lean` | `decide +kernel`, interval-arithmetic cert, deep let-DAG, nested eta | 36.0 | 962 |
| [`core/big-proof`](core/BigProof.lean) | kernel | `lean` | high-memory 2,400-slab proof-tree assembly (~8.5M `Expr`s via `addDecl`) | 45.0 | 2511 |
| [`core/codegen`](core/Codegen.lean) | compiler | `lean` | LCNF, specialization, IR on long `do` blocks & `let` chains | 17.3 | 772 |
| [`core/interpreter`](core/Interpreter.lean) | runtime | `lean` | `#eval` in the IR interpreter (interpreter vs Cranelift JIT) | 16.9 | 1750 |
| [`core/native-runtime`](core/NativeRuntime) | runtime | `lake-exe` | compiled native: allocator/RC, big-`Nat` GCD, `ByteArray` XXH64/scan | 6.3 | 125 |
| [`build/lake-parallel`](build/ModulePkg) | build | `lake-build` | cold `lake build` of a 40-module Lean `module`-system package | 2.1 | 349 |
| [`build/lake-incremental`](build/ModulePkg) | build | `lake-inc` | warm no-op `lake build` + private proof-only leaf edit (early cutoff) | 0.8 | 310 |
| [`incremental/lsp-proof-edit`](incremental/ProofEdit.lean) | incremental | `lsp-edit` | 5 consecutive 1-line edits at theorem 40/160 via LSP `didChange` + `plainGoal` | 3.5 | 605 |
| [`incremental/cli-proof-edit`](incremental/ProofEdit.lean) | incremental | `cli-edit` | exact same 5 edits via CLI `lean` (cold startup vs resident daemon) | 12.0 | 571 |
| [`search/dsp-portfolio`](search/DspPortfolio.lean) | search | `proof-search` | Draft-Sketch-Prove: 4 `sorry` holes × 7 candidate tactics = 28 probes | 6.6 | 520 |
| [`search/tactic-tree`](search/TacticTree.lean) | search | `proof-search` | 16-step backtracking tactic tree mid-file (`plainGoal` + backtracks) | 10.0 | 544 |
| [`mathlib/startup-tactics`](mathlib/bench/StartupSearchTactics.lean) | mathlib | `mathlib` | `import Mathlib` + first `exact?` (`LazyDiscrTree`) + `aesop`/`ring`/etc. | — | ~7000 |

Every program runs to completion without errors or `sorry` on stock v4.36.0; the runner checks
exit codes, rejects `sorry` on final states, verifies expected diagnostic/error outcomes on wrong
proof-search probes, and checks expected stdout markers.


## The v3 additions (Dec 13 2026): 9 more real-world programs

The first 20 overlap only on purpose: `incremental/lsp-proof-edit` and
`incremental/cli-proof-edit` share a file and its edits to compare an editor session against
fresh `lean` runs, `build/lake-parallel` and `build/lake-incremental` share a package (cold against
warm), and the two `search/*` programs are two shapes of one harness. v3 adds what real projects do
that none of the 20 times, each next to its nearest neighbor:

| Program | Category | Kind | What it adds (nearest existing program) | Wall (s) | Max RSS (MiB) |
|---|---|---|---|--:|--:|
| [`core/generated-data-heavy`](core/GeneratedData.lean) | elaboration | `lean` | a 10,000-entry data table compiled to code (`maxRecDepth` raised, as such files do) + 200 types deriving `DecidableEq`/`Repr`/`BEq`/`Hashable`/`Ord` (`core/codegen` compiles long `do` blocks; nothing else derives instances) | 24.3 | 1371 |
| [`core/doomed-tc-search`](core/DoomedSearch.lean) | elaboration | `lean` | searches that fail and fall back: missing `Decidable` and class instances behind `first \| decide \| …`, `Nat`/`Int` `binop%` coercions, `acLt`-ordered AC `simp` (`core/structures` times searches that succeed) | 14.3 | 766 |
| [`build/lakefile-lean-custom`](build/LakefileWorkspace) | build | `lake-build` | cold and then no-op `lake build` of a `lakefile.lean` workspace: Lake elaborates the configuration on every run, a local `require`d package, a custom target (`build/lake-parallel` is one TOML-configured package) | 4.3 | 848 |
| [`incremental/lsp-soak`](incremental/Soak.lean) | incremental | `lsp-edit` | 25 edits in 5 rounds (rename a binder near the top, insert and remove a lemma mid-file, toggle the last proof), and the file worker's resident memory after them minus after the first elaboration (`incremental/lsp-proof-edit` makes 5 edits in one proof) | 15.7 | 563 (+44) |
| [`prover/repl-multi-client`](prover/ReplMulti.lean) | prover | `multi-client` | 4 concurrent `lean --server` sessions on one header, 24 holes × 5 candidate tactics dealt out to them, plain `didChange` edits only (`search/*` is one session, with slean's snapshot RPC when the server has it) | 6.7 | 1906 |
| [`mathlib/library-search`](mathlib/bench/LibrarySearch.lean) | mathlib | `mathlib` | `import Mathlib` + 30 library searches (`exact?`, `apply?`, `rw?`) over the `LazyDiscrTree` of every lemma (`mathlib/startup-tactics` times one first search together with the import and interpreted tactics) | 16.5 | 9424 |
| [`build/precompile-tactics`](build/PrecompilePkg) | build | `lake-build` | cold `lake build` of a `precompileModules := true` tactic library (stock compiles it to C, links a shared library with clang and loads it into every downstream `lean`) + 12 modules whose 240 proofs run its tactics | 6.4 | 1604 |
| [`verify/kernel-check`](mathlib) | kernel | `tool` | `leanchecker --fresh Mathlib.Logic.Relation`: the kernel re-checks every declaration of the module's import closure (Init, Batteries, the Mathlib modules below it) from the compiled `.olean` files, with no export step, on any Lean version that ships `leanchecker` (`core/kernel-reduce` times reduction inside elaboration) | 72.4 | 1066 |
| [`setup/cold-cache-restore`](setup/MathlibConsumer) | setup | `cache-restore` | a new user's first build of a project requiring Mathlib: restore Mathlib's build from a cache served by the runner over loopback HTTP at 100 Mbit/s + 30 ms per request (stock: `lake exe cache get`; slean: `SLEAN_CDN`), then the first `lake build` (no other program downloads anything) | 60.9 | 2787 |

Stock v4.36.0, single runs on the shared 30-core box (load 20-30). `lsp-soak`'s RSS column also
gives the file worker's growth over the 25 edits; `repl-multi-client`'s RSS is the sum of the
four sessions' peaks. `verify/kernel-check` uses `--fresh` on one module because stock v4.36.0's `leanchecker` crashes (SIGSEGV) when it re-checks several Mathlib modules in parallel (`leanchecker Mathlib.Logic`, 47 modules; `Mathlib.Order.Defs`, 5), while one module at a time passes. The ninth, `setup/cold-cache-restore`, restores Mathlib's build into a fresh `import Mathlib` project from a cache the runner serves over loopback HTTP at 100 Mbit/s and 30 ms per request, then runs the first `lake build`. Stock v4.36.0 takes 60.9 s (`lake exe cache get` pulls 9,117 `.ltar` files, 439 MiB). A slean run needs a release toolchain (its `lib/lean/slean-core.slean`, which the CDN objects are deltas over) and slean-cdn accepting `http://` on loopback; until both exist, slean toolchains fail this program with that reason. The runner stops a step that fetched under 1 MiB in 240 s, rather than let it build Mathlib from source.

`compare` reports, besides the geometric mean over every program, the **everyday compilation
geometric mean**: every program but `core/interpreter` (`#eval` of CPU-heavy programs, where a JIT
against an interpreter gives 14-22x) and the `search/*` and `prover/*` harnesses (whose session
and snapshot machinery gives similar factors). `core/native-runtime` stays in (a result's README
says when its two executables are byte-identical). For `lsp-edit` programs it also lists the file
worker's RSS growth (end minus start, median run) of both toolchains.

## Running

```
lean-bench run --toolchain <name or path>[@KEY=VALUE]... [--filter <substring>]... [--exclude <substring>]...
               [--runs N] [--out <file.json>]... [--out-dir <dir>] [--label <name>]...
               [--mathlib-cache auto|never] [--mathlib-from <name or path>] [--mathlib-dir <dir>]...
               [--timeout <seconds>] [--machine-id <id>] [--lean-arg <arg>]... [--no-warm]
lean-bench compare <base.json> <other.json> [--metric wall|user|rss] [--json <comparison.json>]
lean-bench matrix <base.json> <other.json>... [--steps]   # many files against one, as a table
lean-bench merge --out <merged.json> <part.json>... [--replace]  # one toolchain, several machines
lean-bench setup --toolchain <name or path>...   # prepare toolchains without timing anything
lean-bench list                                  # the programs
lean-bench table <results.json>                  # the Markdown table above
```

`compare` now prints **both timing (`wall` or `user`) and peak RSS (`MiB`) side-by-side** by
default, with per-category and overall geometric mean ratios for both speed and memory (`--metric rss`
shows RSS alone).

A toolchain may carry environment variables for every process it runs: `--toolchain
<name or path>@KEY=VALUE[@KEY=VALUE...]`, labeled `<name>-KEY_VALUE`. Giving one build twice, with
and without a switch (`--toolchain tc --toolchain tc@SLEAN_SAT_BITBLAST=0`), measures that switch
in the same alternating order as two toolchains. How each kind of program is run:

| kind | timed workload |
|---|---|
| `lean` (`core/*.lean`) | `<toolchain>/bin/lean <file>` |
| `mathlib` (`mathlib/bench/**`) | `<toolchain>/bin/lean <file>` with `LEAN_PATH` from `mathlib/` |
| `lake-build` (`build/ModulePkg`, `build/LakefileWorkspace`) | cold `<toolchain>/bin/lake build` in a fresh copy of the project; with `noop = true`, then a no-op `lake build` there too (the two summed) |
| `lake-inc` (`build/ModulePkg`) | untimed cold `lake build`, then timed no-op `lake build` + leaf-module edits |
| `lake-exe` (`core/NativeRuntime`) | the executable built (untimed) by `<toolchain>/bin/lake build` |
| `lsp-edit` (`incremental/*`) | persistent `lean --server`: untimed `didOpen`, then timed `didChange` + `waitForDiagnostics` + `$/lean/plainGoal`; also records the file worker's RSS after the edits minus after the untimed open |
| `cli-edit` (`incremental/*`) | untimed warmup `lean <file>`, then timed sequential edits + `lean <file>` |
| `proof-search` (`search/*`) | persistent `lean --server`: untimed sketch open, then timed portfolio / backtracking tactic probes: one `didChange` + `waitForDiagnostics` per probe, or, when the server advertises `capabilities.experimental.sleanSnapshotRpc`, slean's snapshot RPC, chosen by `LEAN_BENCH_SNAPSHOT_MODE`: `holes` (the default) runs each run of wrong probes on a hole as one `$/slean/snapshotCapture` + one parallel `$/slean/snapshotBranch` and still edits the document for `keep` probes; `tree` runs `keep` steps on snapshots too (the holes a step opens are the goals of its child snapshot, worked one at a time with `goalIndex`) and edits the document once at the end, then checks it for errors and `sorry`; `off` (or `LEAN_BENCH_NO_SNAPSHOT_RPC=1`) forces the edits |
| `multi-client` (`prover/*`) | `clients` (default 4) concurrent `lean --server` sessions (with `-Dserver.reportDelayMs=0`, as for the `search/*` programs: an editor's 200 ms anti-flicker delay before diagnostics, which a prover does not need), each on its own copy of the file: untimed open, then timed from all sessions ready to the last done, each checking its share of the probes (the holes dealt out round-robin) with plain `didChange` + `waitForDiagnostics`; peak RSS is the sum of the sessions' peaks |
| `tool` (`verify/kernel-check`) | `<toolchain>/bin/<tool> <args>` in the directory `path`, with Mathlib's `LEAN_PATH` when `mathlib = true` |
| `cache-restore` (`setup/*`) | untimed: a copy of the project `path` with the package sources of the toolchain's Mathlib project and fresh cache directories; timed, with the runner serving the cache over loopback HTTP at `throttle_mbps` (100) and `rtt_ms` (30) per request: `lake exe cache get` (`MATHLIB_CACHE_GET_URL`) then `lake build` for stock Lean, `lake build` with `SLEAN_CDN` for slean; the served files come from `LEAN_BENCH_STOCK_CACHE` (default `~/.cache/mathlib`) and `LEAN_BENCH_SLEAN_CDN` (a channel directory) |

Before timing any Mathlib program, `run` and `setup` run two untimed `import Mathlib` per toolchain: a toolchain's first import of a module set can do one-time work (slean writes its import image then, in a child process, and the next run maps it cold), which a user's later runs do not pay.

The result file is JSON: the toolchain (`lean --version`, `lean --githash`), the machine, and for
each program the best run and every run (wall, user, sys, max RSS MiB, major faults).

With several toolchains, `run` alternates between them for every program and run: in the given
order on odd-numbered runs (1, 3, ...) and in reverse on even-numbered ones. On these machines the
second of two back-to-back runs takes about 1.3% fewer cycles (an A/A test of one toolchain
against itself), so a fixed order would favor the toolchains listed later. The result files
measured before Dec 12 2026 (including `results/slean-2026-12-12/`) used the fixed order.

## Historical v1 results (v4.34.0 against v4.35.0)

[`results/v4.34.0-core.json`](results/v4.34.0-core.json) holds the 14 core programs run with
stock v4.34.0 on the same machine (best of 3). `lean-bench compare results/v4.35.0.json
results/v4.34.0-core.json` prints:

```
ratio = other / base (wall time; below 1 means other is better)

benchmark              category         base s     other s    ratio
core/simp              tactics           16.27       18.32    1.126
core/grind             tactics           10.57       11.04    1.045
core/omega             tactics           16.06       16.88    1.051
core/decide            kernel            17.28       23.69    1.371
core/bv-decide         tactics           17.39       27.82    1.600
core/interpreter       runtime           19.38       19.44    1.003
core/compiled          runtime           12.52       13.56    1.083
core/codegen           compiler          16.75       17.77    1.061
core/wf-recursion      elaboration       11.12       11.54    1.038
core/structural        elaboration       14.34       15.19    1.059
core/deriving          elaboration       15.81       16.68    1.055
core/parser-macro      elaboration       19.82       20.81    1.050
core/structures        elaboration       12.33       13.13    1.064
core/lake-parallel     build              8.48        9.30    1.097

geometric mean per category:
  build          1.097  (1 program)
  compiler       1.061  (1 program)
  elaboration    1.053  (5 programs)
  kernel         1.371  (1 program)
  runtime        1.042  (2 programs)
  tactics        1.186  (4 programs)

geometric mean ratio over 14 programs: 1.113
not compared: mathlib/startup (not in other), mathlib/typeclass-grh (not in other), mathlib/kernel-grh (not in other), mathlib/linter-grh (not in other), mathlib/aesop (not in other), mathlib/tactics (not in other)
```

v4.34.0 is 11% slower over the core programs, and much slower on `bv_decide` and on evaluation
by `decide`. The Mathlib programs need Mathlib built by the toolchain under test, so they only
run with toolchains that can build the pinned Mathlib.

## Example: the grh-perf fork against v4.35.0

[`results/grh-perf.json`](results/grh-perf.json) is
[vjeux/lean4@`grh-perf`](https://github.com/vjeux/lean4/tree/grh-perf) (`016be87`), six commits on
top of v4.35.0, built with the checkout at the v4.35.0 commit so that its githash is v4.35.0's
and Mathlib's oleans are valid for it:

- perf: check unused section variables without revisiting shared subterms
- perf: use a flat hash table for the cache of kernel expression replacement
- perf: cache interpreter symbol lookups by name address
- perf: remember the search path entry of each package root when importing
- perf: skip persistent children when marking objects persistent
- chore: add CMake options for profile-guided optimization of the Lean binaries

It was run interleaved with stock v4.35.0 on the same machine, three runs each
([`results/v4.35.0-run2.json`](results/v4.35.0-run2.json) is the stock side):

```sh
lean-bench run --toolchain leanprover/lean4:v4.35.0 --toolchain /path/to/grh-perf \
  --mathlib-from leanprover/lean4:v4.35.0 --runs 3 \
  --out results/v4.35.0-run2.json --out results/grh-perf.json
```

`lean-bench compare results/v4.35.0-run2.json results/grh-perf.json`:

```
ratio = other / base (wall time; below 1 means other is better)

benchmark              category         base s     other s    ratio
core/simp              tactics           16.38       16.08    0.982
core/grind             tactics           11.21       10.40    0.928
core/omega             tactics           15.97       14.78    0.926
core/decide            kernel            19.05       17.52    0.920
core/bv-decide         tactics           18.26       17.93    0.982
core/interpreter       runtime           19.29       16.34    0.847
core/compiled          runtime           12.51       12.32    0.985
core/codegen           compiler          16.41       16.76    1.022
core/wf-recursion      elaboration       11.23       10.81    0.963
core/structural        elaboration       14.52       13.68    0.942
core/deriving          elaboration       15.73       15.08    0.959
core/parser-macro      elaboration       19.98       19.46    0.974
core/structures        elaboration       12.12       12.01    0.991
core/lake-parallel     build              8.47        7.57    0.894
mathlib/startup        build              4.06        3.68    0.905
mathlib/typeclass-grh  elaboration       61.80       58.17    0.941
mathlib/kernel-grh     kernel            26.72       24.91    0.932
mathlib/linter-grh     elaboration       96.18       37.35    0.388
mathlib/aesop          tactics           16.66       15.14    0.909
mathlib/tactics        tactics           11.13        9.78    0.879

geometric mean per category:
  build          0.899  (2 programs)
  compiler       1.022  (1 program)
  elaboration    0.845  (7 programs)
  kernel         0.926  (2 programs)
  runtime        0.913  (2 programs)
  tactics        0.934  (6 programs)

geometric mean ratio over 20 programs: 0.899
```

The unused-section-variables check of `mathlib/linter-grh` takes 37 s instead of 96 s, and the
interpreter benchmark takes 15% less time; over all 20 programs the fork takes 10% less time.
This comparison mixes differences in build configuration with the effect of the patches; the
[patches-only table](#patches-only-grh-perf-against-v4350-built-the-same-way) below compares the
fork with an unmodified v4.35.0 built the same way. Things to keep in mind when reading these
numbers:

- The fork was built on another machine with the system clang and `libstdc++`, static GMP and
  libuv, and without profile-guided optimization (`lean --version` says
  `x86_64-redhat-linux-gnu`; the official release is built by Lean's CI with its own toolchain),
  so the ratios include the build configuration as well as the six commits.
- The fork's runtime library needs a newer `libstdc++` than this machine's GCC 11, so the
  executable of `core/compiled` was linked with GCC 15 (`gcc-toolset-15` first on `PATH`), which
  also compiled its C code, while stock `leanc` uses the clang shipped with the release: that row
  compares C compilers as much as Lean.
- Run at another time, stock v4.35.0 took 1.4% longer over the suite than in the baseline run
  (`core/decide` 10% longer), which is why toolchains should be compared in one interleaved run.

## Patches only: grh-perf against v4.35.0 built the same way

[`results/base-eb6cafb.json`](results/base-eb6cafb.json) is an unmodified v4.35.0 (`eb6cafb`)
built exactly like the fork: on the same machine, with the same system clang and `libstdc++`, the
same static GMP and libuv, and no profile-guided optimization. It was run interleaved with the
fork ([`results/grh-perf-run2.json`](results/grh-perf-run2.json)), three runs each, without
`core/compiled`: the `leanc` of these two builds expects the C toolchain and libraries of the
machine they were built on, so on the benchmark machine their executables have to be compiled and
linked with a different C compiler, which `core/compiled` would measure:

```sh
lean-bench run --toolchain /path/to/base-eb6cafb --toolchain /path/to/grh-perf \
  --mathlib-from leanprover/lean4:v4.35.0 --exclude core/compiled --runs 3 \
  --out results/base-eb6cafb.json --out results/grh-perf-run2.json
lean-bench compare results/base-eb6cafb.json results/grh-perf-run2.json --json results/grh-perf-vs-base.json
```

```
ratio = other / base (wall time; below 1 means other is better)

benchmark              category         base s     other s    ratio
core/simp              tactics           14.87       15.23    1.024
core/grind             tactics           10.07        9.81    0.974
core/omega             tactics           14.46       14.19    0.981
core/decide            kernel            17.51       16.80    0.959
core/bv-decide         tactics           17.53       17.57    1.002
core/interpreter       runtime           19.20       16.40    0.854
core/codegen           compiler          17.09       16.57    0.970
core/wf-recursion      elaboration       10.41       10.46    1.005
core/structural        elaboration       14.11       14.07    0.997
core/deriving          elaboration       15.99       15.17    0.948
core/parser-macro      elaboration       20.06       19.99    0.997
core/structures        elaboration       12.20       12.38    1.015
core/lake-parallel     build              8.28        7.48    0.904
mathlib/startup        build              4.17        3.77    0.903
mathlib/typeclass-grh  elaboration       60.75       58.72    0.966
mathlib/kernel-grh     kernel            26.55       25.52    0.961
mathlib/linter-grh     elaboration       97.94       37.66    0.385
mathlib/aesop          tactics           16.29       14.85    0.912
mathlib/tactics        tactics           10.40        9.59    0.922

geometric mean per category:
  build          0.904  (2 programs)
  compiler       0.970  (1 program)
  elaboration    0.863  (7 programs)
  kernel         0.960  (2 programs)
  runtime        0.854  (1 program)
  tactics        0.968  (6 programs)

geometric mean ratio over 19 programs: 0.915
```

([`results/grh-perf-vs-base.json`](results/grh-perf-vs-base.json) is this comparison as JSON, and
[`results/grh-perf-vs-stock.json`](results/grh-perf-vs-stock.json) the one of the previous
section.) With the patches alone the suite takes 8.5% less time (geometric mean 0.915; 0.960
without `mathlib/linter-grh`). Compared with the previous table:

- `mathlib/linter-grh` (0.385), `core/interpreter` (0.854), `core/lake-parallel` (0.904),
  `mathlib/startup` (0.903) and `mathlib/aesop` (0.912) gain as much as against the official
  release, so these gains come from the patches.
- Most of the gain on `core/grind`, `core/omega`, `core/decide`, `core/simp` and
  `core/structural` in the previous table comes from the build configuration, not the patches.
- Differences of up to about ±2.5% (`core/simp` 1.024, `core/structures` 1.015) are within the
  run-to-run noise of this machine.

<!-- versions:begin -->
## Lean versions

Every stable release from v4.24.0 to v4.36.0, patch releases included, the two v4.37.0 release
candidates, the nightly of Dec 7 2026 (`4.38.0-nightly-2026-12-07`) and the grh-perf fork of the
sections above, on the 13 `core/` programs other than `core/compiled`. `core/compiled` is left
out because it also times the C compiler and runtime libraries that each toolchain uses to build a
native executable (the fork needs another one, see above). The `mathlib/…` programs need a Mathlib
built for the toolchain, so they are compared only between v4.35.0 and v4.36.0, further below.

Each program ran on one machine, alternating between the 26 toolchains, with three runs per
toolchain; the fastest run is reported. So every ratio below compares two toolchains measured on
the same machine, minutes apart:

| machine | programs |
|---|---|
| A | `core/simp`, `core/interpreter`, `core/parser-macro`, `core/lake-parallel`, `core/wf-recursion` |
| B | `core/decide`, `core/bv-decide`, `core/codegen`, `core/structures`, `core/deriving` |
| C | `core/grind`, `core/omega`, `core/structural` |
| D | the `mathlib/…` programs (v4.35.0 against v4.36.0) |

The four machines are of the same type: AMD EPYC (Genoa) KVM virtual machines with 40 vCPUs, L2
1 MiB per core, L3 32 MiB and 98 GiB of memory, running CentOS Stream 9 with Linux 6.16. Each result
file records, for every program, the machine it ran on (`benchmarks[].machine`: its id from the
table above, CPU model, cores, memory, OS and kernel), and the CPU time (`user_s`, `sys_s`) next to
the wall time of every run. Wall time is what the tables report; for `core/lake-parallel`, which
runs many `lean` processes at once, it is the only meaningful one.

The three programs that `import Lean` (`core/wf-recursion`, `core/deriving`, `core/structural`)
were first measured on machine C, where most of their runs took 1.2 to 1.6 times their CPU time
(`core/wf-recursion` on v4.35.0: 19.0 s, against 12.1 s of user time; 11.7 s now). The cause is
major page faults: with 26 toolchains alternating, the files a toolchain's `lean` loads are
evicted from memory between two runs of that toolchain, and every run reads some of them back
from disk: the `.olean`, `.olean.server`, `.olean.private` and `.ir` files of the modules it imports
and `libleanshared.so`, the code `lean` runs (2.3 GB per toolchain in `lib/lean`). The runner now
reads these files from the toolchain's `lib/lean` before every timed run of a `core/…` file
(untimed; `--no-warm` turns it off) and records the major page faults of every run
(`samples[].major_faults`). The three programs were measured again with it,
`core/wf-recursion` on A, `core/deriving` on B and `core/structural` on C, and the table uses these
runs (`versions-parts/{A,B,C}-rerun/`): no run had more than 54 major faults, and every fastest
run took at most 0.8% more wall time than CPU time (user plus system). Two intermediate reruns of
`core/wf-recursion` that read only part of these files still had up to 5,676 major faults per run
(`versions-parts/A-rerun-oleans-only/`, `versions-parts/A-rerun-oleans-so/`); they are kept but not
used. The fastest runs of the other ten programs took at most 2.2% more wall time than user time,
about their system time, so they were CPU-bound and were not measured again (`core/lake-parallel`
runs many processes at once, so this check does not apply to it). One of them per machine, run
again with the new runner on three toolchains ([`results/versions-check/`](results/versions-check/)):

| program (machine) | v4.24.0 / v4.35.0, table | check | v4.37.0-rc2 / v4.35.0, table | check |
|---|--:|--:|--:|--:|
| `core/simp` (A) | 1.77 | 1.79 | 0.98 | 1.00 |
| `core/codegen` (B) | 1.87 | 1.76 | 0.91 | 0.89 |
| `core/omega` (C) | 1.39 | 1.43 | 0.87 | 0.83 |

Ratios measured hours apart differ by up to 6% (`core/codegen` on v4.24.0), which is the
precision of the table for any one program; none of these programs moves the way the three that
import `Lean` did.

```sh
# on machine A; B and C ran the same command with their own --filter and --machine-id
lean-bench run --machine-id A --runs 3 --timeout 300 --out-dir results/versions-parts/A \
  --filter core/simp --filter core/interpreter --filter core/parser-macro --filter core/lake-parallel \
  --toolchain v4.24.0 --toolchain v4.24.1 … --toolchain v4.37.0-rc2 \
  --toolchain leanprover/lean4-nightly:nightly-2026-12-07 --toolchain /path/to/grh-perf
# then, for each toolchain (--replace: the runs of A-rerun etc. replace the first ones)
lean-bench merge --replace --out results/versions/v4.24.0.json \
  results/versions-parts/{A,B,C,A-rerun,B-rerun,C-rerun}/v4.24.0.json
lean-bench matrix results/versions/v4.35.0.json results/versions/v4.24.0.json …
```

Wall time relative to v4.35.0 (below 1 means faster than v4.35.0); the first row is v4.35.0 in
seconds. ✗ marks a program that fails on that version, with the first error line in the notes
below the table. "geomean" is the geometric mean over the programs that run on that version (their
number in parentheses when not all 13); the last column is the geometric mean over the programs
that run on every version, the one to compare versions by.

| toolchain | simp | grind | omega | decide | bv-decide | interpreter | codegen | wf-recursion | structural | deriving | parser-macro | structures | lake-parallel | geomean | geomean of the 10 common |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| v4.35.0 (s) | 16.6 | 10.7 | 15.3 | 17.2 | 17.5 | 19.3 | 15.9 | 11.7 | 14.3 | 15.6 | 20.0 | 12.0 | 8.6 | 1 | 1 |
| v4.24.0 | 1.77 | ✗1 | 1.39 | 2.34 | 1.67 | ✗2 | 1.87 | 1.93 | ✗3 | 6.44 | 1.57 | 1.89 | 1.59 | 2.005 (10) | 2.005 |
| v4.24.1 | 1.78 | ✗1 | 1.43 | 2.39 | 1.66 | ✗2 | 1.85 | 1.88 | ✗3 | 6.50 | 1.58 | 1.89 | 1.54 | 2.004 (10) | 2.004 |
| v4.25.0 | 1.70 | 1.38 | 1.45 | 2.30 | 1.66 | ✗2 | 1.89 | 1.84 | ✗3 | 1.91 | 1.64 | 1.90 | 1.50 | 1.725 (11) | 1.764 |
| v4.25.1 | 1.71 | 1.38 | 1.41 | 2.32 | 1.66 | ✗2 | 1.92 | 1.87 | ✗3 | 1.93 | 1.61 | 1.89 | 1.55 | 1.731 (11) | 1.770 |
| v4.25.2 | 1.67 | 1.35 | 1.40 | 2.35 | 1.66 | ✗2 | 1.82 | 1.87 | ✗3 | 1.89 | 1.65 | 1.90 | 1.58 | 1.721 (11) | 1.763 |
| v4.26.0 | 1.62 | 1.47 | 1.41 | 2.22 | 1.66 | ✗2 | 1.79 | 1.84 | ✗4 | 1.83 | 1.41 | 1.80 | 1.51 | 1.674 (11) | 1.695 |
| v4.27.0 | 1.61 | 1.43 | 1.38 | 2.18 | 1.66 | ✗2 | 1.77 | 1.68 | 3.61 | 1.86 | 1.40 | 1.70 | 1.43 | 1.742 (12) | 1.651 |
| v4.28.0 | 1.41 | 1.38 | 1.32 | 2.07 | 1.66 | ✗2 | 1.52 | 1.60 | 1.24 | 1.68 | 1.25 | 1.50 | 1.33 | 1.480 (12) | 1.518 |
| v4.28.1 | 1.39 | 1.35 | 1.31 | 2.08 | 1.67 | ✗2 | 1.53 | 1.63 | 1.22 | 1.71 | 1.26 | 1.52 | 1.35 | 1.485 (12) | 1.529 |
| v4.29.0 | 1.36 | 1.29 | 1.21 | 1.54 | 1.65 | ✗5 | 1.35 | 1.42 | 1.15 | 1.55 | 1.20 | 1.27 | 1.09 | 1.330 (12) | 1.354 |
| v4.29.1 | 1.31 | 1.28 | 1.24 | 1.54 | 1.65 | ✗6 | 1.34 | 1.47 | 1.16 | 1.54 | 1.20 | 1.27 | 1.11 | 1.333 (12) | 1.358 |
| v4.30.0 | 1.21 | 1.17 | 1.20 | 1.60 | 1.63 | 1.00 | 1.31 | 1.43 | 1.14 | 1.47 | 1.13 | 1.21 | 1.11 | 1.264 | 1.319 |
| v4.31.0 | 1.19 | 1.12 | 1.14 | 1.51 | 1.62 | 1.02 | 1.23 | 1.14 | 1.12 | 1.44 | 1.14 | 1.16 | 1.09 | 1.213 | 1.254 |
| v4.32.0 | 1.19 | 1.10 | 1.17 | 1.56 | 1.61 | 1.01 | 1.17 | 1.13 | 1.11 | 1.44 | 1.15 | 1.15 | 1.08 | 1.209 | 1.254 |
| v4.32.1 | 1.18 | 1.10 | 1.17 | 1.50 | 1.60 | 1.02 | 1.18 | 1.12 | 1.10 | 1.43 | 1.12 | 1.16 | 1.08 | 1.201 | 1.243 |
| v4.32.2 | 1.20 | 1.08 | 1.16 | 1.51 | 1.61 | 1.02 | 1.18 | 1.16 | 1.12 | 1.44 | 1.13 | 1.16 | 1.11 | 1.209 | 1.254 |
| v4.33.0 | 1.18 | 1.04 | 1.17 | 1.52 | 1.62 | 1.01 | 1.14 | 1.11 | 1.12 | 1.15 | 1.08 | 1.12 | 1.09 | 1.171 | 1.208 |
| v4.33.1 | 1.16 | 1.02 | 1.13 | 1.57 | 1.60 | 1.01 | 1.18 | 1.07 | 1.11 | 1.11 | 1.09 | 1.11 | 1.07 | 1.159 | 1.195 |
| v4.34.0 | 1.19 | 1.01 | 1.09 | 1.35 | 1.59 | 1.02 | 1.11 | 1.05 | 1.08 | 1.10 | 1.08 | 1.07 | 1.06 | 1.128 | 1.158 |
| v4.34.1 | 1.19 | 1.04 | 1.09 | 1.41 | 1.60 | 1.01 | 1.13 | 1.08 | 1.08 | 1.09 | 1.06 | 1.08 | 1.09 | 1.140 | 1.172 |
| v4.35.0 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.000 | 1.000 |
| v4.36.0 | 1.02 | 0.91 | 0.99 | 0.98 | 0.86 | 0.87 | 0.97 | 0.98 | 0.98 | 0.94 | 0.97 | 0.99 | 1.01 | 0.959 | 0.972 |
| v4.37.0-rc1 | 0.98 | 0.66 | 0.87 | 0.94 | 1.17 | 0.85 | 0.92 | 0.83 | 0.71 | 0.79 | 0.76 | 0.93 | 0.86 | 0.858 | 0.899 |
| v4.37.0-rc2 | 0.98 | 0.67 | 0.87 | 0.92 | 1.17 | 0.85 | 0.91 | 0.82 | 0.72 | 0.78 | 0.74 | 0.92 | 0.84 | 0.852 | 0.888 |
| nightly-2026-12-07 | 1.02 | 0.70 | 0.89 | 0.69 | 1.17 | 0.85 | 0.91 | 0.84 | 0.74 | 0.79 | 0.76 | 0.91 | 0.84 | 0.845 | 0.872 |
| grh-perf | 0.91 | 0.91 | 0.94 | 1.00 | 0.99 | 0.85 | 1.01 | 0.92 | 0.97 | 1.00 | 0.99 | 1.00 | 0.88 | 0.951 | 0.964 |

✗1: `core/Grind.lean:465:19: error: 'grind' failed`  
✗2: `killed by signal 6: libc++abi: terminating due to uncaught exception of type lean::throwable: deep recursion was detected at 'interpreter' (potential solution: increase stack space in your system)`  
✗3: `core/StructuralMatch.lean:141:62: error: (deterministic) timeout at 'whnf', maximum number of heartbeats (200000) has been reached`  
✗4: `timed out after 300 s`  
✗5: `killed by signal 6: libc++abi: terminating due to uncaught exception of type lean::throwable: deep recursion was detected at 'interpreter' (potential solution: increase elaboration stack size using the 'lean --tstack' flag). This flag can be set in the 'weakLeanArgs' field of the Lake configuration. Further details are available in the Lean reference manual at https://lean-lang.org/doc/reference/4.29.0/find/?domain=Verso.Genre.Manual.section&name=lake-config-toml`  
✗6: `killed by signal 6: libc++abi: terminating due to uncaught exception of type lean::throwable: deep recursion was detected at 'interpreter' (potential solution: increase elaboration stack size using the 'lean --tstack' flag). This flag can be set in the 'weakLeanArgs' field of the Lake configuration. Further details are available in the Lean reference manual at https://lean-lang.org/doc/reference/4.29.1/find/?domain=Verso.Genre.Manual.section&name=lake-config-toml`  

- **Fastest and slowest.** Over the 10 programs that run on every version, the nightly of Dec 7
  2026 is the fastest (0.872 of v4.35.0's time), then v4.37.0-rc2 (0.888) and rc1 (0.899);
  v4.24.0 and v4.24.1 are the slowest, at twice v4.35.0's time (2.005 and 2.004).
- **Each minor release is at least as fast as the one before**, by geometric mean: 2.00 (v4.24), 1.76
  (v4.25), 1.70 (v4.26), 1.65 (v4.27), 1.52 (v4.28), 1.35 (v4.29), 1.32 (v4.30), 1.25 (v4.31,
  v4.32), 1.21 (v4.33), 1.16 (v4.34), 1.00 (v4.35), 0.97 (v4.36), 0.89 (v4.37.0-rc2). The largest
  step is v4.34.1 to v4.35.0 (15% less time), from `core/bv-decide` (×0.62), `core/decide`
  (×0.71) and `core/simp` (×0.84). Patch releases move no program by more than 5%
  (`core/decide` on v4.34.1, ×1.05), within the noise of separate runs.
- **Largest improvements**: `core/deriving` from v4.24.1 to v4.25.0 (×0.29; v4.24 takes 6.5 times
  v4.35.0's time), `core/structural` from v4.27.0 to v4.28.0 (×0.34; before v4.27.0 it
  fails), `core/bv-decide` and `core/decide` in v4.35.0 (above), `core/decide` again in the
  nightly (0.69 of v4.35.0, after 0.92 in rc2), `core/grind` in v4.37.0-rc1 (×0.72),
  `core/parser-macro` in v4.37.0-rc1 (×0.78) and `core/wf-recursion` in v4.31.0 (×0.80).
- **Regressions**: one large one, `core/bv-decide` in v4.37.0-rc1 (×1.36 against v4.36.0, still
  1.17 of v4.35.0 in rc2 and the nightly); and `core/grind` in v4.26.0 (×1.09). No other step
  between consecutive versions costs more than 5%. The `core/bv-decide` step is the CaDiCaL
  2.1.2 → 3.0.1 upgrade ([lean4#7942](https://github.com/leanprover/lean4/pull/7942)): across
  the nightlies it appears between nightly-2026-10-21 (15.1 s) and nightly-2026-10-22 (21.3 s),
  and swapping only the bundled `bin/cadical` binary moves the whole difference both ways
  (nightly-2026-10-21 with CaDiCaL 3.0.1: 21.2 s; nightly-2026-10-22 with CaDiCaL 2.1.2: 15.1 s).
  The PR describes the upgrade as mixed on Lean's checked-in benchmarks, which this program is
  built from, and a net gain on SMT-LIB, so it is a known trade-off rather than an accident
  (runs in `results/bv-decide-cadical/`).
- **Failures**: `core/grind` fails on v4.24.x (`grind` cannot close a goal); `core/structural`
  runs out of heartbeats on v4.24.0 to v4.25.2 and takes more than 300 s on v4.26.0;
  `core/interpreter` crashes on v4.24.0 to v4.29.1 (below).
- **grh-perf** takes 0.964 of v4.35.0's time over the 10 programs, and less than 0.92 on
  `core/interpreter` (0.85), `core/lake-parallel` (0.88), `core/simp` and `core/grind` (0.91);
  the sections above compare it with v4.35.0 on all 20 programs.

Per program, over the releases, release candidates and the nightly in order (grh-perf left out):
the fastest and slowest version relative to v4.35.0, and the largest change from one version to
the next:

| program | fastest | slowest | largest slowdown between consecutive rows | largest speedup between consecutive rows |
|---|---|---|---|---|
| simp | v4.37.0-rc2 (0.98) | v4.24.1 (1.78) | v4.37.0-rc2 → nightly-2026-12-07 (×1.04) | v4.34.1 → v4.35.0 (×0.84) |
| grind | v4.37.0-rc1 (0.66) | v4.26.0 (1.47) | v4.25.2 → v4.26.0 (×1.09) | v4.36.0 → v4.37.0-rc1 (×0.72) |
| omega | v4.37.0-rc2 (0.87) | v4.25.0 (1.45) | v4.29.0 → v4.29.1 (×1.03) | v4.36.0 → v4.37.0-rc1 (×0.88) |
| decide | nightly-2026-12-07 (0.69) | v4.24.1 (2.39) | v4.34.0 → v4.34.1 (×1.05) | v4.34.1 → v4.35.0 (×0.71) |
| bv-decide | v4.36.0 (0.86) | v4.28.1 (1.67) | v4.36.0 → v4.37.0-rc1 (×1.36) | v4.34.1 → v4.35.0 (×0.62) |
| interpreter | v4.37.0-rc2 (0.85) | v4.31.0 (1.02) | v4.30.0 → v4.31.0 (×1.02) | v4.35.0 → v4.36.0 (×0.87) |
| codegen | nightly-2026-12-07 (0.91) | v4.25.1 (1.92) | v4.33.0 → v4.33.1 (×1.03) | v4.27.0 → v4.28.0 (×0.86) |
| wf-recursion | v4.37.0-rc2 (0.82) | v4.24.0 (1.93) | v4.32.1 → v4.32.2 (×1.04) | v4.30.0 → v4.31.0 (×0.80) |
| structural | v4.37.0-rc1 (0.71) | v4.27.0 (3.61) | v4.37.0-rc2 → nightly-2026-12-07 (×1.03) | v4.27.0 → v4.28.0 (×0.34) |
| deriving | v4.37.0-rc2 (0.78) | v4.24.1 (6.50) | v4.28.0 → v4.28.1 (×1.02) | v4.24.1 → v4.25.0 (×0.29) |
| parser-macro | v4.37.0-rc2 (0.74) | v4.25.2 (1.65) | v4.24.1 → v4.25.0 (×1.03) | v4.36.0 → v4.37.0-rc1 (×0.78) |
| structures | nightly-2026-12-07 (0.91) | v4.25.0 (1.90) | v4.28.0 → v4.28.1 (×1.01) | v4.28.1 → v4.29.0 (×0.83) |
| lake-parallel | v4.37.0-rc2 (0.84) | v4.24.0 (1.59) | v4.34.0 → v4.34.1 (×1.03) | v4.28.1 → v4.29.0 (×0.81) |

[`results/versions/`](results/versions/) holds one result file per toolchain, and
[`results/versions-parts/`](results/versions-parts/) the files of each machine they were merged
from.

### `core/interpreter` before v4.30.0

`core/interpreter` fails on every version from v4.24.0 to v4.29.1: its `#eval` runs out of the
stack of the thread that evaluates it ("deep recursion was detected at 'interpreter'"). With a
1 GiB thread stack, `lean --tstack=1048576` (`lean-bench run --lean-arg=--tstack=1048576`), it
passes on all of them, so it is a stack-depth limit; raising the main thread's stack instead
(`ulimit -s unlimited`) does not help. From v4.30.0 on, the default stack is enough. Timed with
that flag on machine A, interleaved with v4.35.0 run with the same flag
([`results/versions-tstack1g/`](results/versions-tstack1g/)):

| `core/interpreter` with `--tstack=1048576` | relative to v4.35.0 with the same flag |
|---|--:|
| v4.35.0 | 19.53 s |
| v4.24.0 | 1.16 |
| v4.24.1 | 1.15 |
| v4.25.0 | 1.15 |
| v4.25.1 | 1.15 |
| v4.25.2 | 1.15 |
| v4.26.0 | 0.95 |
| v4.27.0 | 0.94 |
| v4.28.0 | 0.95 |
| v4.28.1 | 0.96 |
| v4.29.0 | 0.98 |
| v4.29.1 | 0.94 |
| v4.30.0 | 0.98 |

(With the flag, v4.30.0 took 19.22 s and v4.35.0 19.53 s, against 19.38 s and 19.34 s without it
in the main table: the flag itself changes the time by about 1%.)

### Mathlib programs: v4.35.0 against v4.36.0

`mathlib/` builds against Mathlib `56a0058`, the one tagged for v4.35.0. For v4.36.0,
[`mathlib-v4.36.0/`](mathlib-v4.36.0/) is a copy of it on Mathlib
[`fc4f59e`](https://github.com/leanprover-community/mathlib4/commit/fc4f59e577feb1a4956671bc04ac18aaaf8cd842),
the commit tagged for v4.36.0, with the source changes that Mathlib needs. Between these two
commits Mathlib turned `Set α` from `α → Prop` into a structure, turned `Polynomial R` from a
structure into an `abbrev` for `AddMonoidAlgebra R ℕ`, and changed `WittVector.mk`,
`Polynomial.Splits`, `HenselianRing.jac` and the visibility of several lemmas. **The step from
v4.35.0 to v4.36.0 therefore mixes Lean and Mathlib changes**: every `mathlib/…` program runs
against a different Mathlib on each side.

Changes in `mathlib-v4.36.0/` against `mathlib/`, all one-line unless noted (`grh/` is short for
`grh/Lib/`):

- `lean-toolchain`: `leanprover/lean4:v4.36.0`; `lakefile.toml`: Mathlib at `fc4f59e`, and the
  vendored library limited to the closure that builds (below); `lake-manifest.json`: regenerated
  by `lake update`.
- Used by the comparison (the closure of `mathlib/typeclass-grh`):
  - `grh/General/LinearAlgebra/Base.lean:117`: `one_apply` → `Matrix.one_apply` (now protected).
  - `grh/General/NumberTheory/ClassNumberBound.lean:15`: the goal mentions `Nat.card` of a
    quotient, which `Ideal.absNorm` no longer unifies with, so the bound goes through
    `(absNorm_eq_natCard _).symm.trans_le (…)` (two lines).
  - `bench/grh/StickelbergerInteger.lean` (the timed file of `mathlib/typeclass-grh`):
    `solve_by_elim [nsmul_mem, smul_bernoulli_mem_lifts]` in `smul_bernoulli_mem_lifts` runs out
    of its 4M heartbeats (see the timeouts below), so it is replaced by an explicit term,
    `exact nsmul_mem (nsmul_mem (smul_bernoulli_mem_lifts _) _) _`, followed by the original
    `gcongr <;> lia` (two lines).
- Started for `mathlib/kernel-grh` and `mathlib/linter-grh`; each change fixes the error it is
  for, but both closures still fail to build, so these two programs are not compared:
  - `Set` is a structure: `grh/General/LinearAlgebra/CommonEigenvectors.lean:90` and
    `grh/ClassField/Places/ProfiniteGalois.lean:48` pass `setOf P` instead of the predicate `P`;
    `grh/General/Geometry/OpenSubfunctors.lean:104` and `grh/General/Geometry/EtaleCharts.lean:31`
    pass `fun K x ↦ x ∈ V K` instead of the subfunctor `V`; `grh/PadicHodge/PeriodRings/BdR.lean:54`
    wraps a proof in `Set.mem_setOf.2`; `grh/PadicHodge/PeriodRings/Ainf.lean:18`
    uses `Cardinal.mk_subtype_le` instead of `mk_set_le`.
  - `WittVector.mk` takes `p` explicitly and `FiniteField.X_pow_card_sub_X_ne_zero` became
    `Polynomial.X_pow_sub_X_ne_zero`: `grh/PadicHodge/PeriodRings/ThetaKernel.lean:104,106,224`
    and `grh/PadicHodge/PeriodRings/BdR.lean:56`.
  - `HenselianRing.jac` now bounds by `Ring.jacobson`: `grh/General/Algebra/AdicRingHomExt.lean:119`
    uses `Ring.mem_jacobson_iff` instead of `mem_jacobson_bot`.
  - Names now protected or ambiguous: `Matrix.mul_apply` (`grh/General/Groups/ValuationPair.lean:154`),
    `Polynomial.ext_iff` (`grh/PadicHodge/PeriodRings/AmaxStructure.lean:294`), `Ideal.Quotient.mk`
    and `IsScalarTower.algebraMap_apply` (`grh/Cohomology/ProperBaseChange/KummerLine.lean:86,99`);
    `Polynomial.IsRoot.map` takes the ring homomorphism explicitly (`KummerLine.lean:83`).
  - Changed simp or grind behaviour: `grh/General/Measure/SubgroupIntegral.lean:62` adds
    `Set.univ_inter` to a `simp`; `grh/General/Geometry/ReducedClosure.lean:101` runs
    `intros <;> simp_all` before `grind`; `grh/General/Geometry/OpenSubfunctors.lean:133` introduces
    the field hypothesis and adds `map_eq_bot_iff_le_ker` to a `simp_all` (two lines).
  - Still failing: in the `kernel-grh` closure (71 files), `KummerLine.lean:155` (`grind` fails)
    and `ValuativeDensity.lean:185,187`; in the `linter-grh` closure (107 files),
    `AdeleTopology.lean:38,41,67,70`, `CircleMean.lean:35` and the two timeouts below. The files
    that import them were not compiled, so more of them may need changes.

[`mathlib-v4.35.0-ported/`](mathlib-v4.35.0-ported/) holds the same port on Mathlib `56a0058`
for v4.35.0, so that v4.35.0 and v4.36.0 can be compared on identical source: every change above
that is part of a program that builds on v4.36.0 and compiles on v4.35.0. That is the change of
`Base.lean` and the one of `bench/grh/StickelbergerInteger.lean`; the change of
`ClassNumberBound.lean` does not compile on Mathlib `56a0058` (it has no `Ideal.absNorm_eq_natCard`)
and is left out, which changes no timed file. `mathlib/startup`, `mathlib/aesop` and
`mathlib/tactics` need no change, so for them `mathlib/` is the identical source.

As in `mathlib/`, these programs are ordinary files, not modules; after Mathlib #45063 that costs
them time by design, so the module versions further below are the comparison to use. All on
machine D, three runs per program and toolchain, interleaved, fastest run reported; the last
column compares v4.36.0 with v4.35.0 on identical source (`mathlib-v4.35.0-ported/` for
`mathlib/typeclass-grh`, `mathlib/` for the programs that need no change):

| program | v4.35.0, `mathlib/` | v4.35.0, `mathlib-v4.35.0-ported/` | v4.36.0, `mathlib-v4.36.0/` | v4.36.0 / v4.35.0, identical source |
|---|--:|--:|--:|--:|
| `mathlib/startup` | 4.14 s | (same source) | 3.48 s | 0.84 |
| `mathlib/typeclass-grh` | 61.76 s | 60.75 s | 54.86 s | 0.90 |
| `mathlib/kernel-grh` | 27.77 s | – | ✗ not ported | – |
| `mathlib/linter-grh` | 97.33 s | – | ✗ not ported | – |
| `mathlib/aesop` | 16.55 s | (same source) | 19.73 s | 1.19 |
| `mathlib/tactics` | 11.17 s | (same source) | 10.51 s | 0.94 |
| geometric mean of the 4 compared programs | | | | 0.96 |

- `mathlib/typeclass-grh` with the port's explicit term instead of `solve_by_elim` takes 1.6% less
  time on v4.35.0 (60.75 s against 61.76 s); with the original source on v4.35.0 the v4.36.0
  ratio would read 0.89.
- The rows come from two runs: [`results/mathlib-versions/run1/`](results/mathlib-versions/run1/)
  (all six programs, `mathlib/` against `mathlib-v4.36.0/`) and
  [`results/mathlib-versions/run3/`](results/mathlib-versions/run3/) (`mathlib/typeclass-grh` with
  the three projects). In [`run2/`](results/mathlib-versions/run2/), the same as `run3` but with
  another process running on the machine during its first two rounds, v4.35.0 took 61.19 s, the
  ported source 59.85 s and v4.36.0 56.76 s (0.95); in `run1`, v4.36.0 took 54.82 s on the same
  file: `mathlib/typeclass-grh` on v4.36.0 varies by up to 3.5% between runs on this machine.

#### Declarations that run out of heartbeats on v4.36.0

Three declarations need far more work on v4.36.0 than on v4.35.0. The heartbeats below were
counted with Mathlib's `#count_heartbeats in`, which lifts the limit (unit: 1000 heartbeats, as in
`maxHeartbeats`; the limit of these files is 4,000,000); "where the time goes" is the top of what
`set_option diagnostics true` reports for the first 200,000 on v4.36.0.

| declaration | v4.35.0 | v4.36.0 | where the time goes on v4.36.0 |
|---|--:|--:|---|
| `smul_bernoulli_mem_lifts` in `bench/grh/StickelbergerInteger.lean`, original proof (`solve_by_elim`) | 15,813 | not finished after 40 min | unfolding `Polynomial.bernoulli` (20,206 times) and the `Finset.sum` over `List.range` that defines it |
| the same, with the explicit term of the port | 6,648 | 6,110 | |
| `integral_idem_mul_eq_zero` in `grh/DiscreteSeries/CuspKernel/CircleMean.lean` | 157,313 | 5,698,478, and two errors in its proof | unfolding `DFunLike.coe` through `ContinuousLinearMap.toLinearMap` and `BoundedContinuousFunction.toContinuousMap` |
| `roots_map_conjugate` in `grh/General/NumberTheory/Embeddings.lean` | 872 | not finished after 40 min | unfolding `Polynomial.map`, `Polynomial.eval₂`, `AddMonoidAlgebra.coeff` and `RingHom.toMonoidHom` |

On v4.36.0, `solve_by_elim` in `smul_bernoulli_mem_lifts` also applies `nsmul_mem` to
`?y • Polynomial.bernoulli ↑c` (`trace.Meta.Tactic.solveByElim`) and then tries the lemma itself
on what is left, which needs `((?n + 1)! * N ^ ?n) • Polynomial.bernoulli ?n` to unify with
`Polynomial.bernoulli ↑c`; rejecting that unfolds the sum that defines `Polynomial.bernoulli` and
does not finish. `roots_map_conjugate` is a one-line term (`(P.map_map ..).rec (…)`) whose
elaboration unfolds `Polynomial.map` the same way.

Mathlib `56a0058` with Lean v4.36.0 cannot be built to separate the two: its Batteries does not
compile with v4.36.0 (missing match cases in `Batteries.Lean.Meta.DiscrTree`, `BitVec.toNat_pow`
now in core, `Batteries.Data.String.Lemmas`), nor does Mathlib's `DocString` linter. Instead, the
Mathlib cache has every commit of Mathlib's master branch, so the same files (the declarations'
files with `#count_heartbeats in` in front of them, and their imports, built against each commit)
were timed between the two tags. Each row named "the parent of" differs from the row below it
by exactly that one commit:

| Mathlib commit | Lean | the commit | `smul_bernoulli_mem_lifts` (`solve_by_elim`) | the same, explicit term | `roots_map_conjugate` | `integral_idem_mul_eq_zero` |
|---|---|---|--:|--:|--:|--:|
| [`56a0058`](https://github.com/leanprover-community/mathlib4/commit/56a005855ea17e0b0958f73ec801ae140b0a1679) | v4.35.0 | tagged for v4.35.0 | 15,813 | 6,648 | 872 | 157,313 |
| [`10f994e`](https://github.com/leanprover-community/mathlib4/commit/10f994e919838c3cc14b37a58c9aa31f0c35ef73) | v4.35.0 | the parent of `ba9c63d` | 15,813 | 6,648 | 872 | 157,314 |
| [`ba9c63d`](https://github.com/leanprover-community/mathlib4/commit/ba9c63d0fefca8bc3961f7f6e7a30ec6988a4338) | v4.35.0 | makes `Set` a structure (#41506) | 11,458 | 6,652 | 871 | 162,114 |
| [`1e75e9d`](https://github.com/leanprover-community/mathlib4/commit/1e75e9dd53d483fa01eff9ac7d4ea0472ce9d1fa) | v4.35.0 | the parent of `625d891` | 11,458 | 6,652 | 871 | 162,128 |
| [`625d891`](https://github.com/leanprover-community/mathlib4/commit/625d8914199bc567cca9b91f90e8e5afafa5ae51) | v4.36.0-rc1 | moves to v4.36.0-rc1 (#44879) | 11,142 | 6,341 | 865 | 153,062 |
| [`88126f7`](https://github.com/leanprover-community/mathlib4/commit/88126f75a3ddb644aad4808bd1381ee4e3242c62) | v4.36.0-rc2 | the parent of `3aae103` | 11,142 | 6,341 | 865 | 134,679 † |
| [`3aae103`](https://github.com/leanprover-community/mathlib4/commit/3aae103a67408fe3a11c1ac7950740a41a3cc5b1) | v4.36.0-rc2 | replaces `irreducible_def` with `no_expose` (#45063) | not finished after 10 min | 6,356 | not finished after 10 min | 5,699,776 † |
| [`1b1ccf4`](https://github.com/leanprover-community/mathlib4/commit/1b1ccf4b088b32fa3f23f2de1127433254a81e1e) | v4.36.0-rc2 | the parent of `dd67281` | not finished after 20 min | 6,350 | not finished after 20 min | |
| [`dd67281`](https://github.com/leanprover-community/mathlib4/commit/dd67281f3bb9c5f3fe04baf036790ebc4da52314) | v4.36.0-rc2 | makes `Polynomial` an `abbrev` (#41981) | not finished after 20 min | 6,121 | not finished after 20 min | |
| [`fc4f59e`](https://github.com/leanprover-community/mathlib4/commit/fc4f59e577feb1a4956671bc04ac18aaaf8cd842) | v4.36.0 | tagged for v4.36.0 | not finished after 40 min | 6,110 | not finished after 40 min | 5,698,478 † |

† Two errors in the proof (lines 142 and 144 of `CircleMean.lean`), from `88126f7` on.

All three slowdowns appear with Mathlib commit `3aae103`, "replace `irreducible_def` with
`no_expose`", while Lean stays at v4.36.0-rc2: a Mathlib change, not a Lean one. That commit
touches the definitions in `Mathlib/Algebra/Polynomial/Basic.lean` and
`Mathlib/Algebra/Polynomial/Eval/Defs.lean`, among 141 files: definitions that
`irreducible_def` kept opaque can now be unfolded during unification. Neither the move to
v4.36.0-rc1 nor the two refactors named above change these declarations much. Up to `625d891`
the files are the original ones of `mathlib/`; from `88126f7` on, the imports are those of
`mathlib-v4.36.0/`, which these declarations do not depend on.

The three declarations, as files that print their heartbeats, are in [`repro/`](repro/), with how
to build them against a given Mathlib commit.
#### Modules: the slowdowns are by design

Lean's module system explains the three slowdowns. In a module file, a `@[no_expose] def` of
Mathlib has no visible value; in a file that is not a module, such as every file of this
benchmark, it is an ordinary definition that unification unfolds at default transparency, so the
failing unifications above now unfold through definitions that `irreducible_def` used to seal.
This is intended: the description of
[#45063](https://github.com/leanprover-community/mathlib4/pull/45063) says "Since mathlib now
enforces downstream users to use the `module` system, we don't need to worry about downstream users
that don't see the effects of `no_expose`", and
[#46365](https://github.com/leanprover-community/mathlib4/pull/46365) deprecates `irreducible_def`
for `@[no_expose] def`, "which requires use of the module system". The same PR was traced the
same way before, in
[riemann-hypothesis#6397](https://github.com/leanprover-community/riemann-hypothesis/issues/6397)
(Nov 26 2026), for the Lean 4.37 bump of that project.

Compiled as modules (`module`, `public import`, `@[expose] public section` in the files of
[`repro/`](repro/) and in the 8 files of `grh/` they import), the three declarations take as long
at `3aae103` as at its parent (Lean v4.36.0-rc2 on both sides):

| declaration | not a module: `88126f7` → `3aae103` | module: `88126f7` → `3aae103` |
|---|--:|--:|
| `smul_bernoulli_mem_lifts` (`solve_by_elim`) | 11,142 → not finished after 10 min | 9,683 → 9,683 |
| the same, explicit term | 6,341 → 6,356 | 6,050 → 6,050 |
| `roots_map_conjugate` | 865 → not finished after 10 min | 872 → 871 |
| `integral_idem_mul_eq_zero` | 134,667 → 5,699,641 | 129,345 → 129,277 |

As modules, two of the imported files need a change, the same at both commits: `ZpowSum.lean`
uses `rootDiscr_def` where it unfolded Mathlib's `rootDiscr` (2 lines), and
`OstrowskiTaussky.lean:83` has `integral_eq` instead of `integral` in a `simp` set (at `3aae103`,
`integral` is `@[no_expose]`, which a module may not unfold). The module versions also lose the
`tauto` failure that `3aae103` causes in `CircleMean.lean`.

So programs on Mathlib after #45063 should be modules. [`mathlib-v4.35.0-module/`](mathlib-v4.35.0-module/)
and [`mathlib-v4.36.0-module/`](mathlib-v4.36.0-module/) are `mathlib/` and `mathlib-v4.36.0/`
with `mathlib/startup`, `mathlib/typeclass-grh`, `mathlib/aesop`, `mathlib/tactics` and the 6
files `mathlib/typeclass-grh` imports from `grh/` made modules (plus the `OstrowskiTaussky.lean`
change above). `bench/grh/StickelbergerInteger.lean` keeps its original `solve_by_elim` there: as
a module it builds on both versions, so the timed files are identical on both sides. Machine D,
three runs each, interleaved:

| program | v4.35.0, `mathlib-v4.35.0-module/` | v4.36.0, `mathlib-v4.36.0-module/` | v4.36.0 / v4.35.0 |
|---|--:|--:|--:|
| `mathlib/startup` | 3.44 s | 2.86 s | 0.83 |
| `mathlib/typeclass-grh` | 61.50 s | 53.79 s | 0.87 |
| `mathlib/aesop` | 15.32 s | 14.10 s | 0.92 |
| `mathlib/tactics` | 10.53 s | 9.76 s | 0.93 |
| geometric mean | | | 0.89 |

([`results/mathlib-versions/run4/`](results/mathlib-versions/run4/).) **These module rows are the
ones to compare v4.36.0 with v4.35.0 by**: as modules, every program is faster on v4.36.0, by 11%
in geometric mean. `mathlib/aesop` in particular takes 8% less time on v4.36.0 as a module, where
the non-module file above took 19% more. The modules are also faster than the non-module files on
v4.35.0 (`mathlib/startup` 3.44 s against 4.14 s, `mathlib/aesop` 15.32 s against 16.55 s): they
load less of what they import (3.6 to 3.9 GiB resident on v4.35.0, against 6.6 to 6.9 GiB).
<!-- versions:end -->

## Adding a toolchain

`--toolchain` takes an elan toolchain name (`leanprover/lean4:v4.35.0`, or just `v4.35.0`;
installed with elan if needed) or the path of a toolchain directory, i.e. any directory with
`bin/lean` and `bin/lake`, such as a Lean build tree's `build/release/stage1`. The runner puts
that `bin/` first on `PATH`, clears `LEAN_PATH`, `LEAN_SYSROOT` and related variables, and
invokes `lean` and `lake` from it directly, so the `lean-toolchain` files are not consulted.

The Mathlib programs need Mathlib built by the toolchain under test, because `.olean` files are
only valid for the Lean build that wrote them (Lean and Lake check its githash). There are three
ways to get it:

- `--mathlib-cache auto` (the default) downloads Mathlib's prebuilt oleans with `lake exe cache
  get`. They exist for the githashes of Lean releases, so this works for releases and for forks
  built with their checkout at a release commit (which keeps the release's githash), as long as
  the toolchain can build Mathlib's cache tool; setup stops with an error otherwise.
- `--mathlib-from <toolchain>` copies Mathlib (and its dependencies), built or downloaded for
  another toolchain with the same githash, into the toolchain's own work directory. Use it for a
  fork built at a release commit that cannot link executables on this machine.
- `--mathlib-cache never` builds Mathlib from source with the toolchain under test, which takes
  much longer than the suite itself; this is the only option for a toolchain with a new githash.

In every case the vendored grh library is built by the toolchain under test. The toolchain must
be able to build Mathlib at the pinned commit, so the Mathlib programs are for toolchains close to
v4.35.0; the core programs also run unchanged on v4.34.0.

A custom toolchain can also be registered with elan
(`elan toolchain link my-fork /path/to/toolchain`) and passed by name (`--toolchain my-fork`).

To add a toolchain to the committed results, run the whole suite with `--runs 3` on a quiet
machine and commit the JSON file under `results/`.

## Adding a program

Add the file under `core/` (or a Lake project directory), or under `mathlib/bench/`, and an entry
in [`bench.toml`](bench.toml) with its `kind`, `category`, `source` and `description`, and
`expect` if it prints results that should be checked. A program should run for 5–60 seconds,
be deterministic, and stress mostly one thing. Modules a Mathlib program imports from the
repository go under `mathlib/grh/` (or another library declared in `mathlib/lakefile.toml`),
where setup builds them.

## Hardware

Measured on an AMD EPYC (Genoa) virtual machine (KVM) with 40 vCPUs (one thread per core, L2 1 MiB
per core, L3 32 MiB) and 98 GiB of memory, running CentOS Stream 9 with Linux 6.16, on btrfs.
It is a shared development machine, so each program was run three times and the fastest run is
reported; the slowest of the three runs of a program was at most 7% slower than the fastest (at
most 4% for all programs but one). A full run of the suite (one run of each program) takes about
7 minutes on it, after a setup of about 7 minutes for a new toolchain (downloading Mathlib's
oleans, building the vendored library).

The "Lean versions" section used four machines of this type, A to D; A is the machine of the
other sections.

<!-- kernels:begin -->
## Kernel checkers: every independent Lean kernel on the benchmark exports

Lean's own kernel is one of many implementations of Lean's type checker. The
[Lean Kernel Arena](https://arena.lean-lang.org) lists 37 checkers, written in Rust, Lean, C++,
Haskell, C#, Java, Fortran, COBOL, Common Lisp, x86 assembly, Solidity, RPython, Aver, Vow and
plain TeX. This section runs all of them on exports of the 20 programs of the suite, together
with four more: OxiLean's `oxilean-verify`, and three that ship with Lean v4.35.0 (the hardened
build of the official kernel, `leanchecker-paranoid`, and `lake check` with and without
`--paranoid`). Measured on 7 December 2026.

**What is measured: kernel re-checking only.** Each program was compiled once with Lean
v4.35.0 and exported with the toolchain's `leanexport` (the NDJSON format 3.1.0 of
[lean4export](https://github.com/leanprover/lean4export)). A checker reads that file and type
checks every declaration in it. Elaboration, tactics, compilation and Lake are not measured, so
these numbers say nothing about the other categories of the suite: a program that is heavy for
the elaborator can be light for the kernel, and the other way around.

### The exports

| Program | Roots | Declarations | Export (MB) | SHA-256 | Official instructions (G) | Official wall M1 (s) | Official wall M2 (s) | Official wall M3 (s) | Official wall M4 (s) |
|---|--:|--:|--:|---|--:|--:|--:|--:|--:|
| core/simp | 89 | 1819 | 57.6 | `8139f11000af…` | 28.4 | 4.53 | 4.81 | 4.57 | 4.81 |
| core/grind | 387 | 5163 | 26.5 | `cc27af0b9bb5…` | 28.5 | 4.38 | 4.44 | 4.37 | 4.24 |
| core/omega | 53 | 1647 | 15.9 | `cedd6231a5ef…` | 21.7 | 3.18 | 3.28 | 3.19 | 3.45 |
| core/decide | 22 | 353 | 0.8 | `7461afcf6f9e…` | 71.6 | 14.3 | 14.6 | 14.4 | 14.7 |
| core/bv-decide | 18 | 8991 | 179.6 | `a3e2b3b16bd8…` | 123 | 18.3 | 18.6 | 18.2 | 18.5 |
| core/interpreter | 206 | 1828 | 5.6 | `85c871d64dce…` | 3.99 | 0.51 | 0.55 | 0.53 | 0.52 |
| core/compiled | 208 | 4346 | 24.7 | `73952ff96b7c…` | 30.3 | 4.44 | 4.48 | 4.61 | 4.45 |
| core/codegen | 217 | 3804 | 19.5 | `978296e2a19b…` | 21.9 | 3.18 | 3.27 | 3.25 | 3.27 |
| core/wf-recursion | 3253 | 8636 | 55.9 | `78642ee3d0f8…` | 68.9 | 10.1 | 10.6 | 10.2 | 10.0 |
| core/structural | 377 | 5595 | 42.6 | `a794a0e2030c…` | 53.3 | 8.09 | 8.13 | 7.96 | 8.43 |
| core/deriving | 2372 | 8405 | 67.5 | `4cf9afbc7518…` | 77.1 | 11.3 | 11.4 | 11.1 | 11.2 |
| core/parser-macro | 2047 | 2534 | 8.1 | `3273b4b3a8ee…` | 4.31 | 0.47 | 0.47 | 0.47 | 0.47 |
| core/structures | 512 | 1200 | 3.0 | `3cc42ee62605…` | 2.38 | 0.30 | 0.31 | 0.30 | 0.31 |
| core/lake-parallel | 6364 | 12992 | 33.0 | `a3807e46476a…` | 470 | 101 | 110 | 106 | 109 |
| mathlib/startup | 9 | 13121 | 56.6 | `270f6c58cfe4…` | 49.8 | 7.29 | 7.00 | 7.25 | 7.13 |
| mathlib/typeclass-grh | 7 | 67310 | 492.6 | `344268eb0ab6…` | 562 | 93.5 | 96.7 | 94.8 | 93.9 |
| mathlib/kernel-grh | 4 | 84133 | 787.4 | `d930ec2b27f3…` | 1677 | 356 | 344 | 354 | 346 |
| mathlib/linter-grh | 6 | 72718 | 603.6 | `ae7f5e8008e4…` | 822 | 148 | 151 | 156 | 149 |
| mathlib/aesop | 49 | 16013 | 71.3 | `35e11a4c2940…` | 61.2 | 8.75 | 8.80 | 8.76 | 8.62 |
| mathlib/tactics | 45 | 13511 | 88.9 | `1ab929bce314…` | 69.2 | 10.1 | 10.2 | 10.4 | 10.6 |
| **total** | | **334119** | **2641** | | **4247** | **808** | **813** | **821** | **808** |

*Official instructions* are those of the official checker (Lean v4.35.0's `leanchecker`) on
M1; on the four machines they agree within 0.5% for every program. Its wall time is given on
every machine, since each machine's own run is the reference for the checkers that ran there.

How the exports are made (`lean-bench kernels export`, in [`runner/src/kernels.rs`](runner/src/kernels.rs)):

- Each program is compiled with `lean -o`: the Mathlib programs with the `LEAN_PATH` of the
  pinned Mathlib project, `core/compiled` and `core/lake-parallel` with `lake build` (all their
  modules are exported together). The constants of the program's own modules are listed from
  their `.olean` files, and `leanexport <modules> -- <constants>` exports those *roots* and
  their dependency closure. A core program brings in only the part of `Init`, `Std` and `Lean`
  it uses, and a Mathlib program only the part of Mathlib it uses.
- Constants with internal names (`_unsafe_rec`, `_sunfold`, macro implementations, …) are not
  roots, as `leanexport` does by default for whole modules; they are in the export when a root
  uses them.
- An `example` is not a constant, so its proof would not be exported. Each `example` is renamed
  to `theorem lean_bench_example_<line>` (`noncomputable def` when it has no type) before
  compiling, which keeps every proof the program checks.
- `mathlib/kernel-grh` re-checks four theorems of grh with `Kernel.Environment.addDecl`. Its
  export is those four theorems and their closure.
- The exports are 2.6 GB, so they are not committed. [`kernels/exports.json`](kernels/exports.json)
  lists their roots, declarations by kind, axioms, sizes and SHA-256, and
  [`kernels/arena-tests/`](kernels/arena-tests) holds the arena test definitions made from them.

### How the checkers ran

Each checker was built from its definition in the arena's `checkers/` directory at
[`9921794`](https://github.com/leanprover/lean-kernel-arena/commit/992179410db7959a6fa98dc5eb4c3a9af21a8184),
at the revision pinned there. Every one of them built. The four additions are defined in
[`kernels/checkers/`](kernels/checkers). The exports were added to the arena as a test group
`lean-bench/` (`lean-bench kernels arena-tests`), with the expected outcome *accept*, and run with
the arena's own harness (`lka.py run`). The harness records the exit status: 0 accepted,
1 rejected, 2 declined (the checker says it cannot handle the input), anything else an error,
and a run killed at its timeout is a timeout. It measures wall time, CPU time and retired
instructions with `perf stat`, over all threads and child processes, and the peak RSS with GNU
time.

Each checker ran once on each export, with the number of threads it declares to the arena, on
one of four identical machines (of the type described under [Hardware](#hardware)), one run at
a time per machine. The official checker ran on all four, and each machine's run of it is the
reference for the checkers that ran there:

| Machine | CPU | Cores | Memory (GiB) | OS | Linux | Checkers run there |
|---|---|--:|--:|---|---|---|
| M1 | AMD EPYC-Genoa Processor | 40 | 98.1 | CentOS Stream 9 | 6.16.1 | alien, canonical-min, kefir, lake-check-paranoid, logos-kernel, mathgraph, nano-lean, nanoclo, pestka, rpylean, vow-lean-kernel (and official) |
| M2 | AMD EPYC-Genoa Processor | 40 | 98.1 | CentOS Stream 9 | 6.16.1 | con-ron, eink0rn, gruszka, kiota, lake-check, lean4cobol, metalean-fast, metalean-slow, mini, nanoda, oxilean (and official) |
| M3 | AMD EPYC-Genoa Processor | 40 | 98.1 | CentOS Stream 9 | 6.16.1 | con-leche, kefir-wasm, lazylean, official-paranoid, overfull, pestka-wasm, sokonanoda, tenet-hs, tenet-jvm (and official) |
| M4 | AMD EPYC-Genoa Processor | 40 | 98.1 | CentOS Stream 9 | 6.16.1 | con-agua, con-ron-stream, evmlean, ind-models, lean4lean, nanobruijn, nanoclo-fortran, official-nightly, tenet (and official) |

Instruction counts hardly depend on the machine: the official checker's totals on the four
machines differ by 0.5%, and its total wall time by 1.6% (up to 8% for a single program,
`core/lake-parallel`). A second run of `gruszka` (4 threads) on another machine agreed within
1% in instructions on every program above 1 G instructions, and within 15% in wall time on its
sub-second runs. Ratios that differ by a few percent are within the noise, and so are the wall
times of runs well under a second.

Timeouts follow the arena's: 10× the official checker's wall time on M1, but at most the larger
of 600 s and 3× that time, and at least 60 s. That is 60 s for most core programs, 600 s for
`core/lake-parallel`, `mathlib/typeclass-grh` and `mathlib/linter-grh`, and 1069 s for
`mathlib/kernel-grh`. Some checkers set a smaller timeout of their own in the arena
(30 s for `vow-lean-kernel`, `overfull` and `mini`).

### Results

One row per checker. Checkers that accept all 20 programs come first, ordered by the geometric
mean of their instruction count relative to the official checker; the other rows are ordered by
how many programs they accept. The means and totals are over the programs the checker
accepts, so rows with fewer accepted programs are not directly comparable with the rest.
Instructions are summed over all threads, so for a multi-threaded checker they measure the total
work and the wall time shows the parallel speedup. *Threads declared* is what the checker
declares to the arena; *CPU ÷ wall* is how many cores it actually kept busy on average (CPU time
over wall time, over its accepted runs). They differ: several checkers declare one thread to the
arena and run worker threads anyway (`nanoda`, `nanobruijn`, `nanoclo` and `sokonanoda` are
configured with four, and `rpylean` keeps five cores busy).

| Checker | Language | Threads declared | CPU ÷ wall | Machine | Accepted | Not accepted | Instructions ÷ official (geo. mean) | Wall ÷ official (geo. mean) | Instructions (G, accepted) | Wall (s, accepted) | Peak RSS (MiB) |
|---|---|--:|--:|---|--:|---|--:|--:|--:|--:|--:|
| nano-lean | Rust | 4 | 3.2 | M1 | 20/20 |  | 0.062 | 0.044 | 188 | 18.5 | 1394 |
| gruszka | Rust | 4 | 3.5 | M2 | 20/20 |  | 0.077 | 0.038 | 215 | 12.9 | 804 |
| alien | Common Lisp | 1 | 1.0 | M1 | 20/20 |  | 0.089 | 0.17 | 273 | 70.2 | 5232 |
| rpylean | RPython | 1 | 5.3 | M1 | 20/20 |  | 0.095 | 0.037 | 245 | 13.7 | 960 |
| pestka | Aver | 4 | 3.2 | M1 | 20/20 |  | 0.18 | 0.10 | 585 | 48.1 | 1237 |
| lazylean | C++ | 4 | 3.6 | M3 | 20/20 |  | 0.46 | 0.17 | 1993 | 94.0 | 1054 |
| nanoda | Rust | 1 | 2.9 | M2 | 20/20 |  | 0.54 | 0.21 | 2446 | 158 | 2315 |
| nanobruijn | Rust | 1 | 2.8 | M4 | 20/20 |  | 0.58 | 0.23 | 2120 | 129 | 987 |
| eink0rn | Haskell | 8 | 4.6 | M2 | 20/20 |  | 0.82 | 0.28 | 4166 | 172 | 3545 |
| official-nightly | C++ | 1 | 1.0 | M4 | 20/20 |  | 0.83 | 0.85 | 3407 | 700 | 2676 |
| pestka-wasm | Aver | 1 | 1.7 | M3 | 20/20 |  | 0.85 | 0.60 | 2589 | 280 | 4070 |
| official | C++ | 1 | 1.0 | M1,M2,M3,M4 | 20/20 |  | 1.00 | 1.00 | 4247 | 808 | 2650 |
| tenet-hs | Haskell | 1 | 1.0 | M3 | 20/20 |  | 1.11 | 1.24 | 6324 | 1116 | 4794 |
| tenet-jvm | Java | 1 | 1.4 | M3 | 20/20 |  | 1.12 | 0.70 | 2916 | 455 | 28066 |
| official-paranoid | C++ | 1 | 1.0 | M3 | 20/20 |  | 1.34 | 1.16 | 5616 | 922 | 3171 |
| tenet | C# | 4 | 4.6 | M4 | 20/20 |  | 1.35 | 0.38 | 5392 | 201 | 10462 |
| ind-models | Lean | 1 | 1.0 | M4 | 20/20 |  | 1.50 | 1.33 | 5417 | 765 | 2666 |
| metalean-fast | Lean | 8 | 3.9 | M2 | 20/20 |  | 2.33 | 0.91 | 13680 | 641 | 8980 |
| mathgraph | Rust | 2 | 1.7 | M1 | 19/20 | 1 timeout | 0.081 | 0.083 | 217 | 33.9 | 1378 |
| sokonanoda | Rust | 1 | 2.7 | M3 | 19/20 | 1 timeout | 0.081 | 0.057 | 220 | 21.8 | 1676 |
| kefir | Rust | 1 | 1.0 | M1 | 19/20 | 1 declined | 0.19 | 0.24 | 639 | 130 | 532 |
| kefir-wasm | Rust | 1 | 1.1 | M3 | 19/20 | 1 declined | 0.39 | 0.34 | 899 | 158 | 881 |
| lean4lean | Lean | 1 | 1.0 | M4 | 19/20 | 1 rejected | 1.28 | 1.22 | 4657 | 793 | 1363 |
| nanoclo | Rust | 1 | 3.2 | M1 | 18/20 | 1 rejected, 1 timeout | 0.29 | 0.12 | 1179 | 70.3 | 2121 |
| con-ron | Rust | 4 | 3.0 | M2 | 18/20 | 1 declined, 1 error | 0.48 | 0.15 | 1453 | 66.4 | 1024 |
| con-ron-stream | Rust | 4 | 3.2 | M4 | 18/20 | 2 declined | 0.49 | 0.15 | 1473 | 62.9 | 902 |
| con-agua | x86 assembly | 4 | 3.1 | M4 | 18/20 | 2 declined | 0.59 | 0.19 | 1763 | 74.5 | 1860 |
| con-leche | Lean | 4 | 3.7 | M3 | 18/20 | 2 declined | 0.72 | 0.22 | 2523 | 105 | 1134 |
| kiota | Rust | 1 | 1.0 | M2 | 18/20 | 1 declined, 1 timeout | 0.73 | 0.74 | 5298 | 1064 | 4324 |
| nanoclo-fortran | Fortran | 4 | 3.1 | M4 | 18/20 | 2 timeout | 0.77 | 0.30 | 3000 | 169 | 4667 |
| lake-check | C++ | 1 | 1.0 | M2 | 18/20 | 2 rejected | 1.32 | 1.21 | 4912 | 859 | 1374 |
| oxilean | Rust | 1 | 1.0 | M2 | 16/20 | 2 declined, 2 rejected | 1.12 | 0.94 | 4047 | 601 | 2353 |
| lake-check-paranoid | C++ | 1 | 1.5 | M1 | 16/20 | 3 rejected, 1 timeout | 6.56 | 4.62 | 14391 | 1640 | 988 |
| logos-kernel | Rust | 1 | 1.0 | M1 | 10/20 | 5 declined, 5 timeout | 0.075 | 0.19 | 179 | 78.8 | 4194 |
| vow-lean-kernel | Vow | 1 | 1.0 | M1 | 2/20 | 1 declined, 17 timeout | 27.7 | 22.9 | 177 | 18.6 | 55 |
| canonical-min | Lean | 1 | – | M1 | 0/20 | 8 declined, 12 rejected | – | – | – | – | – |
| evmlean | Solidity | 1 | – | M4 | 0/20 | 20 declined | – | – | – | – | – |
| lean4cobol | COBOL | 1 | – | M2 | 0/20 | 1 declined, 19 rejected | – | – | – | – | – |
| metalean-slow | Lean | 1 | – | M2 | 0/20 | 20 declined | – | – | – | – | – |
| mini | Lean | 1 | – | M2 | 0/20 | 20 declined | – | – | – | – | – |
| overfull | TeX | 1 | – | M3 | 0/20 | 20 timeout | – | – | – | – | – |

Instructions relative to the official checker, per program (✗ rejected, – declined,
⌛ timeout, 💥 error):

| Checker | simp | grind | omega | decide | bv-decide | interpreter | compiled | codegen | wf-recursion | structural | deriving | parser-macro | structures | lake-parallel | startup | typeclass-grh | kernel-grh | linter-grh | aesop | tactics |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| nano-lean | 0.074 | 0.076 | 0.071 | 0.17 | 0.057 | 0.071 | 0.065 | 0.062 | 0.070 | 0.061 | 0.069 | 0.061 | 0.066 | 0.069 | 0.054 | 0.044 | 0.027 | 0.040 | 0.055 | 0.062 |
| gruszka | 0.11 | 0.090 | 0.084 | 0.19 | 0.091 | 0.10 | 0.078 | 0.078 | 0.091 | 0.072 | 0.074 | 0.10 | 0.11 | 0.015 | 0.073 | 0.060 | 0.037 | 0.054 | 0.074 | 0.10 |
| alien | 0.088 | 0.097 | 0.10 | 1.55 | 0.20 | 0.25 | 0.075 | 0.090 | 0.060 | 0.21 | 0.077 | 0.23 | 0.39 | 0.006 | 0.052 | 0.037 | 0.023 | 0.034 | 0.051 | 0.055 |
| rpylean | 0.11 | 0.12 | 0.15 | 0.11 | 0.11 | 0.13 | 0.10 | 0.11 | 0.13 | 0.098 | 0.12 | 0.11 | 0.15 | 0.035 | 0.091 | 0.068 | 0.039 | 0.057 | 0.091 | 0.092 |
| pestka | 0.15 | 0.22 | 0.22 | 0.38 | 0.25 | 0.21 | 0.20 | 0.19 | 0.22 | 0.17 | 0.24 | 0.19 | 0.22 | 0.038 | 0.18 | 0.16 | 0.11 | 0.16 | 0.18 | 0.21 |
| lazylean | 0.27 | 0.39 | 0.67 | 0.37 | 0.61 | 0.38 | 0.58 | 0.54 | 0.59 | 0.58 | 0.55 | 0.21 | 0.42 | 0.38 | 0.46 | 0.55 | 0.39 | 0.60 | 0.47 | 0.52 |
| nanoda | 0.37 | 0.55 | 0.66 | 0.92 | 0.44 | 0.42 | 0.59 | 0.57 | 0.70 | 0.59 | 0.59 | 0.38 | 0.47 | 0.81 | 0.47 | 0.50 | 0.57 | 0.52 | 0.47 | 0.47 |
| nanobruijn | 0.34 | 1.64 | 0.57 | 0.84 | 0.43 | 0.53 | 0.57 | 0.66 | 0.71 | 0.56 | 0.59 | 0.52 | 0.58 | 0.77 | 0.53 | 0.48 | 0.41 | 0.47 | 0.52 | 0.50 |
| eink0rn | 0.50 | 0.60 | 2.38 | 1.07 | 1.02 | 0.78 | 0.78 | 0.68 | 1.23 | 0.78 | 0.86 | 0.68 | 0.62 | 0.57 | 0.53 | 0.65 | 1.17 | 1.12 | 0.58 | 1.23 |
| official-nightly | 0.90 | 0.82 | 0.79 | 0.77 | 0.81 | 0.88 | 0.80 | 0.81 | 0.81 | 0.80 | 0.80 | 0.93 | 0.89 | 0.77 | 0.85 | 0.82 | 0.80 | 0.83 | 0.85 | 0.85 |
| pestka-wasm | 0.88 | 0.91 | 1.07 | 1.08 | 0.85 | 2.19 | 0.81 | 0.89 | 0.87 | 0.69 | 0.80 | 2.14 | 2.92 | 0.077 | 0.76 | 0.65 | 0.57 | 0.74 | 0.76 | 0.95 |
| official | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| tenet-hs | 0.90 | 1.09 | 1.39 | 1.64 | 1.12 | 0.79 | 1.11 | 1.06 | 1.25 | 1.12 | 1.22 | 0.80 | 0.81 | 1.37 | 0.93 | 1.11 | 1.91 | 1.30 | 0.93 | 0.98 |
| tenet-jvm | 1.27 | 1.15 | 1.28 | 1.02 | 0.71 | 3.54 | 1.11 | 1.41 | 1.06 | 0.96 | 0.93 | 2.86 | 5.22 | 0.51 | 0.96 | 0.61 | 0.65 | 0.66 | 0.88 | 0.87 |
| official-paranoid | 1.39 | 1.36 | 1.35 | 1.41 | 1.30 | 1.31 | 1.33 | 1.33 | 1.33 | 1.33 | 1.34 | 1.32 | 1.25 | 1.33 | 1.35 | 1.34 | 1.32 | 1.33 | 1.35 | 1.36 |
| tenet | 0.97 | 1.46 | 1.64 | 1.09 | 1.21 | 1.61 | 1.60 | 1.55 | 1.51 | 1.46 | 1.38 | 1.34 | 1.79 | 1.20 | 1.45 | 0.94 | 1.48 | 1.06 | 1.62 | 1.16 |
| ind-models | 1.12 | 1.27 | 1.13 | 1.00 | 1.32 | 1.66 | 1.16 | 1.22 | 8.04 | 1.36 | 3.92 | 1.63 | 2.20 | 1.02 | 1.53 | 1.14 | 1.08 | 1.11 | 1.56 | 1.39 |
| metalean-fast | 1.70 | 1.79 | 2.21 | 1.78 | 9.02 | 1.99 | 1.98 | 6.27 | 1.87 | 2.11 | 1.98 | 1.41 | 1.99 | 1.84 | 1.97 | 2.28 | 4.11 | 2.87 | 1.98 | 1.94 |
| mathgraph | 0.29 | 0.097 | ⌛ | 0.25 | 0.076 | 0.099 | 0.078 | 0.076 | 0.11 | 0.080 | 0.12 | 0.071 | 0.10 | 0.015 | 0.073 | 0.056 | 0.034 | 0.051 | 0.073 | 0.087 |
| sokonanoda | 0.29 | 0.098 | ⌛ | 0.25 | 0.078 | 0.094 | 0.080 | 0.077 | 0.10 | 0.081 | 0.11 | 0.068 | 0.089 | 0.022 | 0.071 | 0.057 | 0.035 | 0.052 | 0.071 | 0.086 |
| kefir | 0.25 | 0.20 | 0.17 | 0.27 | – | 0.22 | 0.18 | 0.18 | 0.31 | 0.20 | 0.23 | 0.18 | 0.21 | 0.036 | 0.21 | 0.20 | 0.13 | 0.19 | 0.22 | 0.23 |
| kefir-wasm | 0.47 | 0.41 | 0.40 | 0.37 | – | 1.23 | 0.37 | 0.42 | 0.47 | 0.35 | 0.36 | 1.06 | 1.61 | 0.054 | 0.37 | 0.27 | 0.17 | 0.25 | 0.36 | 0.37 |
| lean4lean | 1.09 | 1.26 | 1.45 | ✗ | 1.37 | 1.21 | 1.47 | 1.42 | 1.37 | 1.44 | 1.37 | 1.24 | 1.26 | 1.46 | 1.24 | 1.23 | 0.85 | 1.24 | 1.23 | 1.23 |
| nanoclo | 0.16 | 0.31 | ✗ | 0.37 | ⌛ | 0.27 | 0.31 | 0.31 | 0.45 | 0.34 | 0.34 | 0.21 | 0.24 | 0.35 | 0.30 | 0.29 | 0.23 | 0.35 | 0.30 | 0.31 |
| con-ron | – | 0.45 | 0.51 | 0.75 | 💥 | 0.79 | 0.51 | 0.54 | 0.50 | 0.48 | 0.48 | 0.60 | 0.55 | 0.65 | 0.40 | 0.35 | 0.23 | 0.34 | 0.39 | 0.40 |
| con-ron-stream | – | 0.45 | 0.52 | 0.78 | – | 0.80 | 0.52 | 0.55 | 0.51 | 0.49 | 0.49 | 0.61 | 0.56 | 0.65 | 0.40 | 0.36 | 0.24 | 0.35 | 0.40 | 0.41 |
| con-agua | – | 0.56 | 0.66 | 1.01 | – | 1.03 | 0.66 | 0.69 | 0.63 | 0.61 | 0.59 | 0.78 | 0.66 | 0.88 | 0.47 | 0.40 | 0.27 | 0.39 | 0.46 | 0.48 |
| con-leche | – | 0.71 | 0.75 | 1.14 | – | 0.69 | 0.73 | 0.74 | 0.78 | 0.75 | 0.73 | 0.68 | 0.74 | 1.14 | 0.66 | 0.62 | 0.42 | 0.61 | 0.66 | 0.65 |
| kiota | 0.49 | 0.75 | 0.72 | 0.75 | – | 0.57 | 0.59 | ⌛ | 0.86 | 0.62 | 0.79 | 0.55 | 0.52 | 0.59 | 0.62 | 0.95 | 1.76 | 1.41 | 0.66 | 0.67 |
| nanoclo-fortran | 0.56 | 0.68 | ⌛ | 0.82 | ⌛ | 0.65 | 0.68 | 0.69 | 2.65 | 0.82 | 1.25 | 0.60 | 0.58 | 0.62 | 0.71 | 0.73 | 0.58 | 0.91 | 0.74 | 0.74 |
| lake-check | ✗ | 1.34 | 1.26 | 1.01 | ✗ | 1.56 | 1.29 | 1.32 | 1.29 | 1.28 | 1.31 | 1.75 | 1.57 | 1.03 | 1.41 | 1.31 | 1.16 | 1.26 | 1.41 | 1.45 |
| oxilean | 0.83 | 1.12 | 1.17 | 1.36 | 1.46 | 1.02 | 1.21 | 1.15 | – | – | ✗ | ✗ | 1.01 | 1.13 | 1.19 | 1.17 | 0.77 | 1.14 | 1.23 | 1.11 |
| lake-check-paranoid | ✗ | 6.23 | 6.60 | ✗ | ✗ | 7.59 | 6.67 | 6.74 | 8.31 | 6.59 | 6.76 | 7.12 | 6.49 | 7.05 | 6.01 | 5.72 | ⌛ | 5.59 | 5.98 | 5.97 |
| logos-kernel | ⌛ | 0.10 | ⌛ | ⌛ | 0.089 | 0.095 | – | – | – | ⌛ | – | 0.077 | 0.096 | – | 0.071 | 0.081 | 0.038 | 0.056 | 0.075 | ⌛ |
| vow-lean-kernel | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | 28.2 | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | – | 27.3 | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ |
| canonical-min | ✗ | ✗ | ✗ | ✗ | ✗ | – | – | ✗ | – | – | ✗ | ✗ | ✗ | ✗ | ✗ | – | – | – | ✗ | – |
| evmlean | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| lean4cobol | ✗ | ✗ | ✗ | ✗ | – | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| metalean-slow | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| mini | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| overfull | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ |

<details><summary>Wall time relative to the official checker on the same machine, per program</summary>

| Checker | simp | grind | omega | decide | bv-decide | interpreter | compiled | codegen | wf-recursion | structural | deriving | parser-macro | structures | lake-parallel | startup | typeclass-grh | kernel-grh | linter-grh | aesop | tactics |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| nano-lean | 0.073 | 0.064 | 0.073 | 0.086 | 0.042 | 0.062 | 0.053 | 0.050 | 0.040 | 0.040 | 0.038 | 0.063 | 0.068 | 0.016 | 0.041 | 0.029 | 0.014 | 0.024 | 0.041 | 0.045 |
| gruszka | 0.061 | 0.065 | 0.070 | 0.093 | 0.043 | 0.10 | 0.041 | 0.047 | 0.029 | 0.032 | 0.028 | 0.15 | 0.14 | 0.003 | 0.035 | 0.019 | 0.009 | 0.015 | 0.034 | 0.041 |
| alien | 0.15 | 0.21 | 0.22 | 1.46 | 0.22 | 0.63 | 0.16 | 0.20 | 0.11 | 0.22 | 0.18 | 0.59 | 0.93 | 0.010 | 0.11 | 0.082 | 0.039 | 0.070 | 0.11 | 0.11 |
| rpylean | 0.11 | 0.051 | 0.12 | 0.042 | 0.052 | 0.071 | 0.040 | 0.037 | 0.026 | 0.028 | 0.040 | 0.094 | 0.082 | 0.003 | 0.037 | 0.024 | 0.010 | 0.017 | 0.039 | 0.040 |
| pestka | 0.12 | 0.15 | 0.17 | 0.16 | 0.14 | 0.19 | 0.10 | 0.10 | 0.095 | 0.087 | 0.12 | 0.22 | 0.24 | 0.011 | 0.11 | 0.083 | 0.042 | 0.074 | 0.11 | 0.11 |
| lazylean | 0.25 | 0.16 | 0.53 | 0.19 | 0.28 | 0.19 | 0.18 | 0.17 | 0.17 | 0.19 | 0.18 | 0.14 | 0.20 | 0.062 | 0.14 | 0.15 | 0.084 | 0.13 | 0.15 | 0.16 |
| nanoda | 0.20 | 0.31 | 0.46 | 0.42 | 0.15 | 0.19 | 0.18 | 0.18 | 0.20 | 0.18 | 0.19 | 0.23 | 0.20 | 0.12 | 0.19 | 0.19 | 0.22 | 0.17 | 0.20 | 0.19 |
| nanobruijn | 0.19 | 0.98 | 0.39 | 0.55 | 0.17 | 0.24 | 0.19 | 0.22 | 0.24 | 0.17 | 0.21 | 0.33 | 0.27 | 0.11 | 0.22 | 0.20 | 0.11 | 0.18 | 0.23 | 0.20 |
| eink0rn | 0.25 | 0.25 | 1.75 | 0.40 | 0.41 | 0.35 | 0.23 | 0.21 | 0.40 | 0.18 | 0.23 | 0.38 | 0.42 | 0.055 | 0.20 | 0.16 | 0.23 | 0.20 | 0.26 | 0.50 |
| official-nightly | 0.88 | 0.88 | 0.77 | 0.88 | 0.86 | 0.84 | 0.85 | 0.82 | 0.84 | 0.80 | 0.81 | 0.90 | 0.86 | 0.95 | 0.86 | 0.85 | 0.85 | 0.86 | 0.90 | 0.83 |
| pestka-wasm | 0.53 | 0.66 | 0.78 | 0.54 | 0.54 | 1.81 | 0.63 | 0.68 | 0.58 | 0.52 | 0.61 | 2.15 | 2.48 | 0.040 | 0.66 | 0.45 | 0.28 | 0.43 | 0.62 | 0.65 |
| official | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| tenet-hs | 0.77 | 1.31 | 1.82 | 1.64 | 1.36 | 1.15 | 1.33 | 1.28 | 1.39 | 1.37 | 1.44 | 0.97 | 1.10 | 1.03 | 1.11 | 1.15 | 1.60 | 1.19 | 1.14 | 1.08 |
| tenet-jvm | 0.52 | 0.70 | 0.73 | 0.64 | 0.63 | 1.36 | 0.64 | 0.72 | 0.67 | 0.67 | 0.63 | 1.34 | 1.65 | 0.39 | 0.67 | 0.60 | 0.56 | 0.57 | 0.65 | 0.59 |
| official-paranoid | 1.22 | 1.19 | 1.28 | 1.43 | 1.16 | 1.06 | 1.13 | 1.13 | 1.19 | 1.17 | 1.17 | 1.10 | 1.07 | 1.06 | 1.13 | 1.19 | 1.12 | 1.08 | 1.16 | 1.16 |
| tenet | 0.42 | 0.52 | 0.69 | 0.42 | 0.31 | 0.79 | 0.42 | 0.47 | 0.35 | 0.35 | 0.30 | 0.65 | 0.96 | 0.19 | 0.35 | 0.17 | 0.28 | 0.17 | 0.37 | 0.26 |
| ind-models | 1.00 | 1.18 | 1.03 | 1.00 | 1.12 | 1.81 | 1.02 | 1.13 | 6.89 | 1.12 | 3.16 | 1.93 | 2.49 | 0.54 | 1.45 | 0.95 | 0.81 | 0.85 | 1.52 | 1.22 |
| metalean-fast | 0.90 | 0.78 | 1.45 | 0.98 | 5.32 | 0.96 | 0.56 | 12.4 | 0.44 | 0.64 | 0.48 | 1.06 | 1.22 | 0.27 | 0.70 | 0.56 | 0.79 | 0.53 | 0.74 | 0.70 |
| mathgraph | 0.28 | 0.15 | ⌛ | 0.33 | 0.059 | 0.14 | 0.078 | 0.072 | 0.094 | 0.073 | 0.13 | 0.11 | 0.17 | 0.008 | 0.078 | 0.049 | 0.024 | 0.042 | 0.078 | 0.095 |
| sokonanoda | 0.27 | 0.11 | ⌛ | 0.23 | 0.042 | 0.092 | 0.052 | 0.048 | 0.060 | 0.045 | 0.072 | 0.15 | 0.12 | 0.006 | 0.047 | 0.029 | 0.014 | 0.024 | 0.049 | 0.071 |
| kefir | 0.31 | 0.29 | 0.24 | 0.35 | – | 0.33 | 0.24 | 0.24 | 0.36 | 0.26 | 0.28 | 0.26 | 0.30 | 0.032 | 0.28 | 0.24 | 0.12 | 0.22 | 0.30 | 0.31 |
| kefir-wasm | 0.45 | 0.37 | 0.35 | 0.40 | – | 0.72 | 0.32 | 0.35 | 0.45 | 0.34 | 0.36 | 0.73 | 0.91 | 0.036 | 0.36 | 0.29 | 0.15 | 0.25 | 0.37 | 0.39 |
| lean4lean | 0.92 | 1.33 | 1.34 | ✗ | 1.38 | 1.20 | 1.50 | 1.40 | 1.39 | 1.39 | 1.48 | 1.19 | 1.18 | 1.30 | 1.19 | 1.15 | 0.72 | 1.14 | 1.22 | 1.10 |
| nanoclo | 0.12 | 0.18 | ✗ | 0.15 | ⌛ | 0.13 | 0.13 | 0.15 | 0.14 | 0.12 | 0.12 | 0.15 | 0.13 | 0.059 | 0.13 | 0.12 | 0.066 | 0.12 | 0.12 | 0.15 |
| con-ron | – | 0.20 | 0.33 | 0.35 | 💥 | 0.33 | 0.14 | 0.15 | 0.12 | 0.12 | 0.13 | 0.35 | 0.29 | 0.091 | 0.13 | 0.099 | 0.053 | 0.084 | 0.13 | 0.12 |
| con-ron-stream | – | 0.20 | 0.33 | 0.38 | – | 0.36 | 0.14 | 0.14 | 0.12 | 0.12 | 0.13 | 0.40 | 0.31 | 0.090 | 0.12 | 0.088 | 0.049 | 0.080 | 0.12 | 0.12 |
| con-agua | – | 0.28 | 0.38 | 0.43 | – | 0.47 | 0.17 | 0.17 | 0.15 | 0.15 | 0.17 | 0.49 | 0.38 | 0.11 | 0.15 | 0.11 | 0.057 | 0.090 | 0.15 | 0.14 |
| con-leche | – | 0.32 | 0.60 | 0.65 | – | 0.29 | 0.20 | 0.21 | 0.19 | 0.20 | 0.20 | 0.26 | 0.32 | 0.19 | 0.17 | 0.14 | 0.078 | 0.12 | 0.19 | 0.19 |
| kiota | 0.32 | 0.88 | 0.73 | 1.02 | – | 0.55 | 0.60 | ⌛ | 0.94 | 0.61 | 0.88 | 0.47 | 0.48 | 0.56 | 0.67 | 1.11 | 1.66 | 1.69 | 0.72 | 0.69 |
| nanoclo-fortran | 0.41 | 0.45 | ⌛ | 0.57 | ⌛ | 0.28 | 0.26 | 0.37 | 0.72 | 0.25 | 0.36 | 0.34 | 0.25 | 0.12 | 0.27 | 0.25 | 0.16 | 0.28 | 0.29 | 0.33 |
| lake-check | ✗ | 1.17 | 1.18 | 1.02 | ✗ | 1.40 | 1.20 | 1.15 | 1.14 | 1.19 | 1.19 | 1.72 | 1.54 | 0.98 | 1.27 | 1.13 | 1.08 | 1.10 | 1.26 | 1.25 |
| oxilean | 0.67 | 0.90 | 1.14 | 0.92 | 1.26 | 0.96 | 1.10 | 1.02 | – | – | ✗ | ✗ | 0.98 | 0.53 | 1.14 | 1.06 | 0.61 | 0.95 | 1.18 | 1.05 |
| lake-check-paranoid | ✗ | 4.72 | 5.87 | ✗ | ✗ | 5.90 | 4.65 | 4.63 | 4.85 | 4.28 | 4.49 | 6.08 | 5.18 | 3.78 | 4.11 | 3.92 | ⌛ | 3.80 | 4.28 | 4.28 |
| logos-kernel | ⌛ | 0.26 | ⌛ | ⌛ | 0.19 | 0.21 | – | – | – | ⌛ | – | 0.20 | 0.23 | – | 0.19 | 0.22 | 0.078 | 0.15 | 0.22 | ⌛ |
| vow-lean-kernel | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | 22.4 | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | – | 23.4 | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ |
| canonical-min | ✗ | ✗ | ✗ | ✗ | ✗ | – | – | ✗ | – | – | ✗ | ✗ | ✗ | ✗ | ✗ | – | – | – | ✗ | – |
| evmlean | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| lean4cobol | ✗ | ✗ | ✗ | ✗ | – | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ | ✗ |
| metalean-slow | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| mini | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – | – |
| overfull | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ | ⌛ |

</details>

### Findings

- **Most independent checkers are faster than Lean's own kernel.** Besides the official checker,
  17 checkers accept all 20 exports, and 11 of them need fewer instructions (geometric mean over
  the programs). The fastest need 6–10% of the official checker's instructions: `nano-lean`
  (Rust, 4 threads) checks the 20 exports with 188 G instructions in 18.5 s, against 4247 G and
  808 s for the official checker; `gruszka` (Rust, 4 threads) takes 12.9 s, `rpylean` (RPython,
  about 5 cores) 13.7 s and `alien` (Common Lisp, one thread) 70 s. `mathgraph` and `sokonanoda`
  are as fast but time out on `core/omega`.
- **The gap is largest where the kernel computes.** The official checker spends 356 s on
  `mathlib/kernel-grh` (whose largest proof takes the kernel 20 s), 101 s on
  `core/lake-parallel` (42 modules of `decide` proofs) and 14 s on `core/decide`. `gruszka` needs
  3.1 s, 0.32 s and 1.4 s for them, and `rpylean` 3.7 s, 0.27 s and 0.59 s; `alien`, on one
  thread, needs 39 G instructions for `mathlib/kernel-grh` against the official checker's
  1677 G. `core/decide` is the program where the fast checkers gain least: `nano-lean` needs
  0.17× the official checker's instructions there, against about 0.06× elsewhere, and `alien`
  1.55×, its only program slower than the official checker.
- **A decide-heavy proof.** On the Left to Solve proof arxiv-2609.15081
  ([below](#a-computation-heavy-proof-left-to-solves-arxiv-260915081)), the official checker
  takes 1136 s, `gruszka` 21.4 s and `nano-lean` 22.3 s. `lean4lean`'s rejection of that proof
  is a version mismatch, not a kernel verdict: lean4lean checks the prelude against the Lean it
  is built with, and the export's prelude is that of Lean v4.33.1.
- **Lean's own variants.** The nightly of 2026-11-14 needs 0.83× the instructions of v4.35.0's
  checker (0.85× the time). The hardened build `leanchecker-paranoid` needs 1.34× (1.16× the
  time). `lake check` needs 1.32×, but the same as the official checker on `core/decide`, whose
  export is 0.8 MB, so its overhead grows with the size of the export. It rejects `core/simp` and
  `core/bv-decide` by design, because they declare axioms of their own (`bv_decide` adds one per
  call). `lake check --paranoid` runs six kernels one after the other (6.6× the instructions) and
  accepts only when all of them do. It also rejects `core/decide`: the copies of lean4lean,
  con-leche and con-ron bundled with v4.35.0 give up on `Primes.prime_20011._proof_1` (a
  deterministic timeout, and "fuel exhausted: defeq loop"), while the arena's newer con-leche and
  con-ron accept it.
- **Crashes.** `con-ron` overflows its stack on `core/bv-decide` (SIGABRT). `nanoclo` overflows
  its stack on `core/omega`; the arena's wrapper for it turns every failure into exit code 1, so
  this is recorded as a rejection.
- **Wrong rejections.** `oxilean` rejects the `sizeOf` equation that Lean generates for a nested
  inductive type (`ParserMacro.JVal._sizeOf_3_eq` in `core/parser-macro`,
  `Deriving.Json'._sizeOf_3_eq` in `core/deriving`, and in each the lemma that uses it), with a
  type mismatch between a type and its β-reduct. `lean4cobol` rejects every export at its last
  record, as it rejects the arena's own `init` test. `canonical-min` rejects 12 programs without
  giving a reason; it describes itself as incomplete. `lean4lean` reports its deterministic
  timeout on `core/decide` as a rejection.
- **Timeouts.** `core/omega`, which the official checker checks in 3.2 s, trips the most
  checkers: `mathgraph`, `sokonanoda`, `nanoclo-fortran` and `logos-kernel` all exceed its 60 s.
  On `core/bv-decide`, `nanoclo` and `nanoclo-fortran` exceed 183 s while their memory grows until
  the machine has to swap; swap was turned off on all machines after these two runs, so that a
  runaway checker is killed instead of slowing its machine down. `kiota` exceeds 60 s on
  `core/codegen`, and `logos-kernel` times out on four more programs. Within its own 30 s limit,
  `vow-lean-kernel` finishes two programs, and `overfull` none.
- **Declines.** `con-leche`, `con-ron`, `con-ron-stream` and `con-agua` support only the three
  standard axioms, so they decline `core/simp` and `core/bv-decide`. `kefir` and `kefir-wasm`
  decline `core/bv-decide` because one of its records is larger than they allow, and `kiota`
  because of a depth limit of its weak head normalization. `logos-kernel` declines five programs
  (a recursion depth limit on a proof about `ByteArray.utf8DecodeChar?` from `Init`), `oxilean`
  two (nested inductive types, which it does not support, and in `core/wf-recursion` one
  declaration over its budget), `canonical-min` eight (inductive types it cannot translate),
  `evmlean` all 20 (it declines exports larger than 512 KB), and `mini` and `metalean-slow` all
  20 (`Nat` literals).

<details><summary>Every run that did not end in an acceptance, with the end of the checker's output</summary>

| Checker | Program | Status | Exit | Wall (s) | Output |
|---|---|---|--:|--:|---|
| mathgraph | omega | timeout | -9 | 60.7 | `Killed after exceeding the timeout of 60.0 s.` |
| sokonanoda | omega | timeout | -9 | 60.9 | `Killed after exceeding the timeout of 60.0 s.` |
| kefir | bv-decide | declined | 2 | 4.68 | `{"protocol":"kefir-result-1","outcome":"decline","code":"resource.reco … 53333","work_charged":"459914472","peak_live_capacity_bytes":"3386612293"},"detail":"not_requested"}` |
| kefir-wasm | bv-decide | declined | 2 | 5.95 | `(Use 'node --trace-warnings ...' to show where the warning was created … 53333","work_charged":"459914472","peak_live_capacity_bytes":"3386612293"},"detail":"not_requested"}` |
| lean4lean | decide | rejected | 1 | 7.42 | `uncaught exception: at Primes.prime_20011._proof_1: (kernel) determini … roof_1: lean4lean took 3796 ⏎ [anonymous]:thmDecl FinQuant.distrib_fin._proof_1: lean4lean took 2024` |
| nanoclo | omega | rejected | 1 | 11.2 | `thread 'thread_3' (1644658) has overflowed its stack ⏎ fatal runtime error: stack overflow, aborting` |
| nanoclo | bv-decide | timeout | -9 | 195 | `Killed after exceeding the timeout of 3.05 min.` |
| con-ron | simp | declined | 2 | 0.33 | `con-ron: declined: non-standard axiom (BubbleSort.L); con-leche does not support such axioms at the moment [at axiom BubbleSort.L, fold position 347] (--verified) t=0.324s` |
| con-ron | bv-decide | error | 134 | 3.67 | `thread '<unknown>' (1451863) has overflowed its stack ⏎ fatal runtime error: stack overflow, aborting` |
| con-ron-stream | simp | declined | 2 | 0.21 | `of-only deferred across 916 lazy thm/opaque decls), store=36897 expr n … t support such axioms at the moment [at axiom BubbleSort.L, fold position 347] (--verified) t=0.197s` |
| con-ron-stream | bv-decide | declined | 2 | 2.77 | `jeux/kb/arena/_build/tests/lean-bench/core-bv-decide.ndjson (8992 reco … m Inequality.lean_bench_example_28._native.bv_decide.ax_1, fold position 8725] (--verified) t=2.664s` |
| con-agua | simp | declined | 2 | 0.41 | `declined: non-standard axiom (…); con-leche does not support such axioms at the moment` |
| con-agua | bv-decide | declined | 2 | 2.65 | `declined: non-standard axiom (…); con-leche does not support such axioms at the moment` |
| con-leche | simp | declined | 2 | 0.15 | `con-leche: stats: phases: parse 0.1s (index 0.0s), check 0.0s ⏎ con-le … not support such axioms at the moment [at axiom BubbleSort.L, fold position 347] (--verified) t=0.1s` |
| con-leche | bv-decide | declined | 2 | 3.13 | `con-leche: stats: phases: parse 0.5s (index 0.0s), check 2.5s ⏎ con-le … iom Inequality.lean_bench_example_28._native.bv_decide.ax_1, fold position 8725] (--verified) t=3.0s` |
| kiota | bv-decide | declined | 2 | 16.5 | `…. …))))))) ((λ Nat. (λ Nat. (λ Std.Tactic.BVDecide.BVExpr #1. (λ Std. … 32 (instOfNatNat 32)) (OfNat.ofNat .{0} Nat 16843009 (instOfNatNat 16843009))))).0[PProd].0[PProd]))` |
| kiota | codegen | timeout | -9 | 60.0 | `[decl #700] def Std.Packages.PreorderOfLEArgs.beq_iff_le_and_ge._autoP … ] def Nonempty.casesOn ⏎ INTERN_CALLS 100000000 nodes=2969008 ⏎ INTERN_CALLS 200000000 nodes=3869364` |
| nanoclo-fortran | omega | timeout | -9 | 60.8 | `Killed after exceeding the timeout of 60.0 s.` |
| nanoclo-fortran | bv-decide | timeout | -9 | 315 | `Killed after exceeding the timeout of 3.05 min.` |
| lake-check | simp | rejected | 1 | 7.23 | `bbleSort.N, BubbleSort.iter, BubbleSort.s, BubbleSort.z, BubbleSort.f, … ocalHyps.c15, LocalHyps.c16, LocalHyps.nil, LocalHyps.iter_succ, LocalHyps.iter_zero, LocalHyps.swap` |
| lake-check | bv-decide | rejected | 1 | 22.5 | `s: Classical.choice, propext, Quot.sound, Inequality.lean_bench_exampl … alWorld.parity32_correct._native.bv_decide.ax_1, RealWorld.popcount32_correct._native.bv_decide.ax_1` |
| oxilean | wf-recursion | declined | 2 | 15.8 | `7676 verified · 960 unsupported · 0 rejected` |
| oxilean | structural | declined | 2 | 9.18 | `5493 verified · 102 unsupported · 0 rejected` |
| oxilean | deriving | rejected | 1 | 15.6 | `8300 verified · 103 unsupported · 2 rejected` |
| oxilean | parser-macro | rejected | 1 | 0.42 | `2532 verified · 0 unsupported · 2 rejected` |
| lake-check-paranoid | simp | rejected | 1 | 16.1 | `Running con-leche kernel on solution ⏎ con-leche kernel rejected the s … ed the solution ⏎ Running Lean default kernel on solution ⏎ Lean default kernel accepts the solution` |
| lake-check-paranoid | decide | rejected | 1 | 69.3 | `Running con-leche kernel on solution ⏎ con-leche kernel rejected the s … ed the solution ⏎ Running Lean default kernel on solution ⏎ Lean default kernel accepts the solution` |
| lake-check-paranoid | bv-decide | rejected | 1 | 73.5 | `Running con-leche kernel on solution ⏎ con-leche kernel rejected the s … ed the solution ⏎ Running Lean default kernel on solution ⏎ Lean default kernel accepts the solution` |
| lake-check-paranoid | kernel-grh | timeout | -9 | 1069 | `con-leche: accepted 84133 declarations (--verified) ⏎ con-leche kernel … rations (--verified) ⏎ con-ron kernel accepts the solution ⏎ Running Lean default kernel on solution` |
| logos-kernel | simp | timeout | -9 | 61.2 | `Killed after exceeding the timeout of 60.0 s.` |
| logos-kernel | omega | timeout | -9 | 61.2 | `Killed after exceeding the timeout of 60.0 s.` |
| logos-kernel | decide | timeout | -9 | 145 | `Killed after exceeding the timeout of 2.38 min.` |
| logos-kernel | compiled | declined | 2 | 6.01 | `declined: declaration '_private.Init.Data.String.Decode.0.ByteArray.utf8DecodeChar?.assemble₂._proof_1': recursion depth limit reached ⏎ at export line 170796` |
| logos-kernel | codegen | declined | 2 | 5.89 | `declined: declaration '_private.Init.Data.String.Decode.0.ByteArray.utf8DecodeChar?.assemble₂._proof_1': recursion depth limit reached ⏎ at export line 183809` |
| logos-kernel | wf-recursion | declined | 2 | 6.91 | `declined: declaration '_private.Init.Data.String.Decode.0.ByteArray.utf8DecodeChar?.assemble₂._proof_1': recursion depth limit reached ⏎ at export line 760644` |
| logos-kernel | structural | timeout | -9 | 82.6 | `Killed after exceeding the timeout of 81.0 s.` |
| logos-kernel | deriving | declined | 2 | 6.93 | `declined: declaration '_private.Init.Data.String.Decode.0.ByteArray.utf8DecodeChar?.assemble₂._proof_1': recursion depth limit reached ⏎ at export line 654073` |
| logos-kernel | lake-parallel | declined | 2 | 6.42 | `declined: declaration '_private.Init.Data.String.Decode.0.ByteArray.utf8DecodeChar?.assemble₂._proof_1': recursion depth limit reached ⏎ at export line 160780` |
| logos-kernel | tactics | timeout | -9 | 103 | `Killed after exceeding the timeout of 1.70 min.` |
| vow-lean-kernel | simp | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | grind | timeout | -9 | 30.0 | `Checking decl 2200/5557 arena=473251 ⏎ Checking decl 2300/5557 arena=4 … 2500/5557 arena=473251 ⏎ Checking decl 2600/5557 arena=473251 ⏎ Checking decl 2700/5557 arena=473251` |
| vow-lean-kernel | omega | timeout | -9 | 30.0 | `Checking decl 1100/1837 arena=314482 ⏎ Checking decl 1200/1837 arena=3 … 1400/1837 arena=314482 ⏎ Checking decl 1500/1837 arena=314482 ⏎ Checking decl 1600/1837 arena=314482` |
| vow-lean-kernel | decide | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s. ⏎ Checking decl 0/420 arena=12067 ⏎ Checking decl 100/420 arena=12067 ⏎ Checking decl 200/420 arena=12067` |
| vow-lean-kernel | bv-decide | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | compiled | timeout | -9 | 30.0 | `Checking decl 2300/4710 arena=458831 ⏎ Checking decl 2400/4710 arena=4 … 2600/4710 arena=458831 ⏎ Checking decl 2700/4710 arena=458831 ⏎ Checking decl 2800/4710 arena=458831` |
| vow-lean-kernel | codegen | timeout | -9 | 30.0 | `Checking decl 900/4119 arena=356179 ⏎ Checking decl 1000/4119 arena=35 … 1200/4119 arena=356179 ⏎ Checking decl 1300/4119 arena=356179 ⏎ Checking decl 1400/4119 arena=356179` |
| vow-lean-kernel | wf-recursion | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | structural | timeout | -9 | 30.0 | `Checking decl 500/6544 arena=765004 ⏎ Checking decl 600/6544 arena=765 … l 800/6544 arena=765004 ⏎ Checking decl 900/6544 arena=765004 ⏎ Checking decl 1000/6544 arena=765004` |
| vow-lean-kernel | deriving | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | parser-macro | declined | 2 | 17.6 | `Checking decl 2100/2673 arena=168502 ⏎ Checking decl 2200/2673 arena=1 … 2400/2673 arena=168502 ⏎ Checking decl 2500/2673 arena=168502 ⏎ Checking decl 2600/2673 arena=168502` |
| vow-lean-kernel | lake-parallel | timeout | -9 | 30.0 | `Checking decl 1000/13414 arena=578756 ⏎ Checking decl 1100/13414 arena … 0/13414 arena=578756 ⏎ Checking decl 1400/13414 arena=578756 ⏎ Checking decl 1500/13414 arena=578756` |
| vow-lean-kernel | startup | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | typeclass-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | kernel-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | linter-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | aesop | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| vow-lean-kernel | tactics | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| canonical-min | simp | rejected | 1 | 2.73 | `Rejected.` |
| canonical-min | grind | rejected | 1 | 1.81 | `Rejected.` |
| canonical-min | omega | rejected | 1 | 1.47 | `Rejected.` |
| canonical-min | decide | rejected | 1 | 1.00 | `Rejected.` |
| canonical-min | bv-decide | rejected | 1 | 19.9 | `Rejected.` |
| canonical-min | interpreter | declined | 2 | 1.13 | `Declined: unsupported declaration kind for BinaryTrees.Tree` |
| canonical-min | compiled | declined | 2 | 1.73 | `Declined: unsupported declaration kind for BinaryTrees.Tree` |
| canonical-min | codegen | rejected | 1 | 1.59 | `Rejected.` |
| canonical-min | wf-recursion | declined | 2 | 2.70 | `Declined: unsupported declaration kind for WF.Generated.G.S0` |
| canonical-min | structural | declined | 2 | 2.40 | `Declined: unsupported declaration kind for Structural.Expr` |
| canonical-min | deriving | rejected | 1 | 3.02 | `Rejected.` |
| canonical-min | parser-macro | rejected | 1 | 1.26 | `Rejected.` |
| canonical-min | structures | rejected | 1 | 1.07 | `Rejected.` |
| canonical-min | lake-parallel | rejected | 1 | 2.02 | `Rejected.` |
| canonical-min | startup | rejected | 1 | 2.88 | `Rejected.` |
| canonical-min | typeclass-grh | declined | 2 | 17.1 | `Declined: unsupported declaration kind for NPow` |
| canonical-min | kernel-grh | declined | 2 | 25.5 | `Declined: unsupported declaration kind for Fact` |
| canonical-min | linter-grh | declined | 2 | 20.2 | `Declined: unsupported declaration kind for Fact` |
| canonical-min | aesop | rejected | 1 | 3.21 | `Rejected.` |
| canonical-min | tactics | declined | 2 | 3.96 | `Declined: unsupported declaration kind for NPow` |
| evmlean | simp | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | grind | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | omega | declined | 2 | 0.28 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | decide | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | bv-decide | declined | 2 | 0.89 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | interpreter | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | compiled | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | codegen | declined | 2 | 0.29 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | wf-recursion | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | structural | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | deriving | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | parser-macro | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | structures | declined | 2 | 0.30 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | lake-parallel | declined | 2 | 0.28 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | startup | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | typeclass-grh | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | kernel-grh | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | linter-grh | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | aesop | declined | 2 | 0.27 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| evmlean | tactics | declined | 2 | 0.26 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| lean4cobol | simp | rejected | 1 | 18.8 | `rejected at record 00000000000001216874 ⏎ records=1216874 names=11681 levels=266 exprs=1207850 longest=1407` |
| lean4cobol | grind | rejected | 1 | 4.72 | `rejected at record 00000000000000513088 ⏎ records=513088 names=34604 levels=266 exprs=480222 longest=1810` |
| lean4cobol | omega | rejected | 1 | 2.87 | `rejected at record 00000000000000327387 ⏎ records=327387 names=11200 levels=164 exprs=317236 longest=1393` |
| lean4cobol | decide | rejected | 1 | 0.31 | `rejected at record 00000000000000014936 ⏎ records=14936 names=2486 levels=135 exprs=14459 longest=665` |
| lean4cobol | bv-decide | declined | 2 | 13.8 | `declined: unsupported feature or resource limit ⏎ records=1551293 names=62106 levels=148 exprs=1480138 longest=583921` |
| lean4cobol | interpreter | rejected | 1 | 1.14 | `rejected at record 00000000000000106765 ⏎ records=106765 names=10933 levels=195 exprs=97016 longest=1393` |
| lean4cobol | compiled | rejected | 1 | 4.33 | `rejected at record 00000000000000488459 ⏎ records=488459 names=25164 levels=246 exprs=461900 longest=3389` |
| lean4cobol | codegen | rejected | 1 | 3.44 | `rejected at record 00000000000000383027 ⏎ records=383027 names=22973 levels=253 exprs=359733 longest=1393` |
| lean4cobol | wf-recursion | rejected | 1 | 90.5 | `rejected at record 00000000000001020356 ⏎ records=1020356 names=45767 levels=821 exprs=5944631 longest=26268` |
| lean4cobol | structural | rejected | 1 | 8.27 | `rejected at record 00000000000000814726 ⏎ records=814726 names=44014 levels=314 exprs=779234 longest=3769` |
| lean4cobol | deriving | rejected | 1 | 11.0 | `rejected at record 00000000000001207373 ⏎ records=1207373 names=62480 levels=286 exprs=1139485 longest=47508` |
| lean4cobol | parser-macro | rejected | 1 | 1.58 | `rejected at record 00000000000000176308 ⏎ records=176308 names=5243 levels=189 exprs=171660 longest=2372` |
| lean4cobol | structures | rejected | 1 | 0.67 | `rejected at record 00000000000000056788 ⏎ records=56788 names=6111 levels=185 exprs=52605 longest=2372` |
| lean4cobol | lake-parallel | rejected | 1 | 5.79 | `rejected at record 00000000000000636835 ⏎ records=636835 names=45008 levels=228 exprs=581893 longest=1807` |
| lean4cobol | startup | rejected | 1 | 9.54 | `rejected at record 00000000000001068114 ⏎ records=1068114 names=79206 levels=409 exprs=978883 longest=1807` |
| lean4cobol | typeclass-grh | rejected | 1 | 81.5 | `rejected at record 00000000000009135212 ⏎ records=9135212 names=425681 levels=3360 exprs=8642397 longest=1807` |
| lean4cobol | kernel-grh | rejected | 1 | 128 | `rejected at record 00000000000014614482 ⏎ records=14614482 names=537966 levels=6979 exprs=13988976 longest=5009` |
| lean4cobol | linter-grh | rejected | 1 | 100 | `rejected at record 00000000000011270171 ⏎ records=11270171 names=469769 levels=4547 exprs=10726716 longest=1807` |
| lean4cobol | aesop | rejected | 1 | 12.0 | `rejected at record 00000000000001335256 ⏎ records=1335256 names=94256 levels=482 exprs=1229590 longest=1807` |
| lean4cobol | tactics | rejected | 1 | 14.8 | `rejected at record 00000000000001714844 ⏎ records=1714844 names=82408 levels=407 exprs=1622068 longest=1807` |
| metalean-slow | simp | declined | 2 | 1.09 | `total 1819 nested 1 dropped 12 autoParam erased 9 ⏎ line 796: Metalean … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | grind | declined | 2 | 10.3 | `total 5163 nested 1 dropped 45 autoParam erased 43 ⏎ line 7228: Metale … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | omega | declined | 2 | 0.36 | `total 1647 nested 1 dropped 6 autoParam erased 6 ⏎ line 744: Metalean. … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | decide | declined | 2 | 0.08 | `total 353 nested 0 dropped 0 autoParam erased 0 ⏎ line 844: Metalean.F … an.Frontend.Decline.literal) ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | bv-decide | declined | 2 | 3.89 | `total 8991 nested 1 dropped 23 autoParam erased 20 ⏎ line 744: Metalea … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | interpreter | declined | 2 | 0.23 | `total 1828 nested 1 dropped 9 autoParam erased 22 ⏎ line 436: Metalean … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | compiled | declined | 2 | 0.59 | `total 4346 nested 1 dropped 24 autoParam erased 37 ⏎ line 433: Metalea … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | codegen | declined | 2 | 0.48 | `total 3804 nested 1 dropped 42 autoParam erased 40 ⏎ line 2194: Metale … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | wf-recursion | declined | 2 | 1.30 | `Lean.PrefixTreeNode ⏎ Lean.MessageData ⏎ Lean.Elab.InfoTree ⏎ Lean.Language.SnapshotTree ⏎ WF.Rose ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | structural | declined | 2 | 0.88 | `Lean.Json ⏎ Lean.PrefixTreeNode ⏎ Lean.MessageData ⏎ Lean.Elab.InfoTree ⏎ Lean.Language.SnapshotTree ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | deriving | declined | 2 | 1.52 | `Lean.Elab.InfoTree ⏎ Lean.Language.SnapshotTree ⏎ Deriving.Json' ⏎ Deriving.Stmt ⏎ Deriving.Term ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | parser-macro | declined | 2 | 0.22 | `total 2534 nested 1 dropped 1257 autoParam erased 0 ⏎ line 865: Metale … .literal) ⏎ ParserMacro.JVal ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | structures | declined | 2 | 0.12 | `total 1200 nested 0 dropped 0 autoParam erased 0 ⏎ line 823: Metalean. … an.Frontend.Decline.literal) ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | lake-parallel | declined | 2 | 0.76 | `total 12992 nested 1 dropped 26 autoParam erased 23 ⏎ line 823: Metale … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | startup | declined | 2 | 1.22 | `total 13121 nested 1 dropped 96 autoParam erased 210 ⏎ line 855: Metal … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | typeclass-grh | declined | 2 | 9.60 | `total 67310 nested 1 dropped 642 autoParam erased 1196 ⏎ line 406: Met … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | kernel-grh | declined | 2 | 15.0 | `total 84133 nested 1 dropped 561 autoParam erased 1639 ⏎ line 392: Met … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | linter-grh | declined | 2 | 11.7 | `total 72718 nested 1 dropped 267 autoParam erased 1208 ⏎ line 392: Met … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | aesop | declined | 2 | 1.55 | `total 16013 nested 1 dropped 105 autoParam erased 222 ⏎ line 635: Meta … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| metalean-slow | tactics | declined | 2 | 1.78 | `total 13511 nested 1 dropped 96 autoParam erased 210 ⏎ line 366: Metal … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| mini | simp | declined | 2 | 1.45 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | grind | declined | 2 | 0.19 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | omega | declined | 2 | 0.19 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | decide | declined | 2 | 0.06 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | bv-decide | declined | 2 | 0.13 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | interpreter | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | compiled | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | codegen | declined | 2 | 0.08 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | wf-recursion | declined | 2 | 0.09 | `Declinig to handle due to parse error: ⏎ Mutual inductive ''WF.Generated.G.S0 not supported` |
| mini | structural | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | deriving | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | parser-macro | declined | 2 | 0.07 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | structures | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | lake-parallel | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | startup | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | typeclass-grh | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | kernel-grh | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | linter-grh | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | aesop | declined | 2 | 0.06 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| mini | tactics | declined | 2 | 0.05 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| overfull | simp | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | grind | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | omega | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | decide | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | bv-decide | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | interpreter | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | compiled | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | codegen | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | wf-recursion | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | structural | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | deriving | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | parser-macro | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | structures | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | lake-parallel | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | startup | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | typeclass-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | kernel-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | linter-grh | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | aesop | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| overfull | tactics | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |

</details>

<!-- kernels-lts:begin -->
### A computation-heavy proof: Left to Solve's arxiv-2609.15081

One more export, from outside the suite: the proof that `212 ≤ χ(B_211)` from
[Left to Solve](https://github.com/lefttosolve2/open-math-agents) (`proofs/arxiv-2609.15081.lean`
at `1789ce62`), whose 77 `decide` steps keep Lean's kernel busy for about 19 minutes. It was
compiled with Lean v4.33.1 against formal-conjectures `9097e2f9` (Mathlib `0df444a`), with the
statement file `statements/arxiv-2609.15081.lean` staged in it as the library module
`OMAStatements.S_arxiv_2609_15081`; compiling the proof took 1240 s. It was exported with
lean4export at `15f6055`, the last version for Lean v4.33 (which ships no `leanexport`), by
`lean-bench kernels export-module`: the 7 non-internal constants of the proof's module and their
dependency closure, 33,064 declarations, 192 MB (SHA-256 `56c79efe8fc6c4f9…`, see
[`kernels/exports-lts.json`](kernels/exports-lts.json)).

The official checker (v4.35.0's `leanchecker`) ran on M4 only, with a timeout of 3600 s, and
took 1136 s. Every other checker ran on the machine where it ran the suite, with a timeout of
600 s, about half of the official checker's time, so a timeout here means more than half of the
official checker's time. The ratios are relative to the official run on M4.

| Checker | Language | Threads declared | CPU ÷ wall | Machine | Accepted | Not accepted | Instructions ÷ official (geo. mean) | Wall ÷ official (geo. mean) | Instructions (G, accepted) | Wall (s, accepted) | Peak RSS (MiB) |
|---|---|--:|--:|---|--:|---|--:|--:|--:|--:|--:|
| nano-lean | Rust | 4 | 3.5 | M1 | 1/1 |  | 0.073 | 0.020 | 354 | 22.3 | 2812 |
| gruszka | Rust | 4 | 4.0 | M2 | 1/1 |  | 0.090 | 0.019 | 439 | 21.4 | 1258 |
| alien | Common Lisp | 1 | 1.0 | M1 | 1/1 |  | 0.11 | 0.12 | 549 | 135 | 11222 |
| logos-kernel | Rust | 1 | 1.0 | M1 | 1/1 |  | 0.19 | 0.30 | 902 | 340 | 13878 |
| nanoclo | Rust | 1 | 3.9 | M1 | 1/1 |  | 0.20 | 0.049 | 992 | 56.1 | 2950 |
| pestka | Aver | 4 | 3.9 | M1 | 1/1 |  | 0.21 | 0.047 | 1036 | 53.0 | 937 |
| kefir | Rust | 1 | 1.0 | M1 | 1/1 |  | 0.27 | 0.23 | 1311 | 256 | 567 |
| sokonanoda | Rust | 1 | 2.9 | M3 | 1/1 |  | 0.28 | 0.16 | 1362 | 187 | 17856 |
| lazylean | C++ | 4 | 4.0 | M3 | 1/1 |  | 0.28 | 0.065 | 1375 | 73.8 | 761 |
| mathgraph | Rust | 2 | 1.5 | M1 | 1/1 |  | 0.28 | 0.32 | 1386 | 368 | 18561 |
| tenet-jvm | Java | 1 | 1.2 | M3 | 1/1 |  | 0.40 | 0.44 | 1962 | 501 | 26636 |
| kefir-wasm | Rust | 1 | 1.0 | M3 | 1/1 |  | 0.44 | 0.36 | 2131 | 411 | 956 |
| con-ron | Rust | 4 | 3.9 | M2 | 1/1 |  | 0.55 | 0.12 | 2675 | 139 | 4868 |
| nanoclo-fortran | Fortran | 4 | 3.9 | M4 | 1/1 |  | 0.60 | 0.21 | 2898 | 244 | 16313 |
| rpylean | RPython | 1 | 16.2 | M1 | 1/1 |  | 0.67 | 0.030 | 3245 | 34.3 | 1761 |
| con-ron-stream | Rust | 4 | 3.9 | M4 | 1/1 |  | 0.68 | 0.17 | 3312 | 196 | 3489 |
| pestka-wasm | Aver | 1 | 1.6 | M3 | 1/1 |  | 0.68 | 0.31 | 3316 | 357 | 2940 |
| nanobruijn | Rust | 1 | 3.9 | M4 | 1/1 |  | 0.73 | 0.25 | 3546 | 287 | 5589 |
| con-agua | x86 assembly | 4 | 3.9 | M4 | 1/1 |  | 0.77 | 0.17 | 3749 | 190 | 5735 |
| nanoda | Rust | 1 | 3.9 | M2 | 1/1 |  | 0.78 | 0.24 | 3818 | 275 | 3964 |
| con-leche | Lean | 4 | 3.9 | M3 | 1/1 |  | 0.96 | 0.25 | 4665 | 287 | 4082 |
| official | C++ | 1 | 1.0 | M4 | 1/1 |  | 1.00 | 1.00 | 4869 | 1136 | 1881 |
| metalean-fast | Lean | 8 | 7.6 | M2 | 1/1 |  | 2.20 | 0.32 | 10700 | 369 | 9924 |
| canonical-min | Lean | 1 | – | M1 | 0/1 | 1 declined | – | – | – | – | – |
| eink0rn | Haskell | 8 | – | M2 | 0/1 | 1 timeout | – | – | – | – | – |
| evmlean | Solidity | 1 | – | M4 | 0/1 | 1 declined | – | – | – | – | – |
| ind-models | Lean | 1 | – | M4 | 0/1 | 1 timeout | – | – | – | – | – |
| kiota | Rust | 1 | – | M2 | 0/1 | 1 declined | – | – | – | – | – |
| lake-check | C++ | 1 | – | M2 | 0/1 | 1 timeout | – | – | – | – | – |
| lake-check-paranoid | C++ | 1 | – | M1 | 0/1 | 1 timeout | – | – | – | – | – |
| lean4cobol | COBOL | 1 | – | M2 | 0/1 | 1 timeout | – | – | – | – | – |
| lean4lean | Lean | 1 | – | M4 | 0/1 | 1 rejected | – | – | – | – | – |
| metalean-slow | Lean | 1 | – | M2 | 0/1 | 1 declined | – | – | – | – | – |
| mini | Lean | 1 | – | M2 | 0/1 | 1 declined | – | – | – | – | – |
| official-nightly | C++ | 1 | – | M4 | 0/1 | 1 timeout | – | – | – | – | – |
| official-paranoid | C++ | 1 | – | M3 | 0/1 | 1 timeout | – | – | – | – | – |
| overfull | TeX | 1 | – | M3 | 0/1 | 1 timeout | – | – | – | – | – |
| oxilean | Rust | 1 | – | M2 | 0/1 | 1 declined | – | – | – | – | – |
| tenet | C# | 4 | – | M4 | 0/1 | 1 rejected | – | – | – | – | – |
| tenet-hs | Haskell | 1 | – | M3 | 0/1 | 1 timeout | – | – | – | – | – |
| vow-lean-kernel | Vow | 1 | – | M1 | 0/1 | 1 timeout | – | – | – | – | – |

22 checkers accept the proof besides the official checker, all of them in less time. The
evaluation based ones gain the most: `gruszka` (21 s) and `nano-lean` (22 s) check it about 50
times faster than the official checker with 0.07–0.09× its instructions, `rpylean` takes 34 s
(keeping 16 cores busy), `pestka` 53 s, `nanoclo` 56 s, `lazylean` 74 s, and `alien`, on one
thread, 135 s with 0.11× the instructions. `sokonanoda` and `mathgraph` need about 0.28× the
instructions but take 3 and 6 minutes, with a peak memory of 17–18 GB. `tenet` runs out of stack
on `searchAfterSeven_spec` and reports it as a rejection. `lean4lean`'s rejection is a version
mismatch, not a kernel verdict: lean4lean checks the prelude against the Lean it is built with,
and this export's prelude is that of Lean v4.33.1 (`unknown constant 'Bool.Reflects'`). `kiota`
declines a `Nat` literal of more than 256 bits. `oxilean` declines (9 declarations
over its budget), and so do `canonical-min`, `evmlean`, `mini` and `metalean-slow`. The official
checker's own variants (`official-nightly`, `official-paranoid`, `lake check` with and without
`--paranoid`), `ind-models`, `tenet-hs`, `eink0rn` and `lean4cobol` take more than 600 s, and
`overfull` and `vow-lean-kernel` stop at their own limit of 30 s.

<details><summary>Every run that did not end in an acceptance, with the end of the checker's output</summary>

| Checker | Program | Status | Exit | Wall (s) | Output |
|---|---|---|--:|--:|---|
| canonical-min | arxiv-2609.15081 | declined | 2 | 7.15 | `Declined: unsupported declaration kind for _private.OMAProofs.Arxiv_2609_15081.0.OMA.RainbowCascade.Entry` |
| eink0rn | arxiv-2609.15081 | timeout | -9 | 601 | `Killed after exceeding the timeout of 10.0 min.` |
| evmlean | arxiv-2609.15081 | declined | 2 | 0.99 | `evmlean: export exceeds EVMLEAN_MAX_BYTES=512000; declining` |
| ind-models | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min.` |
| kiota | arxiv-2609.15081 | declined | 2 | 186 | `INTERN_CALLS 200000000 nodes=9146506 ⏎ [decl #32000] theorem _private. … .0.OMA.RainbowCascade.searchAfterEleven_complete] Nat literal countdown from a literal over 256 bits` |
| lake-check | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min. ⏎ Running Lean default kernel on solution` |
| lake-check-paranoid | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min. ⏎ Running Lean paranoid kernel on solution` |
| lean4cobol | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min.` |
| lean4lean | arxiv-2609.15081 | rejected | 1 | 5.32 | `uncaught exception: at Nat.mod: (kernel) unknown constant 'Bool.Reflects'` |
| metalean-slow | arxiv-2609.15081 | declined | 2 | 5.12 | `total 33064 nested 1 dropped 83 autoParam erased 488 ⏎ line 3073: Meta … cline.literal) ⏎ Lean.Syntax ⏎ Metalean.Frontend.Failure.decline (Metalean.Frontend.Decline.literal)` |
| mini | arxiv-2609.15081 | declined | 2 | 0.07 | `Declinig to handle due to parse error: ⏎ The mini kernel does not support nat literals larger than 10` |
| official-nightly | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min.` |
| official-paranoid | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min.` |
| overfull | arxiv-2609.15081 | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |
| oxilean | arxiv-2609.15081 | declined | 2 | 555 | `33055 verified · 9 unsupported · 0 rejected` |
| tenet | arxiv-2609.15081 | rejected | 1 | 247 | `FAIL thm _private.OMAProofs.Arxiv_2609_15081.0.OMA.RainbowCascade.sear … ction is running away) ⏎ FAILED: 33063 checked, 1 failed, 0 skipped, 34643 constants, 246.0s, 4 jobs` |
| tenet-hs | arxiv-2609.15081 | timeout | -9 | 600 | `Killed after exceeding the timeout of 10.0 min.` |
| vow-lean-kernel | arxiv-2609.15081 | timeout | -9 | 30.0 | `Killed after exceeding the timeout of 30.0 s.` |

</details>

The raw results are in [`results/kernels-lts-2026-12-07.json`](results/kernels-lts-2026-12-07.json).
<!-- kernels-lts:end -->

### The checkers

- **nano-lean** (Rust): [sdiehl/nano-lean](https://github.com/sdiehl/nano-lean) at `c0b4239` — A parallel Lean 4 kernel written in Rust using hash-consing and de Bruijn indices.
- **gruszka** (Rust): [jasisz/gruszka](https://github.com/jasisz/gruszka) at `1eb4f7e` — **Gruszka** is a Lean 4 kernel written in Rust.
- **alien** (Common Lisp): [tani/alien](https://github.com/tani/alien) at `13cd627` — Alien is an independent Lean 4 kernel checker written in Common Lisp, using normalization by evaluation.
- **rpylean** (RPython): [Julian/rpylean](https://github.com/Julian/rpylean) at `6407dda` — **rpylean** - A Lean type checker written in (R)Python.
- **pestka** (Aver): [jasisz/pestka](https://github.com/jasisz/pestka) at `667826b` — **Pestka** is a type checker for Lean 4 exports written in [Aver](https://github.com/jasisz/aver), a statically typed language designed for AI to write and humans to review, which compiles to Rust.
- **lazylean** (C++): [corun1024/lazylean](https://github.com/corun1024/lazylean) at `68c66fa` — **lazylean** — a Lean 4 kernel in C++ whose reduction engine is a lazy abstract machine in the style of the Coq kernel's `cClosure`, rather than Lean's substitution-based `whnf`.
- **nanoda** (Rust): [ammkrn/nanoda_lib](https://github.com/ammkrn/nanoda_lib) at `7aa17cf` — **Nanoda** - An alternative Lean 4 kernel implementation in Rust.
- **nanobruijn** (Rust): [nomeata/nanobruijn](https://github.com/nomeata/nanobruijn) at `2712fa6` — **Nanobruijn** - An experimental Lean 4 kernel using pure de Bruijn indices.
- **eink0rn** (Haskell): [Timeroot/eink0rn](https://github.com/Timeroot/eink0rn) at `ca5c1d2` — **eink0rn** — a Lean 4 kernel in Haskell, written clean-room, that normalises the surface language away before checking anything.
- **official-nightly** (C++): Lean nightly-2026-11-14 — The official Lean 4 kernel checker implementation (nightly release).
- **pestka-wasm** (Aver): [jasisz/pestka](https://github.com/jasisz/pestka) at `667826b` — **pestka-wasm** is the [Pestka](https://github.com/jasisz/pestka) kernel as WebAssembly.
- **official** (C++): Lean v4.35.0 — The official Lean 4 kernel checker implementation.
- **tenet-hs** (Haskell): [keithadler/tenet-hs](https://github.com/keithadler/tenet-hs) at `cbe7855` — [**tenet-hs**](https://github.com/keithadler/tenet-hs) is an independent implementation of the Lean 4 kernel in Haskell, written from the type theory and the reference kernel's behavior rather than translated from it.
- **tenet-jvm** (Java): [keithadler/tenet-jvm](https://github.com/keithadler/tenet-jvm) at `030f734` — [**tenet-jvm**](https://github.com/keithadler/tenet-jvm) is an independent implementation of the Lean 4 kernel in Java, written from the type theory and the reference kernel's behavior rather than translated from it.
- **official-paranoid** (C++, added for lean-bench): Lean v4.35.0 — The official Lean 4 kernel checker built with a hardened allocator (`leanchecker-paranoid`, shipped with Lean v4.35.0).
- **tenet** (C#): [keithadler/tenet](https://github.com/keithadler/tenet) at `5046488` — [**Tenet**](https://github.com/keithadler/tenet) is an independent implementation of the Lean 4 kernel in C# on .NET, written from the type theory and the reference kernel's behavior rather than translated from it.
- **ind-models** (Lean): [nomeata/lean-inductive-models](https://github.com/nomeata/lean-inductive-models) at `86caadd` — [**lean-inductive-models**](https://github.com/nomeata/lean-inductive-models) is a Lean 4 NDJSON-to-NDJSON filter and standalone model checker.
- **metalean-fast** (Lean): [intgrah/metalean](https://github.com/intgrah/metalean) at `cc8ccb6` — Verified typechecker with some effort made to make performance viable.
- **mathgraph** (Rust): [metalogiclabs/mathgraph-lean-kernel](https://github.com/metalogiclabs/mathgraph-lean-kernel) at `bc704ee` — MathGraph's Lean checker is a testbed for verifier-preserving checker development.
- **sokonanoda** (Rust): [intgrah/sokonanoda](https://github.com/intgrah/sokonanoda) at `9a021b6` — sokonanoda: conversion checking uses closures.
- **kefir** (Rust): [dmitrykorolev/kefir](https://github.com/dmitrykorolev/kefir) at `6544873` — **K**ernel **E**nforcing **F**ormal **I**nference **R**ules — an independent external proof checker for Lean 4, in Rust, built for low peak memory.
- **kefir-wasm** (Rust): [dmitrykorolev/kefir](https://github.com/dmitrykorolev/kefir) at `6544873` — **kefir-wasm** is the [kefir](https://github.com/dmitrykorolev/kefir) checker built for `wasm32-wasip1` from the same Rust source and commit as the `kefir` entry, and run under Node's WASI on V8.
- **lean4lean** (Lean): [digama0/lean4lean](https://github.com/digama0/lean4lean) at `932afa1` — [**Lean4Lean**](https://github.com/digama0/lean4lean/) is an implementation of the Lean 4 kernel written in (mostly) pure Lean 4.
- **nanoclo** (Rust): [sgraf812/nanoclo](https://github.com/sgraf812/nanoclo) at `b8cefd0` — **nanoclo** — a Lean 4 kernel based on *delayed substitutions*.
- **con-ron** (Rust): [leanprover/con-ron](https://github.com/leanprover/con-ron) at `88739d4` — [**con-ron**](https://github.com/leanprover/con-ron) is [con-leche](https://github.com/leanprover/con-leche) ported to Rust: the same checking algorithm, but with its own term representation — expressions are hash-consed into per-constructor arrays and named by 32-bit handles, with a persistent…
- **con-ron-stream** (Rust): [liaoliaojun/con-ron](https://github.com/liaoliaojun/con-ron) at `92e8450` — [con-ron-stream](https://github.com/liaoliaojun/con-ron/tree/feat/con-ron-stream) is an experimental disk-backed driver for con-ron.
- **con-agua** (x86 assembly): [leanprover/con-agua](https://github.com/leanprover/con-agua) at `104d9cb` — [**con-agua**](https://github.com/leanprover/con-agua) is [con-leche](https://github.com/leanprover/con-leche) reimplemented at the level of x86-64 assembly: a close clone of [con-ron](https://github.com/leanprover/con-ron)'s checker, written in a small first-order language, compiled by a verified…
- **con-leche** (Lean): [leanprover/con-leche](https://github.com/leanprover/con-leche) at `ac26ce1` — [**con-leche**](https://github.com/leanprover/con-leche) is an external Lean checker with a consistency proof: if it accepts a set of declarations, then they have a model in set theory (ZFC with enough inaccessibles) — one set per constant under which every constant is a member of its type — and in…
- **kiota** (Rust): [sankalpsthakur/kiota](https://github.com/sankalpsthakur/kiota) at `f7c0960` — **kiota** — a from-scratch Lean 4 kernel in Rust that re-derives K-likeness and ι instead of trusting those export fields.
- **nanoclo-fortran** (Fortran): [kim-em/nanoclo-fortran](https://github.com/kim-em/nanoclo-fortran) at `b3a13ef` — Fortran 2018 translation of nanoclo's delayed-substitution Lean 4 kernel.
- **lake-check** (C++, added for lean-bench): Lean v4.35.0 — `lake check --from-export` (Lean v4.35.0): the official kernel in a bubblewrap sandbox, plus a check that only the three standard axioms are used.
- **oxilean** (Rust, added for lean-bench): [cool-japan/oxilean](https://github.com/cool-japan/oxilean) 0.1.6 — OxiLean's `oxilean-verify` (https://github.com/cool-japan/oxilean), an independent Lean 4 proof checker in Rust, built from crates.io.
- **lake-check-paranoid** (C++, added for lean-bench): Lean v4.35.0 — `lake check --from-export --paranoid` (Lean v4.35.0): the official kernel, its hardened build, and the lean4lean, nanoda, con-leche and con-ron bundled with Lean, all of which must accept.
- **logos-kernel** (Rust): [Brahmastra-Labs/logicaffeine](https://github.com/Brahmastra-Labs/logicaffeine) at `1e6ad5b` — **logos-kernel** — the kernel core of [LOGOS](https://logicaffeine.com), a Lean 4 checker in Rust.
- **vow-lean-kernel** (Vow): [pmatos/vow-lean-kernel](https://github.com/pmatos/vow-lean-kernel) at `da68038` — A Lean 4 kernel (proof checker) written in [**Vow**](https://github.com/vow-lang/vow), a young systems language.
- **canonical-min** (Lean): [FrederickPu/Canonical-min](https://github.com/FrederickPu/Canonical-min) at `0acb45d` — Canonical-min is a minimal inhabitation solver and type checker for dependent type theory.
- **evmlean** (Solidity): [FawadHa1der/evm_proof_checker](https://github.com/FawadHa1der/evm_proof_checker) at `7157f68` — A Lean 4 kernel implemented in Solidity and executed on the Ethereum Virtual Machine.
- **lean4cobol** (COBOL): [kim-em/lean4cobol](https://github.com/kim-em/lean4cobol.git) at `d2e7b79` — A GnuCOBOL 3.2 port of lean4lean's executable kernel.
- **metalean-slow** (Lean): [intgrah/metalean](https://github.com/intgrah/metalean) at `cc8ccb6` — Verified typechecker designed for algorithmic simplicity over speed.
- **mini** (Lean): [nomeata/lean-mini-kernel](https://github.com/nomeata/lean-mini-kernel) at `3a88e8c` — A small, naive and incomplete implementation of a Lean kernel from scratch.
- **overfull** (TeX): [kim-em/overfull](https://github.com/kim-em/overfull) at `b275736` — A Lean kernel checker in plain TeX.

### The arena's own numbers on Mathlib

For context, the whole of Mathlib (Lean v4.36.0, a 5.9 GB export) as measured by the arena's CI
on 2026-12-06 07:51:16 UTC (arena commit `992179410db7959a6fa98dc5eb4c3a9af21a8184`, from
[`results.json`](https://arena.lean-lang.org/results.json); a copy of these results is in
[`results/arena-mathlib-2026-12-06.json`](results/arena-mathlib-2026-12-06.json)). The arena runs
on other machines, with a timeout of 4120 s for this test, so its times are not comparable with
the tables above:

| Checker | Status | Wall (s) | CPU (s) | Instructions (G) | Peak RSS (MiB) | Run on |
|---|---|--:|--:|--:|--:|---|
| gruszka | accepted | 24.9 | 87.8 | 476 | 1916 | 2026-12-03 |
| nano-lean | accepted | 33.6 | 110 | 375 | 5147 | 2026-12-06 |
| sokonanoda | accepted | 46.3 | 155 | 527 | 5071 | 2026-11-22 |
| rpylean | accepted | 62.3 | 281 | 538 | 4182 | 2026-12-02 |
| mathgraph | accepted | 76.6 | 146 | 524 | 4753 | 2026-11-26 |
| con-ron-stream | accepted | 108 | 368 | 3490 | 3585 | 2026-11-26 |
| alien | accepted | 119 | 117 | 340 | 10953 | 2026-12-06 |
| pestka | accepted | 139 | 476 | 1494 | 3576 | 2026-12-03 |
| con-ron | accepted | 172 | 448 | 3440 | 4197 | 2026-11-30 |
| con-leche | accepted | 187 | 735 | 6096 | 4992 | 2026-11-30 |
| nanoclo | accepted | 200 | 658 | 3011 | 7581 | 2026-11-22 |
| kefir | accepted | 255 | 255 | 1801 | 2511 | 2026-11-28 |
| con-agua | accepted | 276 | 931 | 3928 | 11575 | 2026-11-30 |
| eink0rn | accepted | 289 | 1708 | 10611 | 13759 | 2026-11-22 |
| kefir-wasm | accepted | 294 | 295 | 2405 | 2753 | 2026-11-28 |
| nanobruijn | accepted | 312 | 973 | 4705 | 7013 | 2026-11-22 |
| nanoda | accepted | 355 | 1202 | 5773 | 6077 | 2026-11-30 |
| tenet | accepted | 541 | 2677 | 17052 | 11722 | 2026-11-22 |
| pestka-wasm | accepted | 716 | 1213 | 6884 | 10035 | 2026-12-03 |
| tenet-jvm | accepted | 1221 | 1362 | 7566 | 12433 | 2026-11-24 |
| ind-models | accepted | 1302 | 1302 | 12942 | 6155 | 2026-11-22 |
| official-nightly | accepted | 1892 | 1891 | 9815 | 10146 | 2026-11-22 |
| lean4lean | accepted | 1938 | 1937 | 14543 | 10141 | 2026-11-22 |
| official | accepted | 2234 | 2234 | 12095 | 10142 | 2026-11-22 |
| tenet-hs | accepted | 2497 | 2503 | 19273 | 11765 | 2026-11-22 |
| kiota | accepted | 2961 | 2960 | 13246 | 6425 | 2026-11-26 |
| canonical-min | rejected | 151 | 150 | 2094 | 12526 | 2026-11-22 |
| evmlean | declined | – | – | – | – | 2026-11-22 |
| lazylean | timeout | 3600 | – | – | – | 2026-11-22 |
| lean4cobol | declined | – | – | – | – | 2026-11-22 |
| logos-kernel | declined | 13.4 | 12.9 | 19.5 | 4939 | 2026-11-22 |
| metalean-fast | rejected | 198 | 601 | 4493 | 3837 | 2026-11-22 |
| metalean-slow | declined | 90.3 | 89.5 | 1421 | 2271 | 2026-11-22 |
| mini | declined | – | – | – | – | 2026-11-22 |
| nanoclo-fortran | error | 377 | 1152 | 3978 | 14951 | 2026-11-22 |
| overfull | timeout | 30.0 | – | – | – | 2026-11-22 |
| vow-lean-kernel | timeout | 30.0 | – | – | – | 2026-11-22 |

### Reproducing

From the root of this repository, with [Nix](https://nixos.org) for the arena's development
shell (`elan`, Rust, GHC, .NET, a JDK, Node, TeX, …):

```sh
cargo build --release --manifest-path runner/Cargo.toml
LB=$PWD/runner/target/release/lean-bench
$LB setup --toolchain v4.35.0 --filter mathlib/            # Mathlib, for the Mathlib programs
$LB kernels export --toolchain v4.35.0 --out-dir exports   # writes exports/*.ndjson and exports/exports.json
git clone https://github.com/leanprover/lean-kernel-arena arena && cd arena
git checkout 992179410db7959a6fa98dc5eb4c3a9af21a8184 && cp ../kernels/checkers/*.yaml checkers/
nix develop -c ./lka.py build-checker                      # all checkers (or one name or glob)
# a first official run gives the timeouts of the tests
$LB --suite .. kernels arena-tests --exports ../exports --arena . --min-timeout 3600
nix develop -c ./lka.py build-test 'lean-bench/*'
nix develop -c ./lka.py run --checker official --test 'lean-bench/*'
$LB --suite .. kernels arena-tests --exports ../exports --arena . --official-results _results
nix develop -c ./lka.py build-test 'lean-bench/*'
nix develop -c ./lka.py run --checker <checker> --test 'lean-bench/*'   # for each checker
$LB kernels collect --arena . --exports ../exports/exports.json --machine-id M1 --out kernels-M1.json
$LB kernels merge --out kernels.json kernels-M*.json       # results of several machines
```

The tables of this section are generated from the committed results, so they can be
regenerated, and a new result file shown the same way:

```sh
$LB kernels table results/kernels-2026-12-07.json --arena-results results/arena-mathlib-2026-12-06.json \
  --template kernels/README.template.md --readme README.md
$LB kernels table results/kernels-lts-2026-12-07.json --reference-machine M4 \
  --template kernels/README-lts.template.md --readme README.md --marker kernels-lts
```

The raw results, with every run's status, exit code, wall and CPU time, instructions, peak RSS
and, when it did not accept, the end of the checker's output, are in
[`results/kernels-2026-12-07.json`](results/kernels-2026-12-07.json).
<!-- kernels:end -->

## License

Apache License 2.0 ([LICENSE](LICENSE)). The programs include files from the Lean 4 repository
and from grh-lean, both under the Apache License 2.0; [NOTICE](NOTICE) lists them and what was
changed.
