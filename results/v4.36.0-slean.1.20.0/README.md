# v4.36.0-slean.1.20.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.20.0 is 1.63 times as fast as Lean v4.36.0 (time 0.613, geometric mean). The sum of all of them is 261.3 s against 535.2 s, 2.05 times as fast. 6 of the 67 are slower than stock, by up to 37%. The largest process uses 1.36 times stock's memory.** Processor time is 846 s against 1,429 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.56 times as fast (0.643) and uses 1.33 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `proofs-100` | 2.71 | 3.71 | +37% |
| `import-mathlib-first` | 2.21 | 2.88 | +30% |
| `import-mathlib` | 2.43 | 2.97 | +22% |
| `cb-const-fold` | 1.45 | 1.65 | +14% |
| `cb-rbmap-checkpoint` | 2.21 | 2.39 | +8% |
| `cb-select` | 0.21 | 0.22 | +5% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` takes 1.97 s, stock's 2.40 (medians of nine runs by turns, measured with 1.18.0). The package that slean's `lake exe cache get` installs isn't measured. In five runs each by turns afterwards (below), the fastest of the five, `proofs-100` took 3.11 s against stock's 2.62, 19% longer.
- **`cb-…`:** programs that each side compiles. All 22 together take 30.1 s against 37.8 s (0.78 by geometric mean).

## Memory

54 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.7 times (1,888 MiB against 330), `structures` 2.7 times (1,372 MiB against 509), `kernel-check` 2.7 times (2,747 MiB against 1,031), `repl-multi-client` 2.7 times (5,013 MiB against 1,888).

## Against 1.19.0

1.19.0's published archive ran in the same rounds, after 1.20.0, and takes as long: 261.7 s in all, and by geometric mean 0.6% more than 1.20.0. By 5% or more, in one run each: `lake-incremental` 0.49 → 0.40 s; `codegen` 11.23 → 9.42 s; `cb-rbmap` 0.43 → 0.38 s; `cb-rbmap-library` 0.58 → 0.51 s; `cb-nat-repr` 2.11 → 1.89 s; `cb-binarytrees-st` 3.77 → 3.39 s; `cb-rbmap-fbip` 0.29 → 0.26 s; `cb-hashmap` 0.32 → 0.30 s; `grind` 10.74 → 9.99 s; `layout-structs` 0.44 → 0.41 s; `precompile-tactics` 2.72 → 2.54 s; `lsp-open-mathlib` 6.08 → 5.69 s; `kernel-reduce` 4.07 → 4.28 s; `structures` 4.48 → 4.86 s; `native-runtime` 5.18 → 5.72 s; `pretty-print` 3.33 → 3.81 s; `cb-binarytrees` 0.58 → 0.67 s; `proofs-100` 3.19 → 3.71 s; `doomed-tc-search` 2.48 → 3.16 s.

Twelve, among them all eleven that took 3% longer than with it or more in that one run, ran five times each by turns afterwards, the fastest of the five: `cb-select` 0.21 → 0.22 s; `kernel-reduce` 3.48 → 3.61 s; `cb-qsort` 1.82 → 1.88 s; `mathlib-headers` 5.60 → 5.70 s; `cb-binarytrees` 0.53 → 0.54 s; `pretty-print` 3.12 → 3.14 s; `proofs-100` 3.11 → 3.11 s; `doomed-tc-search` 2.25 → 2.24 s; `native-runtime` 5.18 → 5.14 s; `kernel-check` 3.85 → 3.79 s; `structures` 3.91 → 3.81 s; `cb-binarytrees-st` 3.42 → 3.18 s. So `cb-select` takes 4% longer, `kernel-reduce` takes 4% longer, `cb-qsort` takes 3% longer, `mathlib-headers` takes 2% longer, and the other eight don't.

What takes longer than with 1.12.0 wasn't measured again: see [1.16.0's page](../v4.36.0-slean.1.16.0/README.md#against-1150-and-1120).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.20.0-linux.tar.zst` (commit `b581f9a8c9`, SHA-256 `240df00b93561d5027f47a70ff6024bc2a995cf5cc663fee4f60d97ccd02168c`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.19.0-linux.tar.zst` (commit `34bb999768`, SHA-256 `6eb6eb4dc087cd639d4d800791edf38ae812caf2d7c6eaec5ee00eec510961fb`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D25, 160 processors in the container.
  - Memory: 314 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 15.0 to 55.3 every five seconds (median 29.7, 280 samples, the benchmarks' own threads included). The same machine as for 1.19.0's page.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.20.0, then 1.19.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 26, 2026, 03:04 to 03:28 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.20.0> --label slean-1.20.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.19.0> --label slean-1.19.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <a prepared stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.20.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.20.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.54       6.87    0.652        898       1696    1.888
bv-sat                   tactics          16.02      12.14    0.757        866       1698    1.961
grind                    tactics          27.23       9.99    0.367       1572       1729    1.100
simp                     tactics          16.74       4.76    0.285        787       1742    2.213
doomed-tc-search         elaboration       5.73       3.16    0.551        843       1532    1.817
generated-data-heavy     elaboration      23.17      17.59    0.759       1365       2321    1.701
parser-macro             elaboration      18.62      12.21    0.656       1182       1862    1.576
pretty-print             elaboration       4.72       3.81    0.807       1612       2112    1.310
recursion-match          elaboration      24.99      17.37    0.695       1914       2510    1.312
structures               elaboration      11.78       4.86    0.413        509       1372    2.696
big-proof                kernel           44.66      12.49    0.280       2569       3128    1.218
kernel-check             kernel           74.78       4.26    0.057       1031       2747    2.663
kernel-reduce            kernel           22.68       4.28    0.189        953       1719    1.804
codegen                  compiler         16.98       9.42    0.555        760       1664    2.191
interpreter              runtime          16.60       1.11    0.067       1742       1438    0.825
layout-structs           runtime           0.91       0.41    0.451         66         57    0.857
native-runtime           runtime           6.03       5.72    0.948        124        124    0.996
cb-binarytrees           compiled          0.72       0.67    0.929        130        138    1.059
cb-binarytrees-st        compiled          4.55       3.39    0.743        132        104    0.786
cb-channel               compiled          6.46       3.39    0.526         18         11    0.607
cb-const-fold            compiled          1.45       1.65    1.141       1137       1395    1.227
cb-deriv                 compiled          0.83       0.65    0.781        422        426    1.010
cb-hashmap               compiled          0.31       0.30    0.967         12         11    0.862
cb-ilean-roundtrip       compiled          1.71       1.26    0.735        513        497    0.968
cb-io-compute            compiled          4.05       3.56    0.881        260        200    0.766
cb-iterators             compiled          0.03       0.02    0.813         18         12    0.679
cb-liasolver             compiled          0.31       0.30    0.966         65         75    1.164
cb-nat-repr              compiled          2.33       1.89    0.811          6          6    0.952
cb-parser                compiled          3.99       3.53    0.884         75         79    1.053
cb-phashmap              compiled          0.84       0.79    0.947         73         78    1.067
cb-qsort                 compiled          2.22       1.90    0.858          6          6    0.952
cb-rbmap                 compiled          0.62       0.38    0.613         82         86    1.041
cb-rbmap-checkpoint      compiled          2.21       2.39    1.082       2295       2296    1.001
cb-rbmap-fbip            compiled          0.60       0.26    0.433         84         86    1.019
cb-rbmap-library         compiled          0.66       0.51    0.775        153        161    1.051
cb-select                compiled          0.21       0.22    1.051         14         14    0.979
cb-sigma-iterator        compiled          0.10       0.03    0.280          6          8    1.355
cb-treemap               compiled          2.01       1.75    0.869         16         12    0.736
cb-unionfind             compiled          1.62       1.28    0.792         98        103    1.044
prog-cedar-authorize     programs          3.84       3.42    0.891         65         75    1.153
lake-incremental         build             0.62       0.40    0.637        306        402    1.315
lake-parallel            build             1.85       1.15    0.621        330       1888    5.719
lakefile-lean-custom     build             2.21       1.44    0.651        862       1836    2.130
precompile-tactics       build             4.73       2.54    0.538       1590       3380    2.126
cli-proof-edit           incremental      10.65       5.69    0.535        563        673    1.196
lsp-proof-edit           incremental       9.22       4.24    0.459        603       1510    2.505
lsp-soak                 incremental      12.80       7.28    0.569        543       1415    2.608
mathlib-edit-field-cli   incremental       3.94       2.68    0.679        737       1227    1.665
mathlib-edit-field-lsp   incremental       2.63       0.75    0.286        846       1510    1.784
mathlib-edit-matrix-cli  incremental      14.13       8.06    0.570       1084       1614    1.488
mathlib-edit-matrix-lsp  incremental       8.19       4.66    0.569       1104       1698    1.538
mathlib-edit-order-cli   incremental       4.76       4.01    0.843        658       1115    1.695
mathlib-edit-order-lsp   incremental       2.76       2.25    0.814        837       1502    1.795
dsp-portfolio            search            0.86       0.72    0.832        506       1303    2.574
tactic-tree              search            8.02       2.33    0.290        531       1368    2.576
repl-mathlib             prover           13.92       8.51    0.611       6744       8000    1.186
repl-multi-client        prover            1.21       0.56    0.462       1888       5013    2.656
library-search           mathlib          11.93       8.30    0.696       9678      11711    1.210
startup-tactics          mathlib           7.84       6.27    0.800       8765      10059    1.148
import-lean              workflow          0.51       0.32    0.637       1546       2108    1.364
import-lean-first        workflow          0.57       0.32    0.572       1545       2134    1.381
import-mathlib           workflow          2.43       2.97    1.223       6674       7760    1.163
import-mathlib-first     workflow          2.21       2.88    1.304       6682       7741    1.159
lake-mathlib-edit        workflow          5.35       3.34    0.626       1600       2399    1.499
lsp-open-mathlib         workflow          8.42       5.69    0.676       6424       7073    1.101
mathlib-headers          workflow          6.94       6.24    0.899        875       1511    1.727
proofs-100               workflow          2.71       3.71    1.370       6758       7753    1.147

geometric mean per category:
  build        time   0.610  rss   2.416  (4 programs)
  compiled     time   0.780  rss   0.955  (22 programs)
  compiler     time   0.555  rss   2.191  (1 program)
  elaboration  time   0.632  rss   1.681  (6 programs)
  incremental  time   0.567  rss   1.759  (9 programs)
  kernel       time   0.144  rss   1.802  (3 programs)
  mathlib      time   0.746  rss   1.178  (2 programs)
  programs     time   0.891  rss   1.153  (1 program)
  prover       time   0.532  rss   1.775  (2 programs)
  runtime      time   0.305  rss   0.890  (3 programs)
  search       time   0.491  rss   2.575  (2 programs)
  tactics      time   0.477  rss   1.733  (4 programs)
  workflow     time   0.861  rss   1.303  (8 programs)

geometric mean ratio over 67 programs: time 0.613, peak RSS 1.363
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.643, peak RSS 1.335

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +15 MiB  other    +144 MiB   settled: base      +4 MiB  other    +144 MiB
  lsp-soak                 base     +15 MiB  other    +123 MiB   settled: base      +9 MiB  other    +123 MiB
  mathlib-edit-field-lsp   base     +16 MiB  other     +46 MiB   settled: base      +1 MiB  other     +46 MiB
  mathlib-edit-matrix-lsp  base     +13 MiB  other    +147 MiB   settled: base      +1 MiB  other    +147 MiB
  mathlib-edit-order-lsp   base      +7 MiB  other    +106 MiB   settled: base     -10 MiB  other    +106 MiB
```

`v4.36.0.json` and `slean-1.20.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
