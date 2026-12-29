# v4.36.0-slean.1.28.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.28.0 is 1.94 times as fast as Lean v4.36.0 (time 0.516, geometric mean). The sum of all of them is 300.7 s against 732.1 s, 2.43 times as fast. 5 of the 67 are slower than stock, by up to 10%. The largest process uses 1.18 times stock's memory.** Processor time is 1,002 s against 2,075 s.

One run of each benchmark on each side, the three toolchains one after the other at every benchmark. A single run of one benchmark can be off by a tenth or more, and the one that comes later is quicker by a few percent, so go by the sums and means.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.86 times as fast (0.538) and uses 1.15 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `proofs-100` | 3.69 | 4.06 | +10% |
| `cb-rbmap-checkpoint` | 2.57 | 2.79 | +9% |
| `cb-const-fold` | 1.72 | 1.81 | +5% |
| `import-mathlib-first` | 3.50 | 3.68 | +5% |
| `import-mathlib` | 3.09 | 3.23 | +4% |

- **`proofs-100`**, **`import-mathlib-first`**, **`import-mathlib`**: Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 44.9 s against 65.8 s (0.72 by geometric mean).

## Memory

43 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.8 times (1,949 MiB against 338), `kernel-check` 2.3 times (2,469 MiB against 1,058), `structures` 2.3 times (1,196 MiB against 525), `lsp-soak` 2.3 times (1,242 MiB against 552). With 1.27.0 the geometric mean was 1.17 beside it.

## Against 1.27.0

1.27.0's published archive ran beside it: 298.3 s in all, so 1.28.0 takes 0.8% more in sum, and 0.3% less by geometric mean. By 5% or more, in this one run each:

- **Faster:** `simp` 7.32 → 6.15 s; `cb-rbmap` 0.66 → 0.57 s; `kernel-check` 2.02 → 1.78 s; `cb-select` 0.34 → 0.32 s; `import-lean-first` 0.33 → 0.31 s; `mathlib-edit-matrix-cli` 11.34 → 10.68 s; `cb-channel` 9.78 → 9.22 s; `precompile-tactics` 2.36 → 2.23 s; `repl-multi-client` 0.71 → 0.67 s; `lakefile-lean-custom` 1.83 → 1.74 s.
- **Slower:** `generated-data-heavy` 18.87 → 21.63 s; `proofs-100` 3.55 → 4.06 s; `lake-parallel` 1.21 → 1.31 s; `lsp-proof-edit` 4.46 → 4.79 s; `cb-binarytrees` 1.13 → 1.21 s; `import-mathlib-first` 3.45 → 3.68 s; `mathlib-edit-matrix-lsp` 5.40 → 5.71 s; `cb-io-compute` 3.62 → 3.80 s.

What was slower was run again by turns. Five compiled programs were started 15 times with stock Lean's and 1.27.0's, each time by a new copy of the program, since which pages of memory a program's file got makes a difference of its own. Eight other benchmarks ran five times, 1.27.0 and 1.28.0 (medians):

| Benchmark | Stock, s | 1.27.0, s | 1.28.0, s | against stock | against 1.27.0 |
|---|--:|--:|--:|--:|--:|
| `cb-const-fold` | 1.68 | 1.76 | 1.77 | +5% | +0.4% |
| `cb-rbmap-checkpoint` | 2.42 | 2.64 | 2.65 | +9% | +0.2% |
| `cb-io-compute` | 4.03 | 3.54 | 3.54 | -12% | +0.2% |
| `cb-unionfind` | 2.29 | 1.96 | 1.95 | -15% | -0.2% |
| `cb-binarytrees` | 1.20 | 1.17 | 1.15 | -5% | -1.8% |
| `proofs-100` |  | 3.49 | 3.92 |  | +12.5% |
| `lsp-proof-edit` |  | 4.30 | 4.33 |  | +0.7% |
| `mathlib-edit-matrix-lsp` |  | 5.23 | 5.26 |  | +0.7% |
| `structures` |  | 5.06 | 5.07 |  | +0.2% |
| `cli-proof-edit` |  | 5.50 | 5.48 |  | -0.3% |
| `generated-data-heavy` |  | 18.15 | 18.09 |  | -0.3% |
| `import-mathlib-first` |  | 3.34 | 3.24 |  | -3.0% |
| `lake-parallel` |  | 1.27 | 1.23 |  | -3.4% |

- **Slower than 1.27.0 by over 1.5%:** `proofs-100` by 13%.
- **`proofs-100` is slower only while the runner looks at it.** `lean-bench` reads `/proc/PID/smaps_rollup` every 150 ms to know the memory's peak. Seven runs each by turns, from an empty home: with these looks 3.92 s against 1.27.0's 3.80 and stock's 3.60, without them 3.24 s against 3.27 and 3.69.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the archive `slean-4.36.0-slean.1.28.0-linux.tar.zst` as it's published (commit `1e25ec0f24`, SHA-256 `50e51df7ae1e1d873e3101d03cf129a079f109c4790a25f0897fa43dd205ebf1`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.27.0-linux.tar.zst` (commit `64d78698fe`, SHA-256 `06cef83f901b9061920285d674e0ad69e78061132e1b1c0699b798221ad92e13`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64 88-Core Processor, 176 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 7.1.3.
  - Other work on the host: 4.3 to 154.6 processors busy, every five seconds (median 9.6, 340 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.28.0, 1.27.0. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# from 2026-12-29 01:40:34 UTC on
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.28.0> --label slean-1.28.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.27.0> --label slean-1.27.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.28.0.json --json compare.json --any-order > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.28.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
note: 67 of the programs ran without turns: read nothing into a few percent of time
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.37       8.17    0.611        916       1382    1.508
bv-sat                   tactics          19.75      14.69    0.744        867       1381    1.593
grind                    tactics          33.42      11.07    0.331       1574       1483    0.942
simp                     tactics          21.08       6.15    0.292        800       1519    1.900
doomed-tc-search         elaboration       9.16       4.18    0.456        838       1369    1.634
generated-data-heavy     elaboration      41.46      21.63    0.522       1284       2013    1.568
parser-macro             elaboration      29.34      14.12    0.481       1184       1668    1.408
pretty-print             elaboration       6.71       4.22    0.629       1618       1652    1.021
recursion-match          elaboration      32.10      20.41    0.636       1930       2010    1.042
structures               elaboration      17.76       5.91    0.333        525       1196    2.277
big-proof                kernel           54.91       2.49    0.045       2579       3107    1.205
kernel-check             kernel           91.72       1.78    0.019       1058       2469    2.333
kernel-reduce            kernel           26.39       3.97    0.150        958       1386    1.446
codegen                  compiler         22.11      10.26    0.464        768       1413    1.839
interpreter              runtime          23.46       1.38    0.059       1744       1246    0.715
layout-structs           runtime           1.24       0.53    0.424         69         56    0.813
native-runtime           runtime           9.57       7.65    0.799        123        123    0.996
cb-binarytrees           compiled          1.24       1.21    0.975        131        138    1.050
cb-binarytrees-st        compiled          5.94       5.27    0.887        131        105    0.800
cb-channel               compiled         24.24       9.22    0.380         19         11    0.565
cb-const-fold            compiled          1.72       1.81    1.053       1137       1395    1.228
cb-deriv                 compiled          0.96       0.86    0.896        423        423    0.999
cb-hashmap               compiled          0.41       0.40    0.977         11          8    0.714
cb-ilean-roundtrip       compiled          2.50       1.62    0.648        503        479    0.952
cb-io-compute            compiled          4.98       3.80    0.764        279        198    0.707
cb-iterators             compiled          0.05       0.03    0.567         20          9    0.465
cb-liasolver             compiled          0.40       0.19    0.460         66         61    0.923
cb-nat-repr              compiled          3.49       2.91    0.834          7          4    0.592
cb-parser                compiled          5.51       5.03    0.914         75         64    0.854
cb-phashmap              compiled          1.20       1.13    0.941         72         61    0.854
cb-qsort                 compiled          2.57       2.25    0.874          8          4    0.500
cb-rbmap                 compiled          1.00       0.57    0.575         83         82    0.984
cb-rbmap-checkpoint      compiled          2.57       2.79    1.087       2296       2295    1.000
cb-rbmap-fbip            compiled          0.83       0.32    0.390         83         84    1.007
cb-rbmap-library         compiled          1.00       0.70    0.698        157        144    0.917
cb-select                compiled          0.33       0.32    0.984         13         17    1.317
cb-sigma-iterator        compiled          0.17       0.04    0.234          7          4    0.577
cb-treemap               compiled          2.42       2.38    0.983         17         10    0.577
cb-unionfind             compiled          2.30       2.06    0.895         99         98    0.991
prog-cedar-authorize     programs          6.46       5.71    0.883         65         56    0.863
lake-incremental         build             0.83       0.52    0.624        306        381    1.243
lake-parallel            build             2.05       1.31    0.640        338       1949    5.765
lakefile-lean-custom     build             2.80       1.74    0.621        871       1570    1.803
precompile-tactics       build             6.34       2.23    0.352       1606       3176    1.977
cli-proof-edit           incremental      14.54       5.73    0.394        565        538    0.952
lsp-proof-edit           incremental      11.94       4.79    0.401        616       1277    2.075
lsp-soak                 incremental      16.16       8.16    0.505        552       1242    2.250
mathlib-edit-field-cli   incremental       5.67       3.30    0.582        740       1138    1.538
mathlib-edit-field-lsp   incremental       3.66       0.71    0.193        848       1161    1.369
mathlib-edit-matrix-cli  incremental      23.38      10.68    0.457       1099       1484    1.351
mathlib-edit-matrix-lsp  incremental      13.26       5.71    0.430       1131       1558    1.377
mathlib-edit-order-cli   incremental       6.86       5.54    0.807        694       1024    1.477
mathlib-edit-order-lsp   incremental       3.93       2.73    0.694        861       1172    1.360
dsp-portfolio            search            1.26       1.04    0.827        520       1125    2.163
tactic-tree              search           11.18       2.83    0.253        543       1198    2.206
repl-mathlib             prover           17.75       9.60    0.541       6763       8026    1.187
repl-multi-client        prover            1.57       0.67    0.429       1950       4266    2.188
library-search           mathlib          15.86       9.46    0.597       9717      11343    1.167
startup-tactics          mathlib          10.68       7.08    0.662       8781       9723    1.107
import-lean              workflow          0.69       0.31    0.454       1561       1650    1.057
import-lean-first        workflow          0.69       0.31    0.448       1560       1657    1.062
import-mathlib           workflow          3.09       3.23    1.044       6707       7356    1.097
import-mathlib-first     workflow          3.50       3.68    1.052       6703       7337    1.095
lake-mathlib-edit        workflow          6.71       3.11    0.463       1617       1963    1.214
lsp-open-mathlib         workflow          8.72       5.78    0.662       6723       6728    1.001
mathlib-headers          workflow          9.47       7.18    0.758        898       1515    1.687
proofs-100               workflow          3.69       4.06    1.099       6783       7303    1.077

geometric mean per category:
  build        time   0.544  rss   2.248  (4 programs)
  compiled     time   0.725  rss   0.812  (22 programs)
  compiler     time   0.464  rss   1.839  (1 program)
  elaboration  time   0.498  rss   1.435  (6 programs)
  incremental  time   0.463  rss   1.484  (9 programs)
  kernel       time   0.051  rss   1.596  (3 programs)
  mathlib      time   0.629  rss   1.137  (2 programs)
  programs     time   0.883  rss   0.863  (1 program)
  prover       time   0.482  rss   1.611  (2 programs)
  runtime      time   0.271  rss   0.833  (3 programs)
  search       time   0.458  rss   2.184  (2 programs)
  tactics      time   0.458  rss   1.440  (4 programs)
  workflow     time   0.699  rss   1.146  (8 programs)

geometric mean ratio over 67 programs: time 0.516, peak RSS 1.179
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.538, peak RSS 1.153

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base      +7 MiB  other    +125 MiB   settled: base      +4 MiB  other    +125 MiB
  lsp-soak                 base     +22 MiB  other    +140 MiB   settled: base     +17 MiB  other    +140 MiB
  mathlib-edit-field-lsp   base     +14 MiB  other     +50 MiB   settled: base      +4 MiB  other     +50 MiB
  mathlib-edit-matrix-lsp  base     +26 MiB  other    +130 MiB   settled: base     +26 MiB  other    +130 MiB
  mathlib-edit-order-lsp   base     +14 MiB  other     +93 MiB   settled: base      -4 MiB  other     +93 MiB
```
