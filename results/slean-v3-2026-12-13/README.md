# slean against stock Lean v4.36.0 on lean-bench v3 (29 programs), Dec 13 2026

**slean is 1.97x faster by the geometric mean of the 29 programs (time 0.508) and uses 18% less
peak memory (0.823).** On the everyday compilation geometric mean, every program but
`core/interpreter` and the `search/*` and `prover/*` harnesses (25 programs), it is 1.71x faster
(0.586) with 13% less memory (0.868). By the median run instead of the best, the 29-program time
geomean is 0.517. On the 20 programs of this morning's scorecard (`results/slean-all-rust-2026-12-13`,
main 67ff025af), slean got 7% faster again (0.932), mostly `core/big-proof` (10.1 s to 3.3 s).

## Setup

- Machine E (30 cores, 78 GiB), in a quiet window from 11:56 to 12:41 PT: the machine's other
  users stopped everything, load 8 at the start and 14 at the end.
- Toolchains, alternating on every program and run (reversed on even runs), 3 runs, best run:
  - stock `leanprover/lean4:v4.36.0`;
  - slean main `cb149e714` with profile-guided optimization, packaged as a release would be by
    `cargo xtask release build --profile pgo --core-store` under a local tag (`v4.36.0-slean.0.0.0`,
    never published): the stock toolchain's files, slean's binaries, and the Lean core as one
    store that the first run hydrated. Its core module files are byte-identical to stock's.
- `setup/cold-cache-restore` serves, over loopback HTTP at 100 Mbit/s and 30 ms per request,
  stock's Mathlib cache (`~/.cache/mathlib`, 9,117 `.ltar` files) to `lake exe cache get`, and
  for slean a CDN channel for main's format (layout 3) to `lake build` with `SLEAN_CDN`. No
  published channel is in that format yet (the published f6.2 is layout 2, which main no longer
  reads), so the channel was built here with `cargo xtask cdn build` from the stock-built Mathlib
  v4.36.0 workspace (the same `.olean` files) and `cdn publish --mirror`, as perf-db advised.
- Mathlib programs run after two untimed `import Mathlib` per toolchain (the runner's new
  warm-up: slean's first import writes its import image).

## Results

```
benchmark                   category        base s    other s   time x   base MiB  other MiB    rss x
core/simp                   tactics          16.50       7.62    0.462        782        626    0.801
core/grind                  tactics          25.35      14.83    0.585       1560       1303    0.836
core/bv-lrat                tactics          10.96       6.18    0.564        887        469    0.529
core/bv-sat                 tactics          15.46      10.84    0.702        861        498    0.579
core/parser-macro           elaboration      19.66      11.85    0.603       1180        849    0.720
core/recursion-match        elaboration      25.55      15.11    0.591       1915       1172    0.612
core/pretty-print           elaboration       5.12       3.16    0.617       1608        757    0.471
core/structures             elaboration      12.10       6.27    0.519        526        348    0.662
core/kernel-reduce          kernel           21.39      12.93    0.604        957        804    0.840
core/big-proof              kernel           42.93       3.25    0.076       2482       1657    0.668
core/codegen                compiler         16.38       9.60    0.586        769        566    0.736
core/interpreter            runtime          16.62       1.20    0.072       1744        447    0.256
core/native-runtime         runtime           6.22       6.29    1.012        124        124    0.998
build/lake-parallel         build             2.05       1.76    0.858        313        348    1.112
build/lake-incremental      build             0.83       0.35    0.424        302        308    1.023
incremental/lsp-proof-edit  incremental       3.49       3.16    0.907        615        844    1.373
incremental/cli-proof-edit  incremental      11.18       4.23    0.379        572        419    0.733
search/dsp-portfolio        search            6.51       1.04    0.160        520        412    0.794
search/tactic-tree          search            9.24       1.45    0.156        544        437    0.802
mathlib/startup-tactics     mathlib          10.13       7.02    0.693       8612       8691    1.009
core/generated-data-heavy   elaboration      22.23      15.96    0.718       1379       1188    0.861
core/doomed-tc-search       elaboration       6.72       2.47    0.368        802        553    0.690
build/lakefile-lean-custom  build             2.77       2.49    0.899        873        931    1.066
incremental/lsp-soak        incremental      13.16       7.34    0.558        564        515    0.914
prover/repl-multi-client    prover            6.30       6.39    1.013       1933       1465    0.758
mathlib/library-search      mathlib          15.27       9.74    0.638       9531       9339    0.980
build/precompile-tactics    build             5.82       4.64    0.797       1603       1421    0.886
verify/kernel-check         kernel           70.06      40.29    0.575       1068       1107    1.036
setup/cold-cache-restore    setup            60.80      86.17    1.417       2753      11329    4.116

geometric mean per category:
  build        time   0.714  rss   1.018  (4 programs)
  compiler     time   0.586  rss   0.736  (1 program)
  elaboration  time   0.558  rss   0.659  (6 programs)
  incremental  time   0.576  rss   0.972  (3 programs)
  kernel       time   0.298  rss   0.834  (3 programs)
  mathlib      time   0.665  rss   0.994  (2 programs)
  prover       time   1.013  rss   0.758  (1 program)
  runtime      time   0.270  rss   0.506  (2 programs)
  search       time   0.158  rss   0.798  (2 programs)
  setup        time   1.417  rss   4.116  (1 program)
  tactics      time   0.572  rss   0.673  (4 programs)

geometric mean ratio over 29 programs: time 0.508, peak RSS 0.823
everyday compilation geometric mean over 25 programs (all but core/interpreter and the search/prover harnesses): time 0.586, peak RSS 0.868

file worker RSS growth over the edits (end minus start, median run):
  incremental/lsp-proof-edit  base     +25 MiB  other    +134 MiB
  incremental/lsp-soak        base     +18 MiB  other    +121 MiB
```

## Where slean is not ahead

- `setup/cold-cache-restore`: 1.417x the time, 4.1x the memory. slean downloads less (322 MiB
  against 439 MiB) but installs by writing Mathlib's 137,044 module files (`lake`'s process peaks
  at 11.3 GiB doing it), where stock's `cache get` unpacks its archives with `leantar`. The next
  release's format replaces those files with one store that is installed as it is (spec 038);
  this row will show that once a channel in that format exists.
- `incremental/lsp-proof-edit` and `incremental/lsp-soak`: faster (0.907 and 0.558), but the file
  worker holds about 120 MiB more after the edits than after opening the file (stock: about 20
  MiB), and `lsp-proof-edit`'s peak is 1.37x. The parser-context leak that made this grow without
  bound is fixed (slean `9b5160b2f`): the worker's live Lean objects stay flat across edits. What
  remains is memory slean-rt's thread heaps keep: it gives free pages back once a heap has been
  idle for a second, and these edits come back to back.
- `prover/repl-multi-client` (1.013): at parity because both servers waited 200 ms per probe
  before reporting diagnostics (`server.reportDelayMs`, an editor's anti-flicker delay). Without
  it, as lean-bench now runs the harness programs, slean is 0.732 (see the addendum).
- `core/native-runtime` (1.012): both toolchains run the same executable (byte-identical, SHA-256
  `5eff79de…`; slean's toolchain carries the release's runtime library for compiled programs). The
  difference is this setup's noise.
- Peak memory slightly above stock: `build/lake-parallel` (1.112), `build/lakefile-lean-custom`
  (1.066), `verify/kernel-check` (1.036), `build/lake-incremental` (1.023),
  `mathlib/startup-tactics` (1.009).

`verify/kernel-check` (0.575) runs slean's default kernel. kernel-perf's fast path for
`leanchecker` (opt-in, `SLEAN_KERNEL=nbe`, not yet on main) takes it from 70 s to about 4 s on
their machine; it will be measured when it lands.

`slean-pgo-vs-v4.36.0.json` is the `compare --json` of the two files.

## Addendum: `verify/kernel-check` with kernel-perf's fast `leanchecker` (13:01-13:09)

kernel-perf's fast path for `leanchecker` landed after the scorecard (main `553c38fd8`), opt-in
with `SLEAN_KERNEL=nbe` until the oracle has compared its outcomes. Measured the same way (3 runs,
alternating, best run) with slean main `c98edad0c` (profile-guided, a development toolchain, not
release-packaged), on the same machine outside a quiet window (load 19-32):

| `leanchecker --fresh Mathlib.Logic.Relation` | wall (s) | runs | user (s) | peak RSS (MiB) |
|---|--:|---|--:|--:|
| stock v4.36.0 | 72.20 | 72.20, 72.31, 76.30 | 70.2 | 1062 |
| slean, default kernel | 42.68 (0.591) | 42.97, 42.68, 54.99 | 40.8 | 1102 (1.038) |
| slean, `SLEAN_KERNEL=nbe` | **4.01 (0.056)** | 4.01, 4.09, 4.51 | 20.4 | 3657 (3.44) |

The fast path re-checks the 136k declarations of the module's import closure 18x faster than
stock, on all cores, with 3.4x the memory. Its output is byte-identical to stock's (kernel-perf).
`addendum-nbe/` holds the three result files.

## Addendum: the harness programs without the editor's report delay (13:15-13:16)

Lean's file worker waits `server.reportDelayMs` (200 ms by default) after an edit before it reports
diagnostics, so that an editor does not flicker. A program that only checks probes pays it on
every probe: `prover/repl-multi-client` ran at about 210 ms per probe on both toolchains for
about 75 ms of CPU, which is why it was at parity. AI provers do not need the delay, so lean-bench
now passes `-Dserver.reportDelayMs=0` to `lean --server` for `search/dsp-portfolio`,
`search/tactic-tree` and `prover/repl-multi-client`. The editor programs (`incremental/lsp-*`)
keep it, as editors do. With the same two toolchains, 3 runs, alternating (load 9-13):

| program | stock (s) | slean (s) | time x | before (with the delay) |
|---|--:|--:|--:|--:|
| search/dsp-portfolio | 1.32 | 0.32 | 0.242 | 0.160 |
| search/tactic-tree | 9.16 | 1.15 | 0.126 | 0.156 |
| prover/repl-multi-client | 1.38 | 1.01 | 0.732 | 1.013 |

With these three rows replacing the scorecard's, the 29-program geometric mean is 0.506 for time
and 0.827 for peak RSS. The everyday compilation geomean does not include these programs.
`addendum-nodelay/` holds the result files.

## Addendum: `setup/cold-cache-restore` with the published v4.36.0-slean.1.2.0 (15:30-15:50)

The published release v4.36.0-slean.1.2.0 (installed by `elan toolchain install
vjeux/slean:v4.36.0-slean.1.2.0`; its 5,305 files are identical to the install measured) and the
published CDN channel v4.36.0-f6.3, served from a local copy identical to the published one, in
a quiet window, 3 runs, alternating, each run in a memory-capped scope with a fresh cache:

| toolchain | wall (s) | runs | user (s) | peak RSS (MiB) |
|---|--:|---|--:|--:|
| stock v4.36.0 (`lake exe cache get`, `lake build`) | 61.95 | 61.95, 64.82, 62.50 | 74.6 | 2756 |
| slean 1.2.0 out of the box (`SLEAN_CDN`, `lake build`) | 100.59 (1.62x) | 100.59, 101.03, 109.32 | 251.1 | 11344 (4.1x) |
| slean 1.2.0 with `SLEAN_NATIVE_SLEAN=1` | killed | | | over 40 GiB |

Out of the box, 1.2.0 installs by writing Mathlib's module files, like main at noon, which took
86 s (above). With `SLEAN_NATIVE_SLEAN=1`, which installs one store instead, the `lake` process
went past the memory cap twice: 26.8 GiB in a 26 GiB scope, then 41.7 GiB in a 40 GiB scope, with
swap off. The release notes now say so and advise leaving `SLEAN_NATIVE_SLEAN` unset with the CDN.
`addendum-restore-1.2.0/` holds the result files.
