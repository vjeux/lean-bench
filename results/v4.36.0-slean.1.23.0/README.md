# v4.36.0-slean.1.23.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.23.0 is 1.81 times as fast as Lean v4.36.0 (time 0.552, geometric mean). The sum of all of them is 310.4 s against 726.0 s, 2.34 times as fast. 8 of the 67 are slower than stock, by up to 30%. The largest process uses 1.22 times stock's memory.** Processor time is 1,053 s against 2,076 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.73 times as fast (0.578) and uses 1.20 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `cb-phashmap` | 1.13 | 1.47 | +30% |
| `import-mathlib-first` | 3.02 | 3.93 | +30% |
| `import-mathlib` | 3.37 | 4.04 | +20% |
| `proofs-100` | 3.62 | 4.18 | +16% |
| `cb-select` | 0.33 | 0.35 | +8% |
| `cb-const-fold` | 1.69 | 1.80 | +6% |
| `cb-treemap` | 2.39 | 2.49 | +4% |
| `cb-rbmap-checkpoint` | 2.67 | 2.71 | +1% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 46.4 s against 66.7 s (0.77 by geometric mean).

## Memory

47 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 6.3 times (2,196 MiB against 346), `kernel-check` 2.5 times (2,659 MiB against 1,073), `tactic-tree` 2.3 times (1,230 MiB against 538), `lsp-soak` 2.2 times (1,240 MiB against 565). With 1.22.0 the geometric mean was 1.20 in the same rounds.

## Against 1.22.0

1.22.0's published archive ran in the same rounds, after 1.23.0: 314.2 s in all, so 1.23.0 takes 1% less, and 1% less by geometric mean. By 5% or more, in one run each:

- **Faster:** `mathlib-edit-matrix-lsp` 7.37 → 6.10 s; `codegen` 12.01 → 10.08 s; `mathlib-edit-field-lsp` 0.83 → 0.72 s; `bv-sat` 16.11 → 14.70 s; `repl-multi-client` 0.72 → 0.66 s; `cb-ilean-roundtrip` 1.82 → 1.66 s; `cb-io-compute` 3.95 → 3.61 s; `lsp-soak` 8.54 → 7.86 s; `lsp-proof-edit` 4.73 → 4.43 s; `simp` 5.92 → 5.54 s; `cb-rbmap` 0.61 → 0.57 s; `cb-rbmap-checkpoint` 2.86 → 2.71 s; `cb-select` 0.37 → 0.35 s.
- **Slower:** `mathlib-edit-order-lsp` 3.03 → 3.67 s; `doomed-tc-search` 3.12 → 3.55 s; `big-proof` 2.64 → 2.95 s; `mathlib-edit-order-cli` 5.61 → 6.17 s; `cb-hashmap` 0.42 → 0.46 s; `cb-phashmap` 1.36 → 1.47 s; `prog-cedar-authorize` 5.83 → 6.29 s; `startup-tactics` 7.47 → 7.98 s; `interpreter` 1.44 → 1.53 s; `import-mathlib-first` 3.70 → 3.93 s; `cb-binarytrees-st` 5.32 → 5.62 s.

Eleven of the rows that took 5% longer or more than with 1.22.0 in a first look ran three times each by turns afterwards, on the same machine when it was quieter. The fastest of the three, then the median:

| Benchmark | 1.22.0, s | 1.23.0, s | | median, 1.22.0 | 1.23.0 |
|---|--:|--:|--:|--:|--:|
| `prog-cedar-authorize` | 5.81 | 6.39 | +10% | 5.84 | 6.41 |
| `cb-binarytrees-st` | 5.23 | 5.32 | +2% | 5.37 | 5.43 |
| `doomed-tc-search` | 2.97 | 2.99 | +1% | 3.01 | 3.20 |
| `cb-rbmap-fbip` | 0.32 | 0.32 | +0% | 0.32 | 0.32 |
| `cb-hashmap` | 0.41 | 0.40 | -1% | 0.42 | 0.41 |
| `mathlib-edit-order-cli` | 5.47 | 5.38 | -2% | 5.80 | 5.44 |
| `interpreter` | 1.41 | 1.38 | -2% | 1.42 | 1.43 |
| `cb-phashmap` | 1.16 | 1.13 | -2% | 1.18 | 1.15 |
| `big-proof` | 2.52 | 2.45 | -3% | 2.55 | 2.58 |
| `startup-tactics` | 8.17 | 7.83 | -4% | 8.40 | 7.84 |
| `mathlib-edit-order-lsp` | 2.80 | 2.67 | -5% | 2.88 | 2.74 |

- **`prog-cedar-authorize` is slower,** a program that each version compiles: by 10% here in each of the three runs. Started directly by turns, five times each, both versions' programs take the same time (medians 6.02 and 5.91 s), so where the difference comes from isn't known yet.
- **The other ten** are as fast as with 1.22.0; the first look was chance.

Seven compiled programs, each started many times by turns with stock Lean's and 1.22.0's (medians):

| Program | Stock, s | 1.22.0, s | 1.23.0, s | against stock | against 1.22.0 | runs |
|---|--:|--:|--:|--:|--:|--:|
| `cb-select` | 0.266 | 0.296 | 0.284 | +7% | -4% | 40 |
| `cb-rbmap-checkpoint` | 2.331 | 2.495 | 2.459 | +5% | -1% | 10 |
| `cb-const-fold` | 1.429 | 1.499 | 1.494 | +5% | -0% | 40 |
| `cb-treemap` | 1.894 | 1.986 | 1.973 | +4% | -1% | 10 |
| `cb-phashmap` | 0.905 | 0.961 | 0.942 | +4% | -2% | 40 |
| `cb-hashmap` | 0.335 | 0.332 | 0.327 | -2% | -2% | 40 |
| `cb-binarytrees-st` | 4.851 | 4.298 | 4.345 | -10% | +1% | 10 |

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked right before the round.
  - slean: the archive `slean-4.36.0-slean.1.23.0-linux.tar.zst` as it's published (commit `bf1738e5c9`, SHA-256 `074d2453b2af9d4c9296824a57f64eb592bec986593e8e4d24036368224de354`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.22.0-linux.tar.zst` (commit `bf745d63b6`, SHA-256 `d05b275dbf68fafee54e612faf0dbf76ac8ae5635c7164613b475f304c706ace`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 176 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Other work on the host: 1.5 to 54.8 processors busy, every five seconds (median 13.4, 341 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark stock Lean runs first, then slean 1.23.0, then 1.22.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 26, 2026, 20:09 to 20:37 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.23.0> --label slean-1.23.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.22.0> --label slean-1.22.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.23.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.23.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.53       8.36    0.618        923       1342    1.455
bv-sat                   tactics          20.00      14.70    0.735        870       1344    1.545
grind                    tactics          32.92      10.82    0.329       1581       1448    0.916
simp                     tactics          21.48       5.54    0.258        798       1502    1.882
doomed-tc-search         elaboration       7.22       3.55    0.491        853       1356    1.590
generated-data-heavy     elaboration      31.82      18.95    0.596       1372       2048    1.493
parser-macro             elaboration      29.50      14.07    0.477       1189       1645    1.384
pretty-print             elaboration       7.05       4.40    0.624       1623       1708    1.052
recursion-match          elaboration      31.98      20.75    0.649       1935       2043    1.056
structures               elaboration      18.00       5.08    0.282        528       1158    2.193
big-proof                kernel           54.50       2.95    0.054       2565       3206    1.250
kernel-check             kernel           91.43       4.78    0.052       1073       2659    2.477
kernel-reduce            kernel           26.20       4.06    0.155        964       1384    1.436
codegen                  compiler         22.91      10.08    0.440        772       1393    1.805
interpreter              runtime          23.73       1.53    0.064       1749       1229    0.703
layout-structs           runtime           1.25       0.61    0.484         67         53    0.787
native-runtime           runtime           9.60       7.92    0.825        123        123    0.998
cb-binarytrees           compiled          1.21       1.17    0.963        131        133    1.015
cb-binarytrees-st        compiled          6.47       5.62    0.869        131        102    0.779
cb-channel               compiled         25.14      10.23    0.407         21         12    0.547
cb-const-fold            compiled          1.69       1.80    1.060       1137       1394    1.226
cb-deriv                 compiled          0.95       0.85    0.892        423        422    0.997
cb-hashmap               compiled          0.46       0.46    0.996         13          7    0.528
cb-ilean-roundtrip       compiled          2.48       1.66    0.671        503        494    0.981
cb-io-compute            compiled          4.07       3.61    0.888        279        194    0.696
cb-iterators             compiled          0.05       0.03    0.637         18         11    0.633
cb-liasolver             compiled          0.40       0.33    0.828         67         76    1.132
cb-nat-repr              compiled          3.50       2.78    0.795          7          6    0.873
cb-parser                compiled          5.59       4.80    0.860         74         77    1.042
cb-phashmap              compiled          1.13       1.47    1.304         74         74    1.011
cb-qsort                 compiled          2.54       2.25    0.888          7          7    0.930
cb-rbmap                 compiled          1.00       0.57    0.568         83         83    0.996
cb-rbmap-checkpoint      compiled          2.67       2.71    1.014       2296       2293    0.999
cb-rbmap-fbip            compiled          0.88       0.35    0.395         83         83    0.995
cb-rbmap-library         compiled          0.99       0.77    0.778        156        159    1.019
cb-select                compiled          0.33       0.35    1.079         11         18    1.571
cb-sigma-iterator        compiled          0.17       0.04    0.234          7          5    0.714
cb-treemap               compiled          2.39       2.49    1.040         17          8    0.497
cb-unionfind             compiled          2.55       2.07    0.812         99        101    1.018
prog-cedar-authorize     programs          6.47       6.29    0.973         66         72    1.092
lake-incremental         build             0.83       0.57    0.684        311        382    1.229
lake-parallel            build             2.15       1.42    0.661        346       2196    6.336
lakefile-lean-custom     build             2.79       1.94    0.696        875       1622    1.855
precompile-tactics       build             6.58       2.55    0.388       1613       3258    2.020
cli-proof-edit           incremental      14.40       5.39    0.374        573        532    0.928
lsp-proof-edit           incremental      11.76       4.43    0.377        615       1317    2.141
lsp-soak                 incremental      16.20       7.86    0.486        565       1240    2.195
mathlib-edit-field-cli   incremental       5.60       3.62    0.647        756       1126    1.489
mathlib-edit-field-lsp   incremental       3.72       0.72    0.195        860       1194    1.387
mathlib-edit-matrix-cli  incremental      22.79      11.04    0.485       1110       1479    1.333
mathlib-edit-matrix-lsp  incremental      13.58       6.10    0.449       1120       1568    1.400
mathlib-edit-order-cli   incremental       7.74       6.17    0.797        681        977    1.434
mathlib-edit-order-lsp   incremental       3.95       3.67    0.929        853       1277    1.498
dsp-portfolio            search            1.54       1.13    0.733        524       1136    2.168
tactic-tree              search           11.07       3.02    0.273        538       1230    2.287
repl-mathlib             prover           18.49      10.69    0.578       6762       8025    1.187
repl-multi-client        prover            1.62       0.66    0.406       1942       4262    2.194
library-search           mathlib          16.01       9.75    0.609       9720      12055    1.240
startup-tactics          mathlib          10.71       7.98    0.745       8786      10353    1.178
import-lean              workflow          0.71       0.41    0.586       1560       1704    1.093
import-lean-first        workflow          0.73       0.41    0.554       1560       1708    1.095
import-mathlib           workflow          3.37       4.04    1.199       6703       7342    1.095
import-mathlib-first     workflow          3.02       3.93    1.303       6702       7357    1.098
lake-mathlib-edit        workflow          7.33       3.72    0.508       1614       1991    1.234
lsp-open-mathlib         workflow          9.27       6.51    0.702       6728       6710    0.997
mathlib-headers          workflow         10.23       7.57    0.740        898       1437    1.600
proofs-100               workflow          3.62       4.18    1.157       6783       7319    1.079

geometric mean per category:
  build        time   0.591  rss   2.324  (4 programs)
  compiled     time   0.768  rss   0.884  (22 programs)
  compiler     time   0.440  rss   1.805  (1 program)
  elaboration  time   0.502  rss   1.414  (6 programs)
  incremental  time   0.481  rss   1.490  (9 programs)
  kernel       time   0.076  rss   1.644  (3 programs)
  mathlib      time   0.674  rss   1.209  (2 programs)
  programs     time   0.973  rss   1.092  (1 program)
  prover       time   0.484  rss   1.614  (2 programs)
  runtime      time   0.295  rss   0.820  (3 programs)
  search       time   0.448  rss   2.227  (2 programs)
  tactics      time   0.443  rss   1.403  (4 programs)
  workflow     time   0.792  rss   1.150  (8 programs)

geometric mean ratio over 67 programs: time 0.552, peak RSS 1.220
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.578, peak RSS 1.196

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +21 MiB  other    +148 MiB   settled: base      +9 MiB  other    +148 MiB
  lsp-soak                 base     +16 MiB  other    +132 MiB   settled: base     +10 MiB  other    +132 MiB
  mathlib-edit-field-lsp   base      +7 MiB  other     +52 MiB   settled: base      +1 MiB  other     +52 MiB
  mathlib-edit-matrix-lsp  base     +13 MiB  other    +135 MiB   settled: base     +13 MiB  other    +135 MiB
  mathlib-edit-order-lsp   base     +15 MiB  other     +96 MiB   settled: base      -1 MiB  other     +96 MiB
```

`v4.36.0.json` and `slean-1.23.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
