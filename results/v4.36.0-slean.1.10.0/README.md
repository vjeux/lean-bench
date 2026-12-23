# v4.36.0-slean.1.10.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.10.0 is 1.53 times as fast as Lean v4.36.0 (time 0.654, geometric mean). The sum of all of them is 282.9 s against 581.3 s, 2.05 times as fast. 15 of the 67 are slower than stock, by up to 50%. The largest process uses 1.30 times stock's memory.** Processor time is 906 s against 1,639 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.47 times as fast (0.679) and uses 1.32 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.66 | 4.01 | +50% |
| `import-mathlib-first` | 2.67 | 3.98 | +49% |
| `cb-sigma-iterator` | 0.14 | 0.20 | +46% |
| `proofs-100` | 3.16 | 4.46 | +41% |
| `cb-rbmap-library` | 0.82 | 1.10 | +35% |
| `cb-parser` | 4.52 | 5.83 | +29% |
| `dsp-portfolio` | 0.99 | 1.27 | +28% |
| `cb-iterators` | 0.04 | 0.05 | +19% |
| `cb-liasolver` | 0.33 | 0.39 | +19% |
| `cb-phashmap` | 0.91 | 1.07 | +18% |
| `cb-select` | 0.27 | 0.30 | +11% |
| `cb-rbmap-checkpoint` | 2.23 | 2.43 | +9% |
| `cb-treemap` | 1.87 | 1.99 | +7% |
| `cb-rbmap` | 0.83 | 0.84 | +1% |
| `cb-hashmap` | 0.33 | 0.33 | under 1% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. `cb-iterators` and `cb-hashmap` take under half a second.

## Memory

60 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.7 times (1,252 MiB against 339), `kernel-check` 2.7 (2,895 against 1,054), `codegen` 2.5 (1,930 against 763), `precompile-tactics` 2.0 (3,134 against 1,597).

## Against 1.5.0

The result of 1.5.0 beside this one has 28 of the same benchmarks. On those, 1.5.0 was 2.82 times as fast as stock with 0.78 times its memory, and 1.10.0 is 2.22 times as fast with 1.33 times its memory. Each release was measured beside stock on its own machine, so only the ratios compare. The largest losses are `dsp-portfolio` (0.27 s, now 1.27), `big-proof` (2.66 s, now 11.12) and `tactic-tree` (1.12 s, now 3.40).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the Linux release archive `slean-4.36.0-slean.1.10.0-linux.tar.zst` (SHA-256 `c41a57a60c455768bbc43d5dec16c8b30c774ac32ce1b455d0ccbf62d2aa353a`, commit `b0fa3dc3ec`, PGO build), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket, of which the container may use 174.
  - Memory: the host has 251 GiB; the container has a soft limit of 100 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 6.5 to 14.2 by the minute (median 9.7, 19 samples, the benchmarks' own threads included), 8.2 before the start.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. All 27,409 `.olean`, `.olean.server` and `.olean.private` files are identical on the two sides (SHA-256).
- **Method.** At every benchmark stock Lean runs first and slean right after it. The second of two runs measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.
- **How much one run says.** Three rounds on the same machine earlier the same day, with the release candidate of the evening before, gave 1.52 times by geometric mean and 15 of 66 slower. `import-mathlib` was 30%, 34% and 68% slower there.

```sh
# December 23, 2026, 12:40 to 12:58 UTC
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.10.0>@SLEAN_CDN=0 --label slean-1.10.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.10.0.json --json compare.json > compare.txt
```

It ran in three parts (all but Mathlib's, Mathlib's, `prog-cedar-authorize`), which `lean-bench merge` put together.

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.81       6.51    0.602        911       1281    1.406
bv-sat                   tactics          16.30      11.51    0.706        867       1274    1.470
grind                    tactics          27.18       9.75    0.359       1574       1054    0.670
simp                     tactics          17.44       5.19    0.298        788       1079    1.369
doomed-tc-search         elaboration       5.71       2.57    0.450        780        960    1.231
generated-data-heavy     elaboration      24.72      17.13    0.693       1370       1646    1.202
parser-macro             elaboration      24.20       8.06    0.333       1183       1207    1.020
pretty-print             elaboration       5.53       3.71    0.670       1619       2093    1.293
recursion-match          elaboration      26.61      17.70    0.665       1928       2344    1.216
structures               elaboration      14.33       3.63    0.253        523        746    1.427
big-proof                kernel           44.01      11.12    0.253       2552       2678    1.049
kernel-check             kernel           74.49       4.67    0.063       1054       2895    2.746
kernel-reduce            kernel           22.70       3.85    0.170        959       1094    1.140
codegen                  compiler         18.03       8.36    0.464        763       1930    2.528
interpreter              runtime          19.06       1.15    0.060       1744        802    0.460
layout-structs           runtime           1.02       0.48    0.476         67         62    0.923
native-runtime           runtime           7.64       7.45    0.976        123        131    1.065
cb-binarytrees           compiled          0.91       0.75    0.824        131        143    1.093
cb-binarytrees-st        compiled          4.81       4.28    0.891        131        111    0.848
cb-channel               compiled         10.31       5.18    0.503         20         20    1.015
cb-const-fold            compiled          1.41       1.39    0.983       1138       1273    1.119
cb-deriv                 compiled          0.85       0.71    0.836        423        430    1.017
cb-hashmap               compiled          0.33       0.33    1.000         13         17    1.317
cb-ilean-roundtrip       compiled          2.09       1.71    0.820        476        512    1.078
cb-io-compute            compiled          3.68       3.50    0.951        279        204    0.729
cb-iterators             compiled          0.04       0.05    1.190         20         18    0.895
cb-liasolver             compiled          0.33       0.39    1.188         68         99    1.459
cb-nat-repr              compiled          2.85       2.78    0.975          7         12    1.746
cb-parser                compiled          4.52       5.83    1.290         75         98    1.298
cb-phashmap              compiled          0.91       1.07    1.184         72         98    1.372
cb-qsort                 compiled          2.06       1.77    0.856          7         12    1.746
cb-rbmap                 compiled          0.83       0.84    1.011         83         90    1.088
cb-rbmap-checkpoint      compiled          2.23       2.43    1.086       2295       2300    1.002
cb-rbmap-fbip            compiled          0.69       0.52    0.753         83         91    1.090
cb-rbmap-library         compiled          0.82       1.10    1.346        155        153    0.988
cb-select                compiled          0.27       0.30    1.108         11         25    2.195
cb-sigma-iterator        compiled          0.14       0.20    1.465          7         21    2.957
cb-treemap               compiled          1.87       1.99    1.067         17         21    1.247
cb-unionfind             compiled          1.91       1.74    0.912         99        106    1.074
prog-cedar-authorize     programs          5.27       4.44    0.844         66         94    1.425
lake-incremental         build             0.61       0.41    0.666        304        440    1.447
lake-parallel            build             1.74       1.36    0.780        339       1252    3.695
lakefile-lean-custom     build             2.49       1.68    0.674        860       1612    1.874
precompile-tactics       build             5.39       3.18    0.590       1597       3134    1.963
cli-proof-edit           incremental      11.73       5.64    0.481        567        761    1.342
lsp-proof-edit           incremental       9.81       4.73    0.482        614        809    1.317
lsp-soak                 incremental      13.60       8.04    0.591        572        767    1.342
mathlib-edit-field-cli   incremental       4.72       2.91    0.617        740       1267    1.713
mathlib-edit-field-lsp   incremental       2.97       0.89    0.299        845       1204    1.425
mathlib-edit-matrix-cli  incremental      18.29       9.17    0.501       1091       1580    1.448
mathlib-edit-matrix-lsp  incremental      10.59       5.46    0.515       1122       1753    1.562
mathlib-edit-order-cli   incremental       5.87       4.76    0.810        670       1143    1.707
mathlib-edit-order-lsp   incremental       3.33       2.69    0.806        843       1214    1.440
dsp-portfolio            search            0.99       1.27    1.275        518        631    1.219
tactic-tree              search            9.47       3.40    0.358        536        698    1.301
repl-mathlib             prover           14.23      11.37    0.799       6754       8372    1.240
repl-multi-client        prover            1.31       0.71    0.539       1925       2337    1.214
library-search           mathlib          13.76      10.99    0.799       9710      11487    1.183
startup-tactics          mathlib           9.35       8.56    0.916       8768       9877    1.126
import-lean              workflow          0.65       0.33    0.514       1554       2038    1.311
import-lean-first        workflow          0.65       0.32    0.497       1551       2071    1.335
import-mathlib           workflow          2.66       4.01    1.505       6698       7698    1.149
import-mathlib-first     workflow          2.67       3.98    1.490       6694       7708    1.151
lake-mathlib-edit        workflow          6.29       4.03    0.640       1603       2572    1.605
lsp-open-mathlib         workflow          7.80       5.84    0.749       6710       7280    1.085
mathlib-headers          workflow          8.32       6.65    0.800        889       1417    1.594
proofs-100               workflow          3.16       4.46    1.413       6772       7680    1.134

geometric mean per category:
  build        time   0.674  rss   2.106  (4 programs)
  compiled     time   0.987  rss   1.221  (22 programs)
  compiler     time   0.464  rss   2.528  (1 program)
  elaboration  time   0.477  rss   1.225  (6 programs)
  incremental  time   0.545  rss   1.471  (9 programs)
  kernel       time   0.139  rss   1.487  (3 programs)
  mathlib      time   0.855  rss   1.154  (2 programs)
  programs     time   0.844  rss   1.425  (1 program)
  prover       time   0.656  rss   1.227  (2 programs)
  runtime      time   0.303  rss   0.767  (3 programs)
  search       time   0.676  rss   1.259  (2 programs)
  tactics      time   0.462  rss   1.173  (4 programs)
  workflow     time   0.864  rss   1.282  (8 programs)

geometric mean ratio over 67 programs: time 0.654, peak RSS 1.299
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.679, peak RSS 1.324

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +18 MiB  other    +123 MiB   settled: base      +6 MiB  other    +123 MiB
  lsp-soak                 base     +23 MiB  other    +134 MiB   settled: base     +17 MiB  other    +134 MiB
  mathlib-edit-field-lsp   base     +13 MiB  other     +55 MiB   settled: base      +3 MiB  other     +55 MiB
  mathlib-edit-matrix-lsp  base     +18 MiB  other    +135 MiB   settled: base      +7 MiB  other    +135 MiB
  mathlib-edit-order-lsp   base     +13 MiB  other     +86 MiB   settled: base      -1 MiB  other     +86 MiB
```

`v4.36.0.json` and `slean-1.10.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
