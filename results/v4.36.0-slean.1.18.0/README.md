# v4.36.0-slean.1.18.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.18.0 is 1.64 times as fast as Lean v4.36.0 (time 0.609, geometric mean). The sum of all of them is 237.8 s against 491.4 s, 2.07 times as fast. 7 of the 67 are slower than stock, by up to 23%. The largest process uses 1.36 times stock's memory.** Processor time is 802 s against 1,365 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.57 times as fast (0.638) and uses 1.34 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.36 | 2.91 | +23% |
| `cb-const-fold` | 1.13 | 1.32 | +17% |
| `proofs-100` | 2.59 | 2.99 | +15% |
| `import-mathlib-first` | 2.39 | 2.66 | +11% |
| `cb-rbmap-checkpoint` | 2.02 | 2.16 | +7% |
| `cb-select` | 0.21 | 0.22 | +4% |
| `cb-hashmap` | 0.30 | 0.30 | +1% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 1.97 s, stock's 2.40; the first time 2.63 s, stock's 2.40 (medians of nine runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 29.1 s against 34.8 s (0.81 by geometric mean).

## Memory

54 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.7 times (1,896 MiB against 332), `structures` 2.7 times (1,372 MiB against 512), `lsp-soak` 2.7 times (1,434 MiB against 535), `repl-multi-client` 2.6 times (5,012 MiB against 1,895).

## Against 1.17.0

1.17.0's published archive ran in the same rounds, after 1.18.0: 247.6 s in all, and 1.18.0 takes 1.6% less by geometric mean; single ones vary by more than that from run to run. By 5% or more, in one run each: `big-proof` 18.04 → 10.82 s; `precompile-tactics` 2.78 → 2.20 s; `proofs-100` 3.25 → 2.99 s; `lake-parallel` 1.18 → 1.10 s; `cli-proof-edit` 5.25 → 4.91 s; `doomed-tc-search` 2.38 → 2.24 s; `simp` 4.96 → 4.70 s; `generated-data-heavy` 15.81 → 15.02 s; `cb-parser` 3.29 → 3.47 s; `cb-channel` 3.24 → 3.45 s; `cb-binarytrees` 0.55 → 0.60 s; `interpreter` 1.05 → 1.16 s. Afterwards `big-proof` ran three times each by turns, and those that had taken longer than with stock or with 1.17.0 five times each (medians): `big-proof` 18.06 → 10.72 s, stock 39.59; `cb-qsort` 1.87 → 1.96 s; `cb-nat-repr` 1.91 → 1.95 s; `cb-const-fold` 1.34 → 1.33 s; `cb-rbmap-checkpoint` 2.15 → 2.17 s; `cb-hashmap` 0.30 → 0.30 s; `cb-select` 0.21 → 0.22 s; `cb-parser` 3.12 → 3.11 s; `cb-channel` 3.24 → 3.23 s; `cb-binarytrees` 0.53 → 0.53 s; `interpreter` 1.04 → 1.04 s; `library-search` 7.79 → 7.74 s; `import-mathlib` 2.92 → 2.92 s; `import-mathlib-first` 3.01 → 2.91 s; `proofs-100` 3.23 → 3.19 s.

`cb-qsort`'s two programs have the same machine code in its sorting functions, which the linker put at another place.

What takes longer than with 1.12.0 wasn't measured again: see [1.16.0's page](../v4.36.0-slean.1.16.0/README.md#against-1150-and-1120).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.18.0-linux.tar.zst` (commit `8e438b4291`, SHA-256 `22d832096b3a7c77df78750e278497a56518fbacba858a820eb19f2875dadf56`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.17.0-linux.tar.zst` (commit `526254359f`, SHA-256 `ff9023d52de76f8aa1ec7352cc06085a52285dd5b17d9257258c6522ea5496ce`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D25, 160 processors in the container.
  - Memory: 314 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 6.5 to 18.0 every five seconds (median 8.5, 260 samples, the benchmarks' own threads included). Another machine than for 1.17.0's page, whose round had a median of 22.5: compare this page's sides with each other, not its seconds with that page's.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.18.0, then 1.17.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 19:00 to 19:21 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.18.0> --label slean-1.18.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.17.0> --label slean-1.17.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.18.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.18.0-linux@SLEAN_CDN=0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.04       6.55    0.652        908       1683    1.854
bv-sat                   tactics          15.07      11.43    0.758        866       1684    1.945
grind                    tactics          22.85       9.27    0.406       1573       1719    1.093
simp                     tactics          14.74       4.70    0.319        787       1745    2.216
doomed-tc-search         elaboration       4.99       2.24    0.449        849       1543    1.817
generated-data-heavy     elaboration      20.43      15.02    0.735       1361       2275    1.672
parser-macro             elaboration      17.58      10.18    0.579       1180       1856    1.574
pretty-print             elaboration       4.55       3.09    0.679       1610       2103    1.306
recursion-match          elaboration      23.05      15.53    0.674       1908       2495    1.308
structures               elaboration      11.23       3.82    0.341        512       1372    2.680
big-proof                kernel           39.33      10.82    0.275       2549       3134    1.230
kernel-check             kernel           67.97       3.65    0.054       1034       2715    2.626
kernel-reduce            kernel           19.62       3.44    0.175        954       1724    1.807
codegen                  compiler         14.78       8.19    0.554        761       1693    2.225
interpreter              runtime          15.89       1.16    0.073       1743       1431    0.821
layout-structs           runtime           0.86       0.38    0.442         68         57    0.835
native-runtime           runtime           5.96       5.09    0.853        122        124    1.012
cb-binarytrees           compiled          0.69       0.60    0.879        132        138    1.046
cb-binarytrees-st        compiled          4.51       3.23    0.715        132        106    0.804
cb-channel               compiled          5.40       3.45    0.638         16         12    0.767
cb-const-fold            compiled          1.13       1.32    1.169       1135       1396    1.230
cb-deriv                 compiled          0.78       0.63    0.812        422        424    1.004
cb-hashmap               compiled          0.30       0.30    1.013         12          8    0.637
cb-ilean-roundtrip       compiled          1.71       1.25    0.730        513        493    0.961
cb-io-compute            compiled          3.50       3.15    0.899        278        200    0.717
cb-iterators             compiled          0.03       0.02    0.804         18         13    0.685
cb-liasolver             compiled          0.30       0.26    0.885         65         79    1.226
cb-nat-repr              compiled          2.14       1.99    0.931          6          6    0.952
cb-parser                compiled          3.94       3.47    0.882         75         73    0.980
cb-phashmap              compiled          0.81       0.77    0.955         73         79    1.078
cb-qsort                 compiled          2.10       1.96    0.935          8          8    1.024
cb-rbmap                 compiled          0.62       0.41    0.657         84         86    1.014
cb-rbmap-checkpoint      compiled          2.02       2.16    1.069       2295       2297    1.001
cb-rbmap-fbip            compiled          0.60       0.28    0.460         84         87    1.027
cb-rbmap-library         compiled          0.66       0.56    0.860        151        156    1.035
cb-select                compiled          0.21       0.22    1.035         10         18    1.786
cb-sigma-iterator        compiled          0.10       0.03    0.280          6          6    0.968
cb-treemap               compiled          1.77       1.76    0.993         16         12    0.762
cb-unionfind             compiled          1.51       1.28    0.848        100        100    0.996
prog-cedar-authorize     programs          3.82       3.46    0.906         65         71    1.089
lake-incremental         build             0.61       0.39    0.640        304        398    1.309
lake-parallel            build             1.54       1.10    0.714        332       1896    5.703
lakefile-lean-custom     build             2.03       1.43    0.704        858       1815    2.116
precompile-tactics       build             4.51       2.20    0.487       1587       3360    2.118
cli-proof-edit           incremental       9.82       4.91    0.500        564        689    1.223
lsp-proof-edit           incremental       8.44       3.86    0.458        601       1515    2.520
lsp-soak                 incremental      11.75       7.01    0.597        535       1434    2.681
mathlib-edit-field-cli   incremental       3.75       2.57    0.685        733       1227    1.674
mathlib-edit-field-lsp   incremental       2.49       0.75    0.302        846       1504    1.778
mathlib-edit-matrix-cli  incremental      13.81       7.54    0.546       1093       1617    1.479
mathlib-edit-matrix-lsp  incremental       8.10       4.34    0.536       1114       1724    1.547
mathlib-edit-order-cli   incremental       4.71       3.97    0.842        666       1113    1.672
mathlib-edit-order-lsp   incremental       2.67       2.25    0.842        840       1512    1.800
dsp-portfolio            search            0.89       0.71    0.800        513       1299    2.533
tactic-tree              search            8.03       2.27    0.282        536       1364    2.547
repl-mathlib             prover           12.77       8.03    0.629       6749       7951    1.178
repl-multi-client        prover            1.16       0.56    0.483       1895       5012    2.645
library-search           mathlib          11.20       7.98    0.712       9681      11701    1.209
startup-tactics          mathlib           7.70       6.07    0.788       8761      10037    1.146
import-lean              workflow          0.51       0.31    0.595       1547       2105    1.361
import-lean-first        workflow          0.53       0.30    0.579       1548       2110    1.363
import-mathlib           workflow          2.36       2.91    1.231       6677       7677    1.150
import-mathlib-first     workflow          2.39       2.66    1.110       6675       7749    1.161
lake-mathlib-edit        workflow          5.19       3.20    0.616       1602       2431    1.518
lsp-open-mathlib         workflow          7.65       4.73    0.618       6700       7108    1.061
mathlib-headers          workflow          6.59       5.64    0.855        873       1511    1.732
proofs-100               workflow          2.59       2.99    1.153       6754       7763    1.149

geometric mean per category:
  build        time   0.630  rss   2.405  (4 programs)
  compiled     time   0.807  rss   0.962  (22 programs)
  compiler     time   0.554  rss   2.225  (1 program)
  elaboration  time   0.557  rss   1.673  (6 programs)
  incremental  time   0.565  rss   1.769  (9 programs)
  kernel       time   0.137  rss   1.800  (3 programs)
  mathlib      time   0.749  rss   1.177  (2 programs)
  programs     time   0.906  rss   1.089  (1 program)
  prover       time   0.551  rss   1.765  (2 programs)
  runtime      time   0.302  rss   0.885  (3 programs)
  search       time   0.475  rss   2.540  (2 programs)
  tactics      time   0.503  rss   1.719  (4 programs)
  workflow     time   0.805  rss   1.295  (8 programs)

geometric mean ratio over 67 programs: time 0.609, peak RSS 1.363
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.638, peak RSS 1.335

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +22 MiB  other    +140 MiB   settled: base      +8 MiB  other    +140 MiB
  lsp-soak                 base     +18 MiB  other    +121 MiB   settled: base      +6 MiB  other    +121 MiB
  mathlib-edit-field-lsp   base     +24 MiB  other     +50 MiB   settled: base      +7 MiB  other     +50 MiB
  mathlib-edit-matrix-lsp  base     +28 MiB  other    +152 MiB   settled: base     +12 MiB  other    +152 MiB
  mathlib-edit-order-lsp   base      +8 MiB  other     +90 MiB   settled: base      -4 MiB  other     +90 MiB
```

`v4.36.0.json` and `slean-1.18.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
