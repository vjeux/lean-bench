# v4.36.0-slean.1.12.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.12.0 is 1.52 times as fast as Lean v4.36.0 (time 0.659, geometric mean). The sum of all of them is 280.6 s against 570.9 s, 2.03 times as fast. 16 of the 67 are slower than stock, by up to 60%. The largest process uses 1.27 times stock's memory.** Processor time is 905 s against 1,634 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.46 times as fast (0.686) and uses 1.30 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.61 | 4.17 | +60% |
| `import-mathlib-first` | 2.58 | 3.87 | +50% |
| `cb-rbmap-library` | 0.82 | 1.15 | +40% |
| `proofs-100` | 3.31 | 4.53 | +37% |
| `cb-parser` | 4.48 | 5.65 | +26% |
| `dsp-portfolio` | 0.92 | 1.11 | +22% |
| `cb-sigma-iterator` | 0.14 | 0.17 | +17% |
| `cb-binarytrees` | 0.90 | 1.02 | +13% |
| `cb-iterators` | 0.04 | 0.04 | +12% |
| `cb-phashmap` | 0.90 | 1.00 | +11% |
| `cb-rbmap-checkpoint` | 2.41 | 2.65 | +10% |
| `cb-liasolver` | 0.34 | 0.36 | +8% |
| `cb-select` | 0.27 | 0.29 | +7% |
| `cb-treemap` | 1.88 | 2.00 | +7% |
| `cb-rbmap` | 0.84 | 0.87 | +4% |
| `cb-const-fold` | 1.41 | 1.42 | +0% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. `cb-iterators` takes 0.04 s.

## Memory

58 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.4 times (1,152 MiB against 338), `kernel-check` 2.7 (2,827 against 1,051), `codegen` 2.5 (1,900 against 766), `precompile-tactics` 2.1 (3,284 against 1,597).

## Against 1.11.0

1.11.0 was measured on the same machine five hours before, on the same 67 benchmarks, and is as fast: 1.53 times stock's speed by geometric mean and 2.04 times by the sum, with 1.30 times its memory. Two benchmarks are slower for a reason: `parser-macro` (7.5 s, now 10.9) executes 26% more instructions, and `codegen` (8.4 s, now 9.1) 10% more. `cb-binarytrees` and the `cb-rbmap` programs execute 6 to 9% more: where Lean's compiler left an alternative of a `match` out, a program checks now that it isn't the one asked for (vjeux/slean#45). `big-proof` (13.30 s, now 10.83) executes as many as before: that difference is one run's.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: a Linux release archive of 1.12.0 (commit `beded541e1`, PGO build, SHA-256 `9a0dd0f908d67f100a5e18ed2454a424a606fb54a744709768276b365ce90c4f`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache. The published archive, `slean-4.36.0-slean.1.12.0-linux.tar.zst` (commit `dceaee02a1`, SHA-256 `60698f99702d2ebba7ce2a8226c4ba6bf0ea8030e72ef0187cee84e572a36c39`), was built an hour later with the same profile, for a function that was missing on Windows and macOS. On eleven of the benchmarks it executes the same number of instructions, to 0.1%.
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket, of which the container may use 174.
  - Memory: the host has 251 GiB; the container has a soft limit of 100 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 8.2 to 25.5 by the minute (median 12.2, 19 samples, the benchmarks' own threads included), 9.6 before the start.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. Every `.olean`, `.olean.server` and `.olean.private` file is identical on the two sides (SHA-256). The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first and slean right after it. The second of two runs measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.
- **How much one run says.** Three rounds on the same machine earlier the same day, with a candidate of 1.10.0, gave 1.52 times by geometric mean and 15 of 66 slower. `import-mathlib` was 30%, 34% and 68% slower there.

```sh
# December 23, 2026, 22:26 to 22:45 UTC
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.12.0>@SLEAN_CDN=0 --label slean-1.12.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.12.0.json --json compare.json > compare.txt
```

It ran in three parts (all but Mathlib's, Mathlib's, `prog-cedar-authorize`), which `lean-bench merge` put together.

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.90       6.60    0.606        906       1252    1.382
bv-sat                   tactics          15.95      11.61    0.728        869       1254    1.443
grind                    tactics          27.53       9.33    0.339       1571       1037    0.660
simp                     tactics          17.72       5.09    0.287        789       1077    1.364
doomed-tc-search         elaboration       5.83       2.51    0.431        863        878    1.018
generated-data-heavy     elaboration      24.29      17.38    0.716       1369       1675    1.224
parser-macro             elaboration      23.65      10.87    0.460       1183       1183    1.000
pretty-print             elaboration       5.47       3.60    0.658       1618       2000    1.236
recursion-match          elaboration      26.13      16.02    0.613       1928       2300    1.193
structures               elaboration      14.18       3.79    0.267        523        719    1.375
big-proof                kernel           43.00      10.83    0.252       2557       2697    1.055
kernel-check             kernel           73.19       4.14    0.057       1051       2827    2.689
kernel-reduce            kernel           22.16       3.85    0.174        957       1073    1.120
codegen                  compiler         17.07       9.09    0.532        766       1900    2.481
interpreter              runtime          18.85       1.12    0.059       1746        775    0.444
layout-structs           runtime           1.01       0.50    0.490         67         62    0.921
native-runtime           runtime           7.58       6.89    0.909        125        130    1.047
cb-binarytrees           compiled          0.90       1.02    1.127        131        143    1.094
cb-binarytrees-st        compiled          4.82       4.41    0.914        131        110    0.845
cb-channel               compiled          9.38       3.82    0.407         21         20    0.981
cb-const-fold            compiled          1.41       1.42    1.001       1138       1275    1.121
cb-deriv                 compiled          0.84       0.77    0.913        423        430    1.017
cb-hashmap               compiled          0.34       0.34    0.977         13         17    1.317
cb-ilean-roundtrip       compiled          2.08       1.80    0.867        472        514    1.090
cb-io-compute            compiled          3.70       3.43    0.927        279        204    0.731
cb-iterators             compiled          0.04       0.04    1.123         20         19    0.965
cb-liasolver             compiled          0.34       0.36    1.078         70         99    1.416
cb-nat-repr              compiled          2.77       2.49    0.897          7         12    1.761
cb-parser                compiled          4.48       5.65    1.261         75         97    1.297
cb-phashmap              compiled          0.90       1.00    1.112         74         97    1.320
cb-qsort                 compiled          2.06       1.84    0.894          7         12    1.746
cb-rbmap                 compiled          0.84       0.87    1.040         83         90    1.076
cb-rbmap-checkpoint      compiled          2.41       2.65    1.100       2292       2300    1.003
cb-rbmap-fbip            compiled          0.69       0.58    0.837         85         90    1.058
cb-rbmap-library         compiled          0.82       1.15    1.401        154        153    0.992
cb-select                compiled          0.27       0.29    1.071         11         23    2.089
cb-sigma-iterator        compiled          0.14       0.17    1.167          7         19    2.732
cb-treemap               compiled          1.88       2.00    1.066         16         21    1.255
cb-unionfind             compiled          1.91       1.77    0.928         99        107    1.076
prog-cedar-authorize     programs          5.27       4.95    0.940         65         93    1.429
lake-incremental         build             0.61       0.42    0.685        303        402    1.326
lake-parallel            build             1.64       1.39    0.847        338       1152    3.405
lakefile-lean-custom     build             2.46       1.69    0.687        864       1587    1.836
precompile-tactics       build             5.38       3.17    0.588       1597       3284    2.057
cli-proof-edit           incremental      11.43       5.43    0.475        568        723    1.272
lsp-proof-edit           incremental       9.63       4.41    0.458        616        776    1.259
lsp-soak                 incremental      13.32       7.67    0.576        559        716    1.281
mathlib-edit-field-cli   incremental       4.61       3.09    0.670        732       1240    1.694
mathlib-edit-field-lsp   incremental       2.91       0.86    0.295        845       1174    1.389
mathlib-edit-matrix-cli  incremental      17.78       8.93    0.502       1102       1541    1.398
mathlib-edit-matrix-lsp  incremental      10.51       5.16    0.491       1143       1670    1.461
mathlib-edit-order-cli   incremental       5.81       4.74    0.816        669       1099    1.644
mathlib-edit-order-lsp   incremental       3.18       2.59    0.815        847       1176    1.389
dsp-portfolio            search            0.92       1.11    1.216        519        601    1.159
tactic-tree              search            9.26       3.11    0.335        539        674    1.251
repl-mathlib             prover           13.42      10.84    0.808       6751       8413    1.246
repl-multi-client        prover            1.26       0.67    0.536       1903       2256    1.186
library-search           mathlib          13.24      11.21    0.847       9707      11529    1.188
startup-tactics          mathlib           8.84       8.28    0.937       8772       9887    1.127
import-lean              workflow          0.66       0.35    0.538       1557       2028    1.302
import-lean-first        workflow          0.65       0.35    0.540       1556       2004    1.288
import-mathlib           workflow          2.61       4.17    1.599       6695       7579    1.132
import-mathlib-first     workflow          2.58       3.87    1.499       6697       7567    1.130
lake-mathlib-edit        workflow          6.19       4.00    0.646       1601       2507    1.566
lsp-open-mathlib         workflow          8.01       6.03    0.752       6700       7220    1.078
mathlib-headers          workflow          7.86       6.55    0.834        888       1380    1.553
proofs-100               workflow          3.31       4.53    1.369       6769       7605    1.123

geometric mean per category:
  build        time   0.696  rss   2.032  (4 programs)
  compiled     time   0.983  rss   1.211  (22 programs)
  compiler     time   0.532  rss   2.481  (1 program)
  elaboration  time   0.498  rss   1.167  (6 programs)
  incremental  time   0.542  rss   1.414  (9 programs)
  kernel       time   0.135  rss   1.470  (3 programs)
  mathlib      time   0.890  rss   1.157  (2 programs)
  programs     time   0.940  rss   1.429  (1 program)
  prover       time   0.658  rss   1.216  (2 programs)
  runtime      time   0.298  rss   0.754  (3 programs)
  search       time   0.639  rss   1.204  (2 programs)
  tactics      time   0.455  rss   1.158  (4 programs)
  workflow     time   0.888  rss   1.259  (8 programs)

geometric mean ratio over 67 programs: time 0.659, peak RSS 1.273
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.686, peak RSS 1.299

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +15 MiB  other    +123 MiB   settled: base      +6 MiB  other    +123 MiB
  lsp-soak                 base     +15 MiB  other    +115 MiB   settled: base      +7 MiB  other    +115 MiB
  mathlib-edit-field-lsp   base     +15 MiB  other     +45 MiB   settled: base      +4 MiB  other     +45 MiB
  mathlib-edit-matrix-lsp  base     +37 MiB  other    +128 MiB   settled: base     +17 MiB  other    +128 MiB
  mathlib-edit-order-lsp   base     +15 MiB  other     +73 MiB   settled: base      -1 MiB  other     +73 MiB
```

`v4.36.0.json` and `slean-1.12.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
