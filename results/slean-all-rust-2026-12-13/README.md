# slean all-Rust PGO against stock v4.36.0 (Dec 13 2026, morning)

The 20-program v2 scorecard again, a day after [Gate 0's](../slean-all-rust/README.md). It runs
[slean](https://github.com/vjeux/slean) `main` at `67ff025af`, which now links none of the
compiled code of Lean, Lake or LeanExport: Lake's last compiled modules were swapped
(`dad983c10`), and the default link dropped Lake's archives and the hybrid build (`75d0f390b`).
Both toolchains ran interleaved in one run, alternating order, three runs each; the best run is
reported.

- [`v4.36.0.json`](v4.36.0.json): `leanprover/lean4:v4.36.0` (commit `611c117bfaf7`), the
  official release.
- [`slean-pgo-67ff025af.json`](slean-pgo-67ff025af.json): slean `main` at `67ff025af`, built
  with `cargo xtask slean --pgo`, the profile-guided release build. Its `slean-build.json` says
  `"link": "all-rust"`; the binary links Init's and Std's compiled code and nothing else of
  Lean's. Every ported declaration is on by default since the Phase 1B flip (`cargo xtask
  perf-ports`: 0 held, 0 pending), so no `perf-ports` step is needed.
  Its `lean --version` and githash are v4.36.0's on purpose: it reads the release's `.olean`
  files, Mathlib's included.
- [`v4.36.0-search-tree.json`](v4.36.0-search-tree.json) and
  [`slean-pgo-67ff025af-search-tree.json`](slean-pgo-67ff025af-search-tree.json): the two
  `search/` programs again with `LEAN_BENCH_SNAPSHOT_MODE=tree`. The main run uses the default,
  `holes`. Stock Lean advertises no snapshot RPC, so it runs the edits in both.
- [`slean-pgo-vs-v4.36.0.json`](slean-pgo-vs-v4.36.0.json),
  [`slean-pgo-vs-v4.36.0-search-tree.json`](slean-pgo-vs-v4.36.0-search-tree.json) and
  [`slean-pgo-67ff025af-vs-94fe2194a.json`](slean-pgo-67ff025af-vs-94fe2194a.json): the
  comparisons below, as written by `lean-bench compare --json`. The last compares this slean with
  the previous scorecard's.

Machine E: AMD EPYC (Genoa) KVM virtual machine, 30 vCPUs, 78 GiB, CentOS Stream 9, Linux
6.16, btrfs, the same machine as the previous scorecard. It is a shared development machine.
Its four other users agreed to a window (06:44-07:08 PT) and ran nothing heavy during it: one
paused its build with SIGSTOP. Load average fell from 12.7 at the start to 6.0 at the end.

```sh
lean-bench setup --toolchain leanprover/lean4:v4.36.0 --toolchain <slean-pgo-67ff025af> \
  --label v4.36.0 --label slean-pgo-67ff025af --mathlib-from leanprover/lean4:v4.36.0
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <slean-pgo-67ff025af> \
  --label v4.36.0 --label slean-pgo-67ff025af --mathlib-from leanprover/lean4:v4.36.0 \
  --runs 3 --machine-id E --out-dir results/slean-all-rust-2026-12-13
LEAN_BENCH_SNAPSHOT_MODE=tree lean-bench run <same toolchains> --filter search/ \
  --label v4.36.0-search-tree --label slean-pgo-67ff025af-search-tree ...
lean-bench compare results/slean-all-rust-2026-12-13/v4.36.0.json \
  results/slean-all-rust-2026-12-13/slean-pgo-67ff025af.json
```

```
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                   category        base s    other s   time x   base MiB  other MiB    rss x
core/simp                   tactics          16.01       7.35    0.459        790        571    0.723
core/grind                  tactics          25.26      15.19    0.602       1574       1336    0.849
core/bv-lrat                tactics          10.71       6.16    0.575        914        481    0.527
core/bv-sat                 tactics          15.65      10.76    0.687        865        511    0.591
core/parser-macro           elaboration      18.68      11.66    0.624       1182        854    0.723
core/recursion-match        elaboration      24.62      15.31    0.622       1923       1185    0.616
core/pretty-print           elaboration       4.98       3.17    0.638       1623        773    0.476
core/structures             elaboration      11.87       6.39    0.538        531        355    0.668
core/kernel-reduce          kernel           21.03      12.85    0.611        959        805    0.839
core/big-proof              kernel           43.06      10.14    0.235       2479       1647    0.664
core/codegen                compiler         15.63       9.60    0.614        769        703    0.914
core/interpreter            runtime          16.87       1.22    0.072       1743        451    0.259
core/native-runtime         runtime           6.18       6.32    1.022        125        125    1.000
build/lake-parallel         build             2.15       1.76    0.818        334        352    1.056
build/lake-incremental      build             0.83       0.38    0.463        312        318    1.019
incremental/lsp-proof-edit  incremental       3.50       3.37    0.961        611        904    1.479
incremental/cli-proof-edit  incremental      11.07       4.32    0.391        578        436    0.754
search/dsp-portfolio        search            6.56       1.05    0.160        519        412    0.793
search/tactic-tree          search            9.09       1.43    0.157        537        438    0.816
mathlib/startup-tactics     mathlib          10.31       7.69    0.746       8575       7940    0.926

geometric mean per category:
  build        time   0.616  rss   1.037  (2 programs)
  compiler     time   0.614  rss   0.914  (1 program)
  elaboration  time   0.604  rss   0.614  (4 programs)
  incremental  time   0.613  rss   1.056  (2 programs)
  kernel       time   0.379  rss   0.747  (2 programs)
  mathlib      time   0.746  rss   0.926  (1 program)
  runtime      time   0.272  rss   0.509  (2 programs)
  search       time   0.159  rss   0.804  (2 programs)
  tactics      time   0.575  rss   0.661  (4 programs)

geometric mean ratio over 20 programs: time 0.468, peak RSS 0.742
```

With `LEAN_BENCH_SNAPSHOT_MODE=tree`:

```
benchmark             category     base s    other s   time x   base MiB  other MiB    rss x
search/dsp-portfolio  search         6.50       0.36    0.055        513        384    0.747
search/tactic-tree    search         9.18       0.34    0.037        534        404    0.756

geometric mean ratio over 2 programs: time 0.045, peak RSS 0.752
```

Over the 20 programs slean takes 0.468 of the release's time (2.14x faster) and 0.742 of its peak
memory. The previous scorecard (`94fe2194a`, Dec 12 evening) had 0.526 and 0.765. By best run,
19 of the 20 programs are faster than the release. The twentieth, `core/native-runtime` (1.022),
runs the same executable on both toolchains (below), so it cannot differ.

The best of three hides run-to-run spread, which was larger for slean in this window. These of
slean's programs varied by more than 6%: `build/lake-parallel` 23%, `core/recursion-match` 12%,
`core/bv-lrat` 11%, `incremental/lsp-proof-edit` 10%, `core/big-proof` 8%, `core/simp` 7.5%,
`core/kernel-reduce` 7%, `build/lake-incremental` 6%. The release's only such program was `build/lake-parallel`, at 10%.
`mathlib/startup-tactics` reads Mathlib's files from disk on both toolchains: 8,520 and 9,048
major page faults over the three runs, and 56-77% spread. Compared by median run instead of best,
the geometric mean is 0.483. Four programs are then at or above 1: `core/native-runtime` 1.030,
`build/lake-parallel` 1.009, `incremental/lsp-proof-edit` 1.019 and `mathlib/startup-tactics`
1.048. On the last two the CPU time tells more than the wall time: `mathlib/startup-tactics`
used 17-25 s of user time against the release's 68-74 s, and `build/lake-parallel` 15 s against
21-24 s.

Since the previous scorecard (`lean-bench compare` of the two slean files, geometric mean 0.887
for time, 0.973 for peak memory):

- `mathlib/startup-tactics` 1.039 → 0.746 (best run 11.31 → 7.69 s; this row is the noisiest,
  see above).
- `build/lake-parallel` 1.086 → 0.818, peak memory 1.492 → 1.056. Runtime's per-build
  first-sighting for import images (spec 011 FR12, `a7fb9fcf1`) cut the images' cost from
  +11.5% to +0.3% of user instructions, and the lazy imported extension states (FR23) landed
  since too.
- `core/codegen` 0.816 → 0.614, `core/kernel-reduce` 0.767 → 0.611 (its regression of the
  previous scorecard is gone), `core/pretty-print` 0.778 → 0.638, `core/parser-macro` 0.729 →
  0.624, `core/structures` 0.640 → 0.538, `core/recursion-match` 0.720 → 0.622, `core/grind`
  0.691 → 0.602, `core/simp` 0.519 → 0.459.

`core/native-runtime` (1.022: 6.32-6.47 s against the release's 6.18-6.27, user time 2-3% higher)
is not a difference between the toolchains. Its two executables are byte-identical (the same
SHA-256): slean emits the same C for it, and a Lake-built executable links the toolchain's
`lib/lean/libleanrt.a`, which slean's toolchain carries over from the release unchanged, so
slean-rt is not in it at all. The gap follows the file. Right after the window, alternating 3
runs each with the machine loaded again, slean's copy of the executable used 6.29-6.49 s of user
time from either working directory, the release's 6.22-6.23 s, and fresh copies (`cp`) of the
two files 6.16 and 6.19 s. That points at where the kernel placed the file's pages, not at the
code. The previous scorecard had this row at 0.980 the other way. It measures this setup's
floor: about 2-4% between two copies of one program.

Peak memory is higher than the release's on `incremental/lsp-proof-edit` (1.479, about 290 MiB
more), `build/lake-parallel` (1.056) and `build/lake-incremental` (1.019).

`incremental/lsp-proof-edit`'s 1.479 was mostly a leak, found afterwards with cores of the file
worker. Six closures slean built over the plain form of a function that borrows its arguments
(`hygieneInfoFn` among them, on every `(`, tuple and type ascription) leaked one reference per
call. Each leaked parser context held the environment it was parsed in, so the worker kept every
edited version alive: after ~20 edits, 255 of its 364 MiB of live objects hung off 9,436 leaked
contexts. slean `9b5160b2f` fixes it, and its spec 016 FR57 test refuses such closures. With the
fix, the worker's live heap stays flat across edits (165 to 170 MiB over 12 more edits). What still
grows is memory slean-rt's thread heaps keep after use, which the runtime track is purging. The
peak also varied between runs (656-904 MiB, against the release's 608-616) because slean-rt maps
its segments with transparent huge pages. Turning those off evens the peaks but costs 1.11x in
time (`core/big-proof` 3.7x), so they stay. `incremental/lsp-soak` (25 edits, lean-bench v3) now
reports the worker's memory growth directly.
