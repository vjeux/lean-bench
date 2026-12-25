# v4.36.0-slean.1.19.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.19.0 is 1.66 times as fast as Lean v4.36.0 (time 0.604, geometric mean). The sum of all of them is 240.4 s against 500.5 s, 2.08 times as fast. 8 of the 67 are slower than stock, by up to 22%. The largest process uses 1.34 times stock's memory.** Processor time is 812 s against 1,393 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.58 times as fast (0.632) and uses 1.31 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib-first` | 2.42 | 2.95 | +22% |
| `proofs-100` | 2.64 | 3.15 | +20% |
| `import-mathlib` | 2.36 | 2.80 | +19% |
| `cb-const-fold` | 1.16 | 1.37 | +19% |
| `cb-rbmap-checkpoint` | 2.00 | 2.13 | +6% |
| `cb-phashmap` | 0.78 | 0.82 | +4% |
| `cb-select` | 0.21 | 0.21 | +3% |
| `cb-hashmap` | 0.30 | 0.30 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` takes 1.97 s, stock's 2.40 (medians of nine runs by turns, measured with 1.18.0). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 29.3 s against 37.3 s (0.79 by geometric mean).

## Memory

52 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.6 times (1,883 MiB against 334), `structures` 2.7 times (1,380 MiB against 513), `repl-multi-client` 2.7 times (5,044 MiB against 1,884), `kernel-check` 2.7 times (2,728 MiB against 1,022).

## Against 1.18.0

1.18.0's published archive ran in the same rounds, after 1.19.0, and takes as long: 240.5 s in all, and by geometric mean 0.2% more than 1.19.0. By 5% or more, in one run each: `import-mathlib` 3.04 → 2.80 s; `mathlib-edit-order-cli` 4.25 → 3.93 s; `cb-qsort` 1.96 → 1.84 s; `cb-binarytrees-st` 3.23 → 3.44 s.

Seven that took longer than with it ran five times each by turns afterwards, the fastest of the five: `cb-binarytrees-st` 3.19 → 3.41 s; `cb-nat-repr` 1.93 → 2.02 s; `lsp-proof-edit` 3.88 → 4.01 s; `big-proof` 10.67 → 10.98 s; `mathlib-edit-matrix-lsp` 4.42 → 4.47 s; `structures` 3.83 → 3.84 s; `tactic-tree` 2.26 → 2.27 s. So four of them take longer, by 7, 4, 4 and 3%: `cb-binarytrees-st`, `cb-nat-repr`, `lsp-proof-edit` and `big-proof`. The machine code of `cb-binarytrees-st` and of the runtime's functions that it calls is the same in both programs, at other places.

What takes longer than with 1.12.0 wasn't measured again: see [1.16.0's page](../v4.36.0-slean.1.16.0/README.md#against-1150-and-1120).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.19.0-linux.tar.zst` (commit `34bb999768`, SHA-256 `6eb6eb4dc087cd639d4d800791edf38ae812caf2d7c6eaec5ee00eec510961fb`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.18.0-linux.tar.zst` (commit `8e438b4291`, SHA-256 `22d832096b3a7c77df78750e278497a56518fbacba858a820eb19f2875dadf56`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network. `repl-mathlib` ran after the others: its program's source wasn't there in the first round.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D25, 160 processors in the container.
  - Memory: 314 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 10.0 to 22.5 every five seconds (median 13.9, 258 samples, the benchmarks' own threads included). The same machine as for 1.18.0's page.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.19.0, then 1.18.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 21:34 to 21:55 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.19.0> --label slean-1.19.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.18.0> --label slean-1.18.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <a prepared stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.19.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.19.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.04       6.66    0.663        905       1703    1.883
bv-sat                   tactics          14.84      11.50    0.775        868       1688    1.944
grind                    tactics          23.29       9.21    0.395       1568       1732    1.105
simp                     tactics          15.03       4.49    0.299        792       1750    2.209
doomed-tc-search         elaboration       5.17       2.27    0.439        848       1544    1.820
generated-data-heavy     elaboration      20.44      15.43    0.755       1366       2328    1.704
parser-macro             elaboration      17.74      10.21    0.576       1179       1860    1.577
pretty-print             elaboration       4.60       3.14    0.683       1614       2104    1.304
recursion-match          elaboration      23.03      15.78    0.685       1920       2533    1.319
structures               elaboration      11.39       3.90    0.342        513       1380    2.691
big-proof                kernel           39.53      11.25    0.285       2559       3130    1.223
kernel-check             kernel           69.46       3.85    0.055       1022       2728    2.670
kernel-reduce            kernel           20.40       3.69    0.181        956       1750    1.831
codegen                  compiler         15.57       8.47    0.544        762       1684    2.211
interpreter              runtime          15.78       1.04    0.066       1741       1445    0.830
layout-structs           runtime           0.87       0.38    0.442         68         58    0.854
native-runtime           runtime           6.12       5.12    0.836        123        124    1.011
cb-binarytrees           compiled          0.68       0.54    0.787        132        138    1.047
cb-binarytrees-st        compiled          4.48       3.44    0.767        132        104    0.786
cb-channel               compiled          7.93       3.27    0.413         18         10    0.538
cb-const-fold            compiled          1.16       1.37    1.189       1139       1395    1.224
cb-deriv                 compiled          0.79       0.65    0.821        422        424    1.005
cb-hashmap               compiled          0.30       0.30    1.021         12         11    0.855
cb-ilean-roundtrip       compiled          1.73       1.27    0.736        513        495    0.965
cb-io-compute            compiled          3.43       3.35    0.978        278        197    0.708
cb-iterators             compiled          0.03       0.02    0.823         18         12    0.679
cb-liasolver             compiled          0.30       0.27    0.888         67         77    1.157
cb-nat-repr              compiled          2.14       2.06    0.964          6          6    0.952
cb-parser                compiled          4.06       3.43    0.846         75         77    1.031
cb-phashmap              compiled          0.78       0.82    1.041         71         77    1.086
cb-qsort                 compiled          2.08       1.84    0.886          8          6    0.723
cb-rbmap                 compiled          0.64       0.41    0.636         84         84    0.998
cb-rbmap-checkpoint      compiled          2.00       2.13    1.064       2297       2294    0.999
cb-rbmap-fbip            compiled          0.59       0.28    0.477         84         84    0.995
cb-rbmap-library         compiled          0.66       0.58    0.882        155        159    1.028
cb-select                compiled          0.21       0.21    1.030         14         18    1.296
cb-sigma-iterator        compiled          0.11       0.03    0.249          6          4    0.645
cb-treemap               compiled          1.77       1.77    0.999         16         15    0.890
cb-unionfind             compiled          1.45       1.27    0.872         98        100    1.018
prog-cedar-authorize     programs          3.86       3.38    0.874         65         71    1.090
lake-incremental         build             0.62       0.37    0.601        303        404    1.333
lake-parallel            build             1.54       1.13    0.734        334       1883    5.637
lakefile-lean-custom     build             2.17       1.42    0.657        865       1786    2.064
precompile-tactics       build             4.62       2.29    0.495       1590       3351    2.107
cli-proof-edit           incremental      10.01       5.03    0.502        563        691    1.227
lsp-proof-edit           incremental       8.38       4.00    0.477        598       1498    2.503
lsp-soak                 incremental      12.02       6.91    0.575        559       1427    2.551
mathlib-edit-field-cli   incremental       3.83       2.60    0.678        730       1227    1.682
mathlib-edit-field-lsp   incremental       2.45       0.75    0.307        850       1504    1.771
mathlib-edit-matrix-cli  incremental      13.76       7.63    0.555       1099       1612    1.467
mathlib-edit-matrix-lsp  incremental       8.07       4.49    0.557       1120       1709    1.526
mathlib-edit-order-cli   incremental       4.71       3.93    0.835        658       1121    1.705
mathlib-edit-order-lsp   incremental       2.79       2.16    0.776        845       1510    1.788
dsp-portfolio            search            0.86       0.71    0.823        512       1297    2.533
tactic-tree              search            7.98       2.33    0.292        540       1360    2.520
repl-mathlib             prover           13.34       7.89    0.592       6750       7953    1.178
repl-multi-client        prover            1.16       0.57    0.488       1884       5044    2.677
library-search           mathlib          11.80       7.93    0.672       9691      11724    1.210
startup-tactics          mathlib           7.68       5.78    0.753       8756      10054    1.148
import-lean              workflow          0.53       0.31    0.578       1550       2104    1.358
import-lean-first        workflow          0.53       0.30    0.570       1546       2119    1.371
import-mathlib           workflow          2.36       2.80    1.190       6674       7781    1.166
import-mathlib-first     workflow          2.42       2.95    1.220       6680       7767    1.163
lake-mathlib-edit        workflow          5.31       3.30    0.622       1604       2422    1.510
lsp-open-mathlib         workflow          7.77       4.86    0.625       6701       7083    1.057
mathlib-headers          workflow          6.68       5.69    0.852        876       1516    1.730
proofs-100               workflow          2.64       3.15    1.196       6751       7760    1.149

geometric mean per category:
  build        time   0.615  rss   2.391  (4 programs)
  compiled     time   0.794  rss   0.917  (22 programs)
  compiler     time   0.544  rss   2.211  (1 program)
  elaboration  time   0.559  rss   1.682  (6 programs)
  incremental  time   0.564  rss   1.757  (9 programs)
  kernel       time   0.142  rss   1.815  (3 programs)
  mathlib      time   0.711  rss   1.179  (2 programs)
  programs     time   0.874  rss   1.090  (1 program)
  prover       time   0.537  rss   1.776  (2 programs)
  runtime      time   0.290  rss   0.895  (3 programs)
  search       time   0.490  rss   2.527  (2 programs)
  tactics      time   0.496  rss   1.729  (4 programs)
  workflow     time   0.812  rss   1.297  (8 programs)

geometric mean ratio over 67 programs: time 0.604, peak RSS 1.342
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.632, peak RSS 1.313

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +23 MiB  other    +141 MiB   settled: base     +12 MiB  other    +141 MiB
  lsp-soak                 base     +26 MiB  other    +117 MiB   settled: base     +14 MiB  other    +117 MiB
  mathlib-edit-field-lsp   base     +20 MiB  other     +45 MiB   settled: base      +7 MiB  other     +45 MiB
  mathlib-edit-matrix-lsp  base     +52 MiB  other    +145 MiB   settled: base     +30 MiB  other    +145 MiB
  mathlib-edit-order-lsp   base     +16 MiB  other    +106 MiB   settled: base      -5 MiB  other    +106 MiB
```

`v4.36.0.json` and `slean-1.19.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
