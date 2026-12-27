# v4.36.0-slean.1.25.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.25.0 is 1.88 times as fast as Lean v4.36.0 (time 0.532, geometric mean). The sum of all of them is 253.0 s against 600.8 s, 2.37 times as fast. 6 of the 67 are slower than stock, by up to 16%. The largest process uses 1.18 times stock's memory.** Processor time is 822 s against 1,670 s.

Three rounds, one run of each benchmark on each side in each, and the order of the toolchains turned by one each round, so that each of them runs first, second and third once. Every number here is the median of the three.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.80 times as fast (0.554) and uses 1.16 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | | slower in |
|---|--:|--:|--:|--:|
| `import-mathlib` | 2.94 | 3.41 | +16% | 3 of 3 |
| `import-mathlib-first` | 3.01 | 3.39 | +13% | 3 of 3 |
| `cb-rbmap-checkpoint` | 2.27 | 2.51 | +11% | 3 of 3 |
| `proofs-100` | 3.41 | 3.67 | +8% | 3 of 3 |
| `cb-treemap` | 1.87 | 1.94 | +4% | 3 of 3 |
| `cb-const-fold` | 1.43 | 1.48 | +4% | 3 of 3 |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 33.0 s against 45.2 s (0.71 by geometric mean).

## Memory

45 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 6.0 times (2,004 MiB against 336), `kernel-check` 2.4 times (2,498 MiB against 1,050), `tactic-tree` 2.2 times (1,193 MiB against 534), `repl-multi-client` 2.2 times (4,233 MiB against 1,903). With 1.24.0 the geometric mean was 1.23 in the same rounds.

## Against 1.24.0

1.24.0's published archive ran in the same rounds: 256.5 s in all, so 1.25.0 takes 1.4% less in sum, and 2.0% less by geometric mean. By 5% or more, and in the same direction in each of the three rounds:

- **Faster:** `layout-structs` 0.50 → 0.43 s; `precompile-tactics` 2.28 → 2.00 s; `cb-phashmap` 0.93 → 0.83 s; `lake-parallel` 1.24 → 1.12 s; `cb-liasolver` 0.18 → 0.16 s; `cb-rbmap-library` 0.63 → 0.58 s; `cb-io-compute` 3.62 → 3.31 s; `cb-hashmap` 0.34 → 0.31 s; `cb-unionfind` 1.72 → 1.59 s; `generated-data-heavy` 17.29 → 16.23 s; `cb-iterators` 0.023 → 0.022 s; `cb-ilean-roundtrip` 1.43 → 1.35 s; `parser-macro` 12.71 → 12.05 s.
- **Slower in the three rounds:** `import-mathlib-first` 3.20 → 3.39 s; `import-mathlib` 3.23 → 3.41 s. In the eight more rounds below neither lies above 1.24.0 with 95% certainty; `import-lean-first` and `kernel-reduce` do, by 5% and 3%.

Ten rows then ran in 8 more rounds, the order turned by one each round, and each round with new copies of the toolchains: which pages of memory a program's file got makes a difference of its own. Medians, the median of the rounds' own ratios, and where it lies with 95% certainty:

| Benchmark | 1.24.0, s | 1.25.0, s | | between | slower in |
|---|--:|--:|--:|--:|--:|
| `import-lean-first` | 0.32 | 0.33 | +4.7% | +0.9% and +13.6% | 8 of 8 |
| `import-mathlib` | 3.15 | 3.29 | +4.5% | -1.7% and +9.6% | 5 of 8 |
| `import-mathlib-first` | 3.14 | 3.27 | +4.3% | -0.6% and +5.2% | 5 of 8 |
| `kernel-reduce` | 3.40 | 3.50 | +2.7% | +0.5% and +8.0% | 8 of 8 |
| `simp` | 4.70 | 4.71 | +0.0% | -5.3% and +8.7% | 4 of 8 |
| `tactic-tree` | 2.30 | 2.29 | -0.2% | -3.9% and +3.4% | 3 of 8 |
| `kernel-check` | 3.86 | 3.87 | -0.3% | -1.9% and +2.7% | 3 of 8 |
| `pretty-print` | 3.48 | 3.42 | -1.2% | -8.6% and +0.6% | 3 of 8 |
| `library-search` | 8.44 | 8.30 | -1.8% | -12.4% and +6.4% | 1 of 8 |
| `startup-tactics` | 6.73 | 6.42 | -3.6% | -14.5% and +6.7% | 2 of 8 |

Three compiled programs, each started many times by turns with stock Lean's and 1.24.0's, each time by a new copy of the program (medians):

| Program | Stock, s | 1.24.0, s | 1.25.0, s | against stock | against 1.24.0 | runs |
|---|--:|--:|--:|--:|--:|--:|
| `cb-rbmap-checkpoint` | 2.255 | 2.472 | 2.441 | +8% | -1% | 20 |
| `cb-const-fold` | 1.428 | 1.497 | 1.485 | +4% | -1% | 20 |
| `cb-treemap` | 1.873 | 1.965 | 1.942 | +4% | -1% | 20 |

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, a new copy for each round.
  - slean: the archive `slean-4.36.0-slean.1.25.0-linux.tar.zst` as it's published (commit `a772c2f20c`, SHA-256 `0d33aa55f0e5f812f2f74ebf4df0e593a916a655de01d793880be7d67389bfae`), unpacked and copied for each round, used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.24.0-linux.tar.zst` (commit `0ad40b5967`, SHA-256 `ac54acd101d44433d98d8484014a978d56211a5602a27d891c31f781596b3f4c`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64 88-Core Processor, 174 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 6.16.1.
  - Other work on the host: 3.2 to 50.3 processors busy, every five seconds (median 12.3, 874 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.25.0, 1.24.0 in the first round, 1.25.0, 1.24.0, stock in the second, 1.24.0, stock, 1.25.0 in the third. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# three times from 2026-12-27 21:39:41 UTC on, the toolchains in another order each time
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.25.0> --label slean-1.25.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.24.0> --label slean-1.24.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.25.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.25.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.99       6.68    0.608        911       1403    1.540
bv-sat                   tactics          16.65      11.73    0.704        872       1387    1.591
grind                    tactics          28.65       9.24    0.323       1577       1455    0.923
simp                     tactics          18.02       5.42    0.301        790       1495    1.892
doomed-tc-search         elaboration       5.75       2.45    0.427        864       1358    1.571
generated-data-heavy     elaboration      26.27      16.23    0.618       1369       2045    1.493
parser-macro             elaboration      24.84      12.05    0.485       1184       1650    1.393
pretty-print             elaboration       5.64       3.71    0.657       1616       1705    1.055
recursion-match          elaboration      27.51      17.48    0.635       1921       2064    1.074
structures               elaboration      14.70       4.32    0.294        522       1160    2.223
big-proof                kernel           45.86       2.16    0.047       2562       3304    1.290
kernel-check             kernel           78.72       4.00    0.051       1050       2498    2.380
kernel-reduce            kernel           24.15       3.50    0.145        958       1382    1.442
codegen                  compiler         18.82       8.67    0.460        767       1388    1.809
interpreter              runtime          19.34       1.15    0.059       1740       1228    0.705
layout-structs           runtime           1.02       0.43    0.426         67         56    0.839
native-runtime           runtime           7.70       6.41    0.832        123        124    1.006
cb-binarytrees           compiled          0.90       0.86    0.948        131        136    1.034
cb-binarytrees-st        compiled          4.99       4.33    0.869        131        104    0.797
cb-channel               compiled         10.79       3.63    0.336         19         14    0.734
cb-const-fold            compiled          1.43       1.48    1.037       1138       1395    1.226
cb-deriv                 compiled          0.92       0.78    0.851        423        422    0.998
cb-hashmap               compiled          0.34       0.31    0.919         11          4    0.375
cb-ilean-roundtrip       compiled          2.10       1.35    0.642        476        481    1.011
cb-io-compute            compiled          3.84       3.31    0.863        279        195    0.699
cb-iterators             compiled          0.04       0.02    0.561         20          7    0.345
cb-liasolver             compiled          0.33       0.16    0.489         68         63    0.929
cb-nat-repr              compiled          2.82       2.34    0.830          7          4    0.592
cb-parser                compiled          4.91       4.12    0.839         75         64    0.851
cb-phashmap              compiled          0.90       0.83    0.921         72         65    0.912
cb-qsort                 compiled          2.11       1.81    0.859          7          6    0.915
cb-rbmap                 compiled          0.83       0.46    0.555         83         84    1.016
cb-rbmap-checkpoint      compiled          2.27       2.51    1.106       2295       2295    1.000
cb-rbmap-fbip            compiled          0.69       0.27    0.385         84         82    0.976
cb-rbmap-library         compiled          0.82       0.58    0.704        155        146    0.941
cb-select                compiled          0.27       0.27    0.997         13         18    1.389
cb-sigma-iterator        compiled          0.14       0.03    0.225          7          5    0.714
cb-treemap               compiled          1.87       1.94    1.041         17         10    0.584
cb-unionfind             compiled          1.88       1.59    0.849         99        100    1.010
prog-cedar-authorize     programs          5.27       4.59    0.870         66         59    0.902
lake-incremental         build             0.61       0.47    0.759        306        393    1.284
lake-parallel            build             1.74       1.12    0.644        336       2004    5.961
lakefile-lean-custom     build             2.48       1.51    0.610        860       1517    1.763
precompile-tactics       build             5.38       2.00    0.372       1602       2993    1.868
cli-proof-edit           incremental      11.69       4.50    0.385        567        524    0.923
lsp-proof-edit           incremental      10.05       3.56    0.355        608       1302    2.142
lsp-soak                 incremental      14.09       7.31    0.519        555       1231    2.216
mathlib-edit-field-cli   incremental       4.67       2.96    0.634        737       1122    1.521
mathlib-edit-field-lsp   incremental       2.96       0.69    0.234        848       1158    1.365
mathlib-edit-matrix-cli  incremental      18.38       8.95    0.487       1101       1444    1.312
mathlib-edit-matrix-lsp  incremental      10.78       4.64    0.431       1130       1511    1.337
mathlib-edit-order-cli   incremental       6.32       4.48    0.709        667        972    1.457
mathlib-edit-order-lsp   incremental       3.40       2.21    0.651        844       1159    1.373
dsp-portfolio            search            1.11       0.96    0.871        517       1114    2.154
tactic-tree              search            9.78       2.53    0.259        534       1193    2.236
repl-mathlib             prover           15.22       8.80    0.578       6764       7974    1.179
repl-multi-client        prover            1.27       0.56    0.442       1903       4233    2.224
library-search           mathlib          13.89       8.87    0.639       9698      11409    1.176
startup-tactics          mathlib           9.07       7.40    0.815       8765       9679    1.104
import-lean              workflow          0.65       0.34    0.526       1551       1694    1.092
import-lean-first        workflow          0.65       0.34    0.528       1553       1705    1.098
import-mathlib           workflow          2.94       3.41    1.162       6689       7302    1.092
import-mathlib-first     workflow          3.01       3.39    1.126       6689       7260    1.085
lake-mathlib-edit        workflow          6.17       3.10    0.503       1605       1957    1.220
lsp-open-mathlib         workflow          7.75       5.26    0.679       6712       6630    0.988
mathlib-headers          workflow          8.25       6.71    0.813        881       1437    1.631
proofs-100               workflow          3.41       3.67    1.078       6774       7284    1.075

geometric mean per category:
  build        time   0.577  rss   2.241  (4 programs)
  compiled     time   0.715  rss   0.825  (22 programs)
  compiler     time   0.460  rss   1.809  (1 program)
  elaboration  time   0.500  rss   1.421  (6 programs)
  incremental  time   0.465  rss   1.469  (9 programs)
  kernel       time   0.070  rss   1.642  (3 programs)
  mathlib      time   0.722  rss   1.140  (2 programs)
  programs     time   0.870  rss   0.902  (1 program)
  prover       time   0.505  rss   1.619  (2 programs)
  runtime      time   0.276  rss   0.841  (3 programs)
  search       time   0.475  rss   2.195  (2 programs)
  tactics      time   0.452  rss   1.438  (4 programs)
  workflow     time   0.758  rss   1.147  (8 programs)

geometric mean ratio over 67 programs: time 0.532, peak RSS 1.185
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.554, peak RSS 1.160

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +12 MiB  other    +139 MiB   settled: base      +1 MiB  other    +139 MiB
  lsp-soak                 base     +21 MiB  other    +126 MiB   settled: base     +15 MiB  other    +126 MiB
  mathlib-edit-field-lsp   base     +12 MiB  other     +48 MiB   settled: base      +2 MiB  other     +48 MiB
  mathlib-edit-matrix-lsp  base     +30 MiB  other    +138 MiB   settled: base     +15 MiB  other    +138 MiB
  mathlib-edit-order-lsp   base     +17 MiB  other     +96 MiB   settled: base      -2 MiB  other     +96 MiB
```

`v4.36.0.json` and `slean-1.25.0.json` hold each benchmark's three runs as `samples` and the medians as its numbers; `compare.txt` and `compare.json` are `lean-bench compare`'s output on them.
