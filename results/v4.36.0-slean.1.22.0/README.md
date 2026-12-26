# v4.36.0-slean.1.22.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.22.0 is 1.81 times as fast as Lean v4.36.0 (time 0.551, geometric mean). The sum of all of them is 308.2 s against 730.7 s, 2.37 times as fast. 10 of the 67 are slower than stock, by up to 25%. The largest process uses 1.20 times stock's memory.** Processor time is 1,025 s against 2,086 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.74 times as fast (0.576) and uses 1.17 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib-first` | 2.99 | 3.73 | +25% |
| `import-mathlib` | 3.07 | 3.76 | +22% |
| `proofs-100` | 3.63 | 4.13 | +14% |
| `cb-rbmap-checkpoint` | 2.44 | 2.69 | +10% |
| `cb-phashmap` | 1.11 | 1.18 | +6% |
| `cb-binarytrees` | 1.16 | 1.23 | +6% |
| `cb-const-fold` | 1.71 | 1.79 | +5% |
| `cb-select` | 0.35 | 0.37 | +4% |
| `cb-hashmap` | 0.42 | 0.43 | +2% |
| `cb-treemap` | 2.39 | 2.44 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 46.5 s against 65.4 s (0.78 by geometric mean).

## Memory

46 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 6.4 times (2,164 MiB against 339), `kernel-check` 2.5 times (2,664 MiB against 1,062), `tactic-tree` 2.3 times (1,228 MiB against 540), `repl-multi-client` 2.2 times (4,234 MiB against 1,908). With 1.21.0 the geometric mean was 1.28 in the same rounds.

## Against 1.21.0

1.21.0's published archive ran in the same rounds, after 1.22.0: 323.6 s in all, so 1.22.0 takes 5% less, and 3% less by geometric mean. By 5% or more, in one run each:

- **Faster:** `lsp-proof-edit` 5.55 → 4.56 s; `codegen` 11.92 → 10.41 s; `parser-macro` 15.50 → 13.69 s; `tactic-tree` 3.32 → 2.97 s; `lsp-soak` 9.03 → 8.11 s; `generated-data-heavy` 21.86 → 19.76 s; `recursion-match` 22.97 → 20.95 s; `kernel-reduce` 4.99 → 4.58 s; `kernel-check` 5.20 → 4.77 s; `lakefile-lean-custom` 2.00 → 1.83 s; `grind` 12.19 → 11.21 s; `cb-nat-repr` 3.03 → 2.79 s; `cb-sigma-iterator` 0.047 → 0.043 s; `cb-liasolver` 0.37 → 0.35 s; `pretty-print` 4.60 → 4.29 s; `cb-unionfind` 2.21 → 2.07 s; `library-search` 9.74 → 9.11 s; `mathlib-edit-order-lsp` 3.09 → 2.90 s; `prog-cedar-authorize` 6.46 → 6.06 s; `mathlib-edit-matrix-lsp` 6.44 → 6.04 s; `cli-proof-edit` 5.90 → 5.57 s.
- **Slower:** `cb-iterators` 0.031 → 0.034 s; `cb-select` 0.35 → 0.37 s; `precompile-tactics` 2.63 → 2.78 s; `cb-binarytrees` 1.17 → 1.23 s.

Ten ran five times each by turns afterwards: three of those four, and others that are slower than stock. The fastest of the five, then the median:

| Benchmark | 1.21.0, s | 1.22.0, s | | median, 1.21.0 | 1.22.0 | fastest, stock |
|---|--:|--:|--:|--:|--:|--:|
| `import-mathlib` | 3.50 | 3.65 | +4% | 3.71 | 3.69 | 2.91 |
| `cb-select` | 0.35 | 0.36 | +4% | 0.35 | 0.37 | 0.33 |
| `import-mathlib-first` | 3.50 | 3.65 | +4% | 3.66 | 3.70 | 2.94 |
| `cb-binarytrees` | 1.10 | 1.10 | +0% | 1.14 | 1.17 | 1.13 |
| `precompile-tactics` | 2.38 | 2.37 | -0% | 2.45 | 2.43 | 6.22 |
| `proofs-100` | 3.83 | 3.82 | -0% | 3.88 | 3.86 | 3.50 |
| `cb-phashmap` | 1.18 | 1.18 | -0% | 1.20 | 1.18 | 1.12 |
| `cb-binarytrees-st` | 5.29 | 5.25 | -1% | 5.34 | 5.26 | 5.89 |
| `bv-lrat` | 8.15 | 8.07 | -1% | 8.17 | 8.11 | 13.31 |
| `cb-hashmap` | 0.41 | 0.41 | -1% | 0.42 | 0.41 | 0.41 |

- **`cb-select`** is slower: 40 runs of the program alone, by turns: 351 → 366 ms in the middle, 4% more.
- **`import-mathlib`, `import-mathlib-first`:** two of 1.21.0's five runs were quicker than all others of both, and the middle ones are the same.
- **`cb-iterators`, `cb-binarytrees`:** not slower. 40 runs of the programs alone, by turns: 30.2 → 28.5 ms, and 1,184 → 1,197 ms where one run differs from the next by up to 200.
- **`precompile-tactics`, `bv-lrat`:** not slower either, by the five runs.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked right before the round.
  - slean: the archive `slean-4.36.0-slean.1.22.0-linux.tar.zst` as it's published (commit `bf745d63b6`, SHA-256 `d05b275dbf68fafee54e612faf0dbf76ac8ae5635c7164613b475f304c706ace`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.21.0-linux.tar.zst` (commit `7894f55328`, SHA-256 `8ffe6e96c943869ba5cd306596ae457d996fd62b97324c0cbab67fa7313a2ed6`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 176 processors in the container. Another machine than for 1.21.0's page, and a slower one: compare the ratios of the two pages, not their seconds.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 9.0 to 25.6 every five seconds (median 19.3, 353 samples, the benchmarks' own threads included). What others on the host used: 10.9 processors in the middle, 2.4 to 44.7.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program and of `prog-cedar-authorize`'s packages were copied the same way, and each side built them.
- **Method.** At every benchmark stock Lean runs first, then slean 1.22.0, then 1.21.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 26, 2026, 11:32 to 12:01 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.22.0> --label slean-1.22.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.21.0> --label slean-1.21.0 \
  --runs 1 --fresh-home --mathlib-cache never --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.22.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.22.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.65       8.54    0.626        912       1351    1.481
bv-sat                   tactics          20.16      14.38    0.713        870       1372    1.577
grind                    tactics          33.52      11.21    0.334       1577       1459    0.925
simp                     tactics          21.72       5.81    0.268        794       1516    1.909
doomed-tc-search         elaboration       7.52       3.27    0.435        862       1375    1.595
generated-data-heavy     elaboration      31.35      19.76    0.630       1363       2034    1.492
parser-macro             elaboration      30.43      13.69    0.450       1184       1652    1.395
pretty-print             elaboration       6.85       4.29    0.626       1620       1667    1.029
recursion-match          elaboration      32.82      20.95    0.638       1932       2102    1.088
structures               elaboration      18.05       5.33    0.295        528       1159    2.196
big-proof                kernel           55.47       2.61    0.047       2553       3287    1.288
kernel-check             kernel           94.76       4.77    0.050       1062       2664    2.508
kernel-reduce            kernel           27.32       4.58    0.168        959       1391    1.450
codegen                  compiler         22.50      10.41    0.463        769       1380    1.796
interpreter              runtime          23.70       1.41    0.059       1748       1238    0.708
layout-structs           runtime           1.25       0.65    0.519         67         54    0.805
native-runtime           runtime           9.35       8.03    0.859        125        123    0.986
cb-binarytrees           compiled          1.16       1.23    1.058        131        136    1.034
cb-binarytrees-st        compiled          5.96       5.29    0.887        131        105    0.797
cb-channel               compiled         24.83      10.34    0.416         21         14    0.679
cb-const-fold            compiled          1.71       1.79    1.048       1137       1392    1.225
cb-deriv                 compiled          0.98       0.85    0.874        423        423    0.999
cb-hashmap               compiled          0.42       0.43    1.025         13          6    0.444
cb-ilean-roundtrip       compiled          2.52       1.84    0.731        509        495    0.973
cb-io-compute            compiled          4.12       3.64    0.883        279        198    0.710
cb-iterators             compiled          0.05       0.03    0.707         18          7    0.389
cb-liasolver             compiled          0.40       0.35    0.867         67         79    1.174
cb-nat-repr              compiled          3.40       2.79    0.819          7          4    0.592
cb-parser                compiled          5.55       5.20    0.938         76         79    1.050
cb-phashmap              compiled          1.11       1.18    1.063         72         78    1.083
cb-qsort                 compiled          2.55       2.25    0.884          7          4    0.606
cb-rbmap                 compiled          1.07       0.63    0.593         83         82    0.989
cb-rbmap-checkpoint      compiled          2.44       2.69    1.101       2296       2295    1.000
cb-rbmap-fbip            compiled          0.82       0.32    0.393         85         83    0.979
cb-rbmap-library         compiled          1.00       0.77    0.768        154        159    1.031
cb-select                compiled          0.35       0.37    1.041         11         18    1.571
cb-sigma-iterator        compiled          0.21       0.04    0.208          7          3    0.394
cb-treemap               compiled          2.39       2.44    1.023         16         12    0.739
cb-unionfind             compiled          2.41       2.07    0.857         99         98    0.987
prog-cedar-authorize     programs          6.49       6.06    0.934         66         73    1.110
lake-incremental         build             0.83       0.56    0.677        306        370    1.210
lake-parallel            build             2.05       1.44    0.703        339       2164    6.389
lakefile-lean-custom     build             2.87       1.83    0.638        862       1574    1.827
precompile-tactics       build             6.67       2.78    0.417       1604       3218    2.007
cli-proof-edit           incremental      15.04       5.57    0.370        571        539    0.943
lsp-proof-edit           incremental      12.47       4.56    0.366        606       1289    2.128
lsp-soak                 incremental      17.01       8.11    0.477        556       1230    2.215
mathlib-edit-field-cli   incremental       5.79       3.81    0.659        746       1126    1.510
mathlib-edit-field-lsp   incremental       3.85       0.82    0.212        843       1161    1.377
mathlib-edit-matrix-cli  incremental      22.93      11.04    0.482       1102       1453    1.318
mathlib-edit-matrix-lsp  incremental      13.65       6.04    0.443       1120       1544    1.379
mathlib-edit-order-cli   incremental       6.96       5.39    0.775        676        984    1.455
mathlib-edit-order-lsp   incremental       3.87       2.90    0.748        839       1267    1.509
dsp-portfolio            search            1.33       1.10    0.824        517       1140    2.206
tactic-tree              search           11.03       2.97    0.269        540       1228    2.274
repl-mathlib             prover           18.04      10.15    0.563       6760       8040    1.189
repl-multi-client        prover            1.56       0.69    0.442       1908       4234    2.219
library-search           mathlib          15.81       9.11    0.576       9707      12067    1.243
startup-tactics          mathlib          10.55       7.25    0.687       8783      10285    1.171
import-lean              workflow          0.67       0.36    0.535       1555       1664    1.070
import-lean-first        workflow          0.73       0.37    0.510       1556       1680    1.079
import-mathlib           workflow          3.07       3.76    1.224       6694       7339    1.096
import-mathlib-first     workflow          2.99       3.73    1.248       6697       7310    1.092
lake-mathlib-edit        workflow          6.70       3.66    0.547       1605       1977    1.232
lsp-open-mathlib         workflow          8.84       6.44    0.729       6718       6657    0.991
mathlib-headers          workflow          9.42       7.32    0.777        890       1434    1.612
proofs-100               workflow          3.63       4.13    1.139       6770       7313    1.080

geometric mean per category:
  build        time   0.596  rss   2.307  (4 programs)
  compiled     time   0.777  rss   0.832  (22 programs)
  compiler     time   0.463  rss   1.796  (1 program)
  elaboration  time   0.494  rss   1.419  (6 programs)
  incremental  time   0.470  rss   1.493  (9 programs)
  kernel       time   0.073  rss   1.673  (3 programs)
  mathlib      time   0.629  rss   1.206  (2 programs)
  programs     time   0.934  rss   1.110  (1 program)
  prover       time   0.498  rss   1.624  (2 programs)
  runtime      time   0.298  rss   0.826  (3 programs)
  search       time   0.471  rss   2.239  (2 programs)
  tactics      time   0.447  rss   1.425  (4 programs)
  workflow     time   0.787  rss   1.144  (8 programs)

geometric mean ratio over 67 programs: time 0.551, peak RSS 1.198
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.576, peak RSS 1.173

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +28 MiB  other    +124 MiB   settled: base     +17 MiB  other    +124 MiB
  lsp-soak                 base     +22 MiB  other    +122 MiB   settled: base     +15 MiB  other    +122 MiB
  mathlib-edit-field-lsp   base     +26 MiB  other     +54 MiB   settled: base     +14 MiB  other     +54 MiB
  mathlib-edit-matrix-lsp  base     +21 MiB  other    +142 MiB   settled: base     +21 MiB  other    +142 MiB
  mathlib-edit-order-lsp   base     +19 MiB  other     +94 MiB   settled: base      +1 MiB  other     +94 MiB
```

`v4.36.0.json` and `slean-1.22.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
