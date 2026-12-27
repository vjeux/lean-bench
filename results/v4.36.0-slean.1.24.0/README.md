# v4.36.0-slean.1.24.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.24.0 is 1.86 times as fast as Lean v4.36.0 (time 0.538, geometric mean). The sum of all of them is 241.2 s against 568.4 s, 2.36 times as fast. 8 of the 67 are slower than stock, by up to 21%. The largest process uses 1.21 times stock's memory.** Processor time is 798 s against 1,627 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.78 times as fast (0.562) and uses 1.19 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.56 | 3.10 | +21% |
| `import-mathlib-first` | 2.61 | 3.07 | +18% |
| `cb-phashmap` | 0.89 | 0.96 | +8% |
| `proofs-100` | 3.23 | 3.41 | +6% |
| `cb-treemap` | 1.87 | 1.95 | +4% |
| `cb-rbmap-checkpoint` | 2.41 | 2.50 | +4% |
| `cb-const-fold` | 1.42 | 1.48 | +4% |
| `cb-select` | 0.27 | 0.28 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 32.9 s against 41.0 s (0.75 by geometric mean).

## Memory

49 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 6.7 times (2,241 MiB against 335), `kernel-check` 2.4 times (2,517 MiB against 1,057), `tactic-tree` 2.3 times (1,223 MiB against 533), `structures` 2.2 times (1,173 MiB against 523). With 1.23.0 the geometric mean was 1.23 in the same rounds.

## Against 1.23.0

1.23.0's published archive ran in the same rounds, after 1.24.0: 239.4 s in all, so 1.24.0 takes 0.7% more in sum, and 0.5% less by geometric mean. By 5% or more, in one run each:

- **Faster:** `cb-liasolver` 0.27 → 0.18 s; `tactic-tree` 2.40 → 2.17 s; `lake-parallel` 1.12 → 1.02 s; `mathlib-edit-matrix-lsp` 4.64 → 4.30 s; `cb-binarytrees` 0.88 → 0.82 s; `cb-iterators` 0.024 → 0.022 s.
- **Slower:** `import-mathlib-first` 2.81 → 3.07 s; `repl-multi-client` 0.53 → 0.58 s; `proofs-100` 3.13 → 3.41 s; `cb-channel` 3.26 → 3.54 s; `startup-tactics` 6.12 → 6.51 s; `lsp-soak` 6.87 → 7.27 s; `library-search` 7.66 → 8.08 s; `dsp-portfolio` 0.81 → 0.85 s.

Six rows then ran in eight more rounds, the order turned by one each round, so that no toolchain always has the same place, and each round with new copies of the toolchains: a later run is quicker by a few percent, and which pages of memory a program's file got makes a difference of its own. Medians, and the median of the eight rounds' own ratios:

| Benchmark | 1.23.0, s | 1.24.0, s | | slower in |
|---|--:|--:|--:|--:|
| `import-mathlib-first` | 2.95 | 3.30 | +12% | 8 of 8 |
| `cb-channel` | 3.44 | 3.72 | +7% | 8 of 8 |
| `lsp-soak` | 6.99 | 7.31 | +5% | 8 of 8 |
| `dsp-portfolio` | 0.79 | 0.82 | +4% | 5 of 8 |
| `startup-tactics` | 6.48 | 6.68 | +4% | 7 of 8 |
| `library-search` | 8.09 | 8.16 | +1% | 6 of 8 |

- **Three take longer than with 1.23.0,** in each of the eight rounds: `import-mathlib-first`, `cb-channel` and `lsp-soak`. The last two are still faster than stock. For `import-mathlib-first` the reason is known: since 1.24.0 the first import reads each module's `.trace` file on one thread. On another machine it was 4% for that row, 1% for `startup-tactics` and nothing for `library-search`, by sixteen rounds.
- **`dsp-portfolio` and `startup-tactics`** differ from round to round by as much as from 1.23.0, and `library-search` takes as long as before.

Nine others ran three times each beside stock Lean, 1.24.0 always before 1.23.0. The fastest of the three, then the median:

| Benchmark | Stock, s | 1.23.0, s | 1.24.0, s | | median, stock | 1.23.0 | 1.24.0 |
|---|--:|--:|--:|--:|--:|--:|--:|
| `import-lean-first` | 0.59 | 0.29 | 0.30 | +4% | 0.61 | 0.29 | 0.30 |
| `cb-rbmap-checkpoint` | 2.22 | 2.43 | 2.46 | +1% | 2.25 | 2.47 | 2.51 |
| `import-lean` | 0.59 | 0.29 | 0.30 | +1% | 0.62 | 0.31 | 0.30 |
| `cb-const-fold` | 1.40 | 1.47 | 1.48 | +1% | 1.41 | 1.47 | 1.48 |
| `cb-select` | 0.26 | 0.28 | 0.28 | +1% | 0.26 | 0.28 | 0.28 |
| `repl-multi-client` | 1.25 | 0.54 | 0.54 | +0% | 1.25 | 0.54 | 0.54 |
| `cb-phashmap` | 0.89 | 0.93 | 0.93 | +0% | 0.90 | 0.93 | 0.94 |
| `cb-treemap` | 1.87 | 1.96 | 1.95 | -0% | 1.87 | 1.96 | 1.95 |
| `proofs-100` | 2.99 | 3.38 | 3.27 | -3% | 3.24 | 3.39 | 3.28 |

Six compiled programs, each started many times by turns with stock Lean's and 1.23.0's, each time by a new copy of the program (medians):

| Program | Stock, s | 1.23.0, s | 1.24.0, s | against stock | against 1.23.0 | runs |
|---|--:|--:|--:|--:|--:|--:|
| `cb-rbmap-checkpoint` | 2.250 | 2.466 | 2.476 | +10% | +0% | 10 |
| `cb-phashmap` | 0.892 | 0.933 | 0.945 | +6% | +1% | 20 |
| `cb-select` | 0.268 | 0.281 | 0.282 | +5% | +1% | 40 |
| `cb-const-fold` | 1.432 | 1.490 | 1.507 | +5% | +1% | 15 |
| `cb-treemap` | 1.867 | 1.975 | 1.956 | +5% | -1% | 15 |
| `cb-channel` | 7.945 | 3.329 | 3.600 | -55% | +8% | 10 |

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked right before the round.
  - slean: the archive `slean-4.36.0-slean.1.24.0-linux.tar.zst` as it's published (commit `0ad40b5967`, SHA-256 `ac54acd101d44433d98d8484014a978d56211a5602a27d891c31f781596b3f4c`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.23.0-linux.tar.zst` (commit `bf1738e5c9`, SHA-256 `074d2453b2af9d4c9296824a57f64eb592bec986593e8e4d24036368224de354`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 174 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Other work on the host: 3.7 to 8.8 processors busy, every five seconds (median 5.2, 274 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark stock Lean runs first, then slean 1.24.0, then 1.23.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 27, 2026, 14:58 to 15:20 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.24.0> --label slean-1.24.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.23.0> --label slean-1.23.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.24.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.24.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.89       6.66    0.612        914       1436    1.570
bv-sat                   tactics          16.24      11.59    0.714        868       1358    1.564
grind                    tactics          26.76       8.42    0.315       1578       1465    0.929
simp                     tactics          17.61       4.62    0.262        790       1501    1.900
doomed-tc-search         elaboration       5.64       2.39    0.424        848       1366    1.610
generated-data-heavy     elaboration      24.07      15.46    0.642       1371       2101    1.533
parser-macro             elaboration      23.47      10.96    0.467       1185       1666    1.406
pretty-print             elaboration       5.49       3.48    0.634       1615       1702    1.054
recursion-match          elaboration      25.93      16.31    0.629       1921       2098    1.093
structures               elaboration      14.15       4.27    0.302        523       1173    2.244
big-proof                kernel           42.87       2.10    0.049       2551       3321    1.302
kernel-check             kernel           73.50       3.77    0.051       1057       2517    2.381
kernel-reduce            kernel           21.86       3.23    0.148        960       1363    1.421
codegen                  compiler         17.00       7.93    0.467        770       1406    1.827
interpreter              runtime          19.08       1.12    0.059       1748       1259    0.720
layout-structs           runtime           1.01       0.49    0.483         67         54    0.805
native-runtime           runtime           7.68       6.47    0.843        123        122    0.988
cb-binarytrees           compiled          0.90       0.82    0.920        131        137    1.048
cb-binarytrees-st        compiled          4.82       4.32    0.896        131        102    0.779
cb-channel               compiled          7.51       3.54    0.471         19         11    0.570
cb-const-fold            compiled          1.42       1.48    1.038       1138       1395    1.226
cb-deriv                 compiled          0.84       0.73    0.870        423        422    0.998
cb-hashmap               compiled          0.33       0.33    0.992         11          4    0.375
cb-ilean-roundtrip       compiled          2.08       1.40    0.676        472        515    1.091
cb-io-compute            compiled          3.65       3.21    0.880        279        196    0.703
cb-iterators             compiled          0.04       0.02    0.588         19          7    0.371
cb-liasolver             compiled          0.33       0.18    0.546         66         98    1.488
cb-nat-repr              compiled          2.75       2.32    0.846          7          4    0.592
cb-parser                compiled          4.46       3.94    0.884         75        100    1.328
cb-phashmap              compiled          0.89       0.96    1.083         72         98    1.363
cb-qsort                 compiled          2.05       1.81    0.883          7          4    0.592
cb-rbmap                 compiled          0.83       0.48    0.574         83         84    1.017
cb-rbmap-checkpoint      compiled          2.41       2.50    1.039       2295       2293    0.999
cb-rbmap-fbip            compiled          0.70       0.27    0.384         83         84    1.019
cb-rbmap-library         compiled          0.82       0.64    0.778        152        179    1.176
cb-select                compiled          0.27       0.28    1.025         13         17    1.317
cb-sigma-iterator        compiled          0.14       0.03    0.221          7          3    0.394
cb-treemap               compiled          1.87       1.95    1.043         17         10    0.578
cb-unionfind             compiled          1.84       1.71    0.926         99         98    0.992
prog-cedar-authorize     programs          5.32       4.68    0.881         64         94    1.462
lake-incremental         build             0.61       0.45    0.738        306        390    1.271
lake-parallel            build             1.64       1.02    0.622        335       2241    6.693
lakefile-lean-custom     build             2.45       1.47    0.600        866       1618    1.867
precompile-tactics       build             5.38       2.04    0.379       1600       3304    2.065
cli-proof-edit           incremental      11.06       4.41    0.399        568        544    0.958
lsp-proof-edit           incremental       9.49       3.59    0.378        611       1308    2.140
lsp-soak                 incremental      13.48       7.27    0.540        557       1245    2.233
mathlib-edit-field-cli   incremental       4.67       2.82    0.603        734       1128    1.537
mathlib-edit-field-lsp   incremental       2.96       0.69    0.233        846       1173    1.387
mathlib-edit-matrix-cli  incremental      18.10       8.65    0.478       1101       1488    1.351
mathlib-edit-matrix-lsp  incremental      10.74       4.30    0.400       1130       1524    1.348
mathlib-edit-order-cli   incremental       5.72       4.55    0.796        670        988    1.476
mathlib-edit-order-lsp   incremental       3.19       2.21    0.692        844       1180    1.397
dsp-portfolio            search            1.02       0.85    0.832        513       1129    2.201
tactic-tree              search            9.17       2.17    0.236        533       1223    2.294
repl-mathlib             prover           14.36       8.44    0.588       6753       8028    1.189
repl-multi-client        prover            1.21       0.58    0.478       1937       4301    2.221
library-search           mathlib          13.67       8.08    0.591       9702      11511    1.186
startup-tactics          mathlib           9.05       6.51    0.719       8766       9796    1.118
import-lean              workflow          0.64       0.30    0.474       1550       1732    1.118
import-lean-first        workflow          0.66       0.31    0.467       1553       1699    1.094
import-mathlib           workflow          2.56       3.10    1.208       6694       7347    1.097
import-mathlib-first     workflow          2.61       3.07    1.177       6692       7327    1.095
lake-mathlib-edit        workflow          6.06       2.98    0.491       1606       1983    1.235
lsp-open-mathlib         workflow          7.38       4.92    0.666       6709       6641    0.990
mathlib-headers          workflow          7.75       6.10    0.787        881       1436    1.630
proofs-100               workflow          3.23       3.41    1.055       6770       7347    1.085

geometric mean per category:
  build        time   0.568  rss   2.393  (4 programs)
  compiled     time   0.751  rss   0.838  (22 programs)
  compiler     time   0.467  rss   1.827  (1 program)
  elaboration  time   0.498  rss   1.441  (6 programs)
  incremental  time   0.474  rss   1.492  (9 programs)
  kernel       time   0.072  rss   1.639  (3 programs)
  mathlib      time   0.652  rss   1.151  (2 programs)
  programs     time   0.881  rss   1.462  (1 program)
  prover       time   0.530  rss   1.625  (2 programs)
  runtime      time   0.288  rss   0.831  (3 programs)
  search       time   0.443  rss   2.247  (2 programs)
  tactics      time   0.436  rss   1.443  (4 programs)
  workflow     time   0.735  rss   1.155  (8 programs)

geometric mean ratio over 67 programs: time 0.538, peak RSS 1.211
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.562, peak RSS 1.185

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +15 MiB  other    +132 MiB   settled: base      +5 MiB  other    +132 MiB
  lsp-soak                 base     +19 MiB  other    +126 MiB   settled: base     +12 MiB  other    +126 MiB
  mathlib-edit-field-lsp   base     +12 MiB  other     +50 MiB   settled: base      +1 MiB  other     +50 MiB
  mathlib-edit-matrix-lsp  base     +24 MiB  other    +144 MiB   settled: base     +10 MiB  other    +144 MiB
  mathlib-edit-order-lsp   base      +6 MiB  other     +96 MiB   settled: base      -4 MiB  other     +96 MiB
```

`v4.36.0.json` and `slean-1.24.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
