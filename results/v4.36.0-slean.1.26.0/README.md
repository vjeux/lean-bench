# v4.36.0-slean.1.26.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.26.0 is 1.90 times as fast as Lean v4.36.0 (time 0.526, geometric mean). The sum of all of them is 292.6 s against 702.1 s, 2.40 times as fast. 6 of the 67 are slower than stock, by up to 21%. The largest process uses 1.20 times stock's memory.** Processor time is 960 s against 1,996 s.

One run of each benchmark on each side, the three toolchains one after the other at every benchmark. A single run of one benchmark can be off by a tenth or more, and the one that comes later is quicker by a few percent, so go by the sums and means.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.82 times as fast (0.548) and uses 1.17 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.95 | 3.57 | +21% |
| `import-mathlib-first` | 3.01 | 3.61 | +20% |
| `cb-rbmap-checkpoint` | 2.45 | 2.67 | +9% |
| `cb-const-fold` | 1.67 | 1.75 | +5% |
| `proofs-100` | 3.84 | 3.95 | +3% |
| `cb-treemap` | 2.38 | 2.39 | +1% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 44.3 s against 66.7 s (0.72 by geometric mean).

## Memory

44 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.7 times (1,961 MiB against 343), `kernel-check` 2.3 times (2,493 MiB against 1,077), `tactic-tree` 2.3 times (1,219 MiB against 538), `lsp-soak` 2.2 times (1,262 MiB against 567). With 1.25.0 the geometric mean was 1.19 beside it.

## Against 1.25.0

1.25.0's published archive ran beside it: 295.3 s in all, so 1.26.0 takes 0.9% less in sum, and 1.5% less by geometric mean. By 5% or more, in this one run each:

- **Faster:** `kernel-check` 4.65 → 1.86 s; `codegen` 12.44 → 10.71 s; `interpreter` 1.55 → 1.44 s; `import-mathlib-first` 3.81 → 3.61 s.
- **Slower:** `cb-channel` 8.34 → 9.77 s; `dsp-portfolio` 1.01 → 1.06 s.

Three compiled programs were then started 15 times by turns with stock Lean's and 1.25.0's, each time by a new copy of the program, since which pages of memory a program's file got makes a difference of its own (medians):

| Program | Stock, s | 1.25.0, s | 1.26.0, s | against stock | against 1.25.0 |
|---|--:|--:|--:|--:|--:|
| `cb-channel` | 23.84 | 8.81 | 9.09 | -62% | +3.2% |
| `cb-rbmap-checkpoint` | 2.47 | 2.65 | 2.67 | +8% | +0.7% |
| `cb-binarytrees-st` | 5.93 | 5.26 | 5.22 | -12% | -0.7% |

So `cb-channel` is 3% slower than with 1.25.0, not the 17% of the one run.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the archive `slean-4.36.0-slean.1.26.0-linux.tar.zst` as it's published (commit `bef9b5b6fb`, SHA-256 `ab837e523533f4315d8767c49893f6549fa4fdab8ef93249dcc96af324a604df`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.25.0-linux.tar.zst` (commit `a772c2f20c`, SHA-256 `0d33aa55f0e5f812f2f74ebf4df0e593a916a655de01d793880be7d67389bfae`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64 88-Core Processor, 176 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 7.1.3.
  - Other work on the host: 0.9 to 28.5 processors busy, every five seconds (median 1.5, 329 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.26.0, 1.25.0. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# from 2026-12-28 05:37:51 UTC on
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.26.0> --label slean-1.26.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.25.0> --label slean-1.25.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.26.0.json --json compare.json --any-order > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.26.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
note: 67 of the programs ran without turns: read nothing into a few percent of time
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.30       8.09    0.608        920       1379    1.499
bv-sat                   tactics          19.58      14.33    0.732        872       1402    1.609
grind                    tactics          31.40      10.21    0.325       1575       1474    0.936
simp                     tactics          20.46       5.69    0.278        795       1521    1.913
doomed-tc-search         elaboration       6.87       3.00    0.436        848       1392    1.643
generated-data-heavy     elaboration      29.18      18.15    0.622       1377       2056    1.493
parser-macro             elaboration      28.90      13.76    0.476       1191       1669    1.402
pretty-print             elaboration       6.78       4.13    0.609       1622       1701    1.049
recursion-match          elaboration      31.48      20.13    0.639       1937       2118    1.093
structures               elaboration      17.38       5.09    0.293        531       1165    2.195
big-proof                kernel           53.07       2.62    0.049       2562       3278    1.279
kernel-check             kernel           89.44       1.86    0.021       1077       2493    2.315
kernel-reduce            kernel           25.60       4.07    0.159        963       1384    1.437
codegen                  compiler         22.24      10.71    0.482        772       1397    1.810
interpreter              runtime          23.78       1.44    0.060       1748       1234    0.706
layout-structs           runtime           1.26       0.53    0.422         67         54    0.802
native-runtime           runtime           9.49       7.68    0.809        123        125    1.012
cb-binarytrees           compiled          1.21       1.07    0.886        131        136    1.035
cb-binarytrees-st        compiled          5.93       5.23    0.881        131        103    0.784
cb-channel               compiled         26.50       9.77    0.369         19         14    0.765
cb-const-fold            compiled          1.67       1.75    1.050       1137       1393    1.226
cb-deriv                 compiled          0.95       0.86    0.899        423        423    0.999
cb-hashmap               compiled          0.43       0.40    0.931         12          8    0.640
cb-ilean-roundtrip       compiled          2.47       1.58    0.639        504        479    0.950
cb-io-compute            compiled          4.02       3.53    0.879        279        197    0.704
cb-iterators             compiled          0.05       0.03    0.579         20          9    0.465
cb-liasolver             compiled          0.41       0.19    0.458         68         59    0.879
cb-nat-repr              compiled          3.50       2.87    0.819          7          4    0.592
cb-parser                compiled          5.49       4.73    0.861         76         64    0.844
cb-phashmap              compiled          1.09       1.06    0.968         72         62    0.858
cb-qsort                 compiled          2.54       2.26    0.888          7          6    0.915
cb-rbmap                 compiled          0.99       0.56    0.569         83         85    1.019
cb-rbmap-checkpoint      compiled          2.45       2.67    1.092       2296       2293    0.999
cb-rbmap-fbip            compiled          0.85       0.32    0.378         83         82    0.983
cb-rbmap-library         compiled          0.99       0.72    0.727        156        144    0.922
cb-select                compiled          0.33       0.32    0.997         10         14    1.394
cb-sigma-iterator        compiled          0.17       0.04    0.219          7          5    0.704
cb-treemap               compiled          2.38       2.39    1.007         15         10    0.630
cb-unionfind             compiled          2.34       1.93    0.827         99        101    1.017
prog-cedar-authorize     programs          6.43       5.61    0.873         66         55    0.841
lake-incremental         build             0.83       0.54    0.649        310        389    1.257
lake-parallel            build             2.05       1.35    0.660        343       1961    5.710
lakefile-lean-custom     build             2.79       1.84    0.659        879       1611    1.833
precompile-tactics       build             6.24       2.40    0.385       1610       3150    1.956
cli-proof-edit           incremental      13.98       5.49    0.393        567        540    0.952
lsp-proof-edit           incremental      11.28       4.30    0.381        618       1290    2.087
lsp-soak                 incremental      15.63       7.93    0.507        567       1262    2.224
mathlib-edit-field-cli   incremental       5.45       3.47    0.637        758       1131    1.493
mathlib-edit-field-lsp   incremental       3.64       0.71    0.194        859       1180    1.374
mathlib-edit-matrix-cli  incremental      21.93      10.36    0.472       1105       1463    1.323
mathlib-edit-matrix-lsp  incremental      12.93       5.18    0.401       1134       1540    1.358
mathlib-edit-order-cli   incremental       6.83       5.28    0.774        691        987    1.429
mathlib-edit-order-lsp   incremental       3.84       2.51    0.653        860       1177    1.369
dsp-portfolio            search            1.24       1.06    0.851        520       1121    2.156
tactic-tree              search           10.95       2.79    0.255        538       1219    2.268
repl-mathlib             prover           16.28       9.61    0.590       6761       8022    1.186
repl-multi-client        prover            1.65       0.66    0.401       1964       4266    2.173
library-search           mathlib          15.28       9.60    0.628       9725      11406    1.173
startup-tactics          mathlib          10.26       7.36    0.717       8785       9760    1.111
import-lean              workflow          0.68       0.39    0.570       1558       1717    1.102
import-lean-first        workflow          0.67       0.39    0.581       1556       1719    1.105
import-mathlib           workflow          2.95       3.57    1.211       6708       7316    1.091
import-mathlib-first     workflow          3.01       3.61    1.196       6711       7334    1.093
lake-mathlib-edit        workflow          6.72       3.55    0.528       1614       1948    1.207
lsp-open-mathlib         workflow          8.55       6.13    0.717       6727       6686    0.994
mathlib-headers          workflow          9.29       7.28    0.784        896       1452    1.620
proofs-100               workflow          3.84       3.95    1.030       6790       7305    1.076

geometric mean per category:
  build        time   0.574  rss   2.252  (4 programs)
  compiled     time   0.719  rss   0.853  (22 programs)
  compiler     time   0.482  rss   1.810  (1 program)
  elaboration  time   0.495  rss   1.433  (6 programs)
  incremental  time   0.459  rss   1.469  (9 programs)
  kernel       time   0.055  rss   1.621  (3 programs)
  mathlib      time   0.671  rss   1.142  (2 programs)
  programs     time   0.873  rss   0.841  (1 program)
  prover       time   0.486  rss   1.606  (2 programs)
  runtime      time   0.274  rss   0.831  (3 programs)
  search       time   0.466  rss   2.211  (2 programs)
  tactics      time   0.448  rss   1.441  (4 programs)
  workflow     time   0.787  rss   1.149  (8 programs)

geometric mean ratio over 67 programs: time 0.526, peak RSS 1.197
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.548, peak RSS 1.172

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +22 MiB  other    +118 MiB   settled: base     +10 MiB  other    +118 MiB
  lsp-soak                 base     +33 MiB  other    +153 MiB   settled: base     +23 MiB  other    +153 MiB
  mathlib-edit-field-lsp   base     +13 MiB  other     +49 MiB   settled: base      +1 MiB  other     +49 MiB
  mathlib-edit-matrix-lsp  base     +21 MiB  other    +133 MiB   settled: base     +21 MiB  other    +133 MiB
  mathlib-edit-order-lsp   base     +13 MiB  other     +97 MiB   settled: base      -3 MiB  other     +97 MiB
```
