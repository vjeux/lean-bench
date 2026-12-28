# v4.36.0-slean.1.27.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.27.0 is 1.92 times as fast as Lean v4.36.0 (time 0.520, geometric mean). The sum of all of them is 240.5 s against 580.5 s, 2.41 times as fast. 4 of the 67 are slower than stock, by up to 12%. The largest process uses 1.17 times stock's memory.** Processor time is 847 s against 1,619 s.

One run of each benchmark on each side, the three toolchains one after the other at every benchmark. A single run of one benchmark can be off by a tenth or more, and the one that comes later is quicker by a few percent, so go by the sums and means.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.85 times as fast (0.542) and uses 1.14 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `cb-rbmap-checkpoint` | 2.15 | 2.41 | +12% |
| `cb-const-fold` | 1.39 | 1.54 | +11% |
| `import-mathlib-first` | 2.43 | 2.57 | +6% |
| `cb-select` | 0.26 | 0.26 | +2% |

- **`import-mathlib-first`**: Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 32.5 s against 40.5 s (0.73 by geometric mean).

## Memory

43 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.9 times (1,946 MiB against 332), `structures` 2.3 times (1,205 MiB against 514), `kernel-check` 2.3 times (2,337 MiB against 1,030), `lsp-soak` 2.3 times (1,225 MiB against 542). With 1.26.0 the geometric mean was 1.16 beside it.

## Against 1.26.0

1.26.0's published archive ran beside it: 245.4 s in all, so 1.27.0 takes 2.0% less in sum, and 2.9% less by geometric mean. By 5% or more, in this one run each:

- **Faster:** `import-lean` 0.36 → 0.27 s; `import-lean-first` 0.35 → 0.28 s; `lake-mathlib-edit` 3.14 → 2.65 s; `proofs-100` 3.42 → 2.92 s; `import-mathlib` 2.93 → 2.55 s; `lake-parallel` 1.18 → 1.04 s; `import-mathlib-first` 2.91 → 2.57 s; `lsp-open-mathlib` 5.12 → 4.66 s; `lakefile-lean-custom` 1.62 → 1.48 s; `precompile-tactics` 2.14 → 1.96 s; `big-proof` 2.21 → 2.04 s; `mathlib-edit-field-cli` 2.92 → 2.75 s; `startup-tactics` 6.69 → 6.32 s.
- **Slower:** `native-runtime` 6.03 → 6.34 s.

Four compiled programs were then started 15 times by turns with stock Lean's and 1.26.0's, each time by a new copy of the program, since which pages of memory a program's file got makes a difference of its own (medians):

| Program | Stock, s | 1.26.0, s | 1.27.0, s | against stock | against 1.26.0 |
|---|--:|--:|--:|--:|--:|
| `cb-const-fold` | 1.20 | 1.36 | 1.40 | +17% | +2.7% |
| `cb-select` | 0.21 | 0.21 | 0.22 | +3% | +2.4% |
| `cb-channel` | 5.52 | 3.37 | 3.39 | -39% | +0.4% |
| `cb-rbmap-checkpoint` | 2.00 | 2.20 | 2.18 | +9% | -0.8% |

Slower than 1.26.0 by over 1.5%: `cb-const-fold` by 3%, `cb-select` by 2%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the archive `slean-4.36.0-slean.1.27.0-linux.tar.zst` as it's published (commit `64d78698fe`, SHA-256 `06cef83f901b9061920285d674e0ad69e78061132e1b1c0699b798221ad92e13`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.26.0-linux.tar.zst` (commit `bef9b5b6fb`, SHA-256 `ab837e523533f4315d8767c49893f6549fa4fdab8ef93249dcc96af324a604df`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D25 126-Core Processor, 160 processors.
  - Memory: 314 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 6.16.1.
  - Other work on the host: 0.6 to 11.2 processors busy, every five seconds (median 0.9, 275 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `clang`.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.27.0, 1.26.0. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# from 2026-12-28 15:44:12 UTC on
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.27.0> --label slean-1.27.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.26.0> --label slean-1.26.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.27.0.json --json compare.json --any-order > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.27.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
note: 67 of the programs ran without turns: read nothing into a few percent of time
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          11.85       8.03    0.678        900       1407    1.563
bv-sat                   tactics          18.33      14.20    0.775        859       1396    1.625
grind                    tactics          26.55       9.09    0.342       1576       1478    0.938
simp                     tactics          16.98       4.72    0.278        784       1543    1.969
doomed-tc-search         elaboration       5.88       2.54    0.432        850       1389    1.634
generated-data-heavy     elaboration      23.70      15.43    0.651       1367       2094    1.532
parser-macro             elaboration      21.46      11.53    0.537       1182       1673    1.416
pretty-print             elaboration       5.58       3.58    0.641       1608       1669    1.038
recursion-match          elaboration      27.50      17.08    0.621       1912       2004    1.048
structures               elaboration      13.93       4.42    0.317        514       1205    2.343
big-proof                kernel           48.06       2.04    0.042       2544       3212    1.263
kernel-check             kernel           81.10       1.49    0.018       1030       2337    2.270
kernel-reduce            kernel           21.22       3.23    0.152        954       1425    1.493
codegen                  compiler         17.24       7.52    0.436        761       1434    1.886
interpreter              runtime          19.23       1.23    0.064       1741       1257    0.722
layout-structs           runtime           1.04       0.43    0.409         68         57    0.835
native-runtime           runtime           7.37       6.34    0.860        122        124    1.016
cb-binarytrees           compiled          0.85       0.60    0.702        132        134    1.011
cb-binarytrees-st        compiled          5.49       3.71    0.677        130        102    0.783
cb-channel               compiled          6.16       3.99    0.647         20          8    0.392
cb-const-fold            compiled          1.39       1.54    1.108       1129       1391    1.232
cb-deriv                 compiled          0.88       0.73    0.829        426        422    0.990
cb-hashmap               compiled          0.37       0.35    0.956         12          6    0.520
cb-ilean-roundtrip       compiled          2.00       1.31    0.656        467        477    1.022
cb-io-compute            compiled          3.49       3.12    0.894        278        196    0.703
cb-iterators             compiled          0.04       0.02    0.679         18          8    0.457
cb-liasolver             compiled          0.37       0.16    0.433         64         62    0.966
cb-nat-repr              compiled          2.63       2.30    0.876          8          4    0.482
cb-parser                compiled          4.61       3.86    0.837         77         63    0.818
cb-phashmap              compiled          0.96       0.85    0.889         69         61    0.885
cb-qsort                 compiled          2.60       2.30    0.886          8          4    0.482
cb-rbmap                 compiled          0.73       0.45    0.620         84         82    0.972
cb-rbmap-checkpoint      compiled          2.15       2.41    1.123       2297       2295    0.999
cb-rbmap-fbip            compiled          0.71       0.32    0.457         86         84    0.976
cb-rbmap-library         compiled          0.79       0.57    0.718        155        146    0.943
cb-select                compiled          0.26       0.26    1.021          8         12    1.470
cb-sigma-iterator        compiled          0.13       0.03    0.202          6          4    0.667
cb-treemap               compiled          2.17       2.10    0.965         16          8    0.488
cb-unionfind             compiled          1.79       1.50    0.840         98         96    0.981
prog-cedar-authorize     programs          4.71       4.02    0.855         65         57    0.876
lake-incremental         build             0.63       0.46    0.724        302        383    1.269
lake-parallel            build             1.75       1.04    0.595        332       1946    5.870
lakefile-lean-custom     build             2.45       1.48    0.605        866       1541    1.779
precompile-tactics       build             5.27       1.96    0.373       1582       3115    1.969
cli-proof-edit           incremental      11.84       4.37    0.369        563        537    0.953
lsp-proof-edit           incremental       9.87       3.56    0.360        603       1282    2.126
lsp-soak                 incremental      13.34       7.21    0.540        542       1225    2.261
mathlib-edit-field-cli   incremental       4.48       2.75    0.614        728       1129    1.549
mathlib-edit-field-lsp   incremental       2.94       0.71    0.241        840       1127    1.342
mathlib-edit-matrix-cli  incremental      16.70       8.49    0.508       1088       1449    1.332
mathlib-edit-matrix-lsp  incremental       9.77       4.51    0.462       1127       1498    1.330
mathlib-edit-order-cli   incremental       5.66       4.55    0.804        661       1002    1.517
mathlib-edit-order-lsp   incremental       3.22       2.29    0.710        843       1126    1.336
dsp-portfolio            search            0.99       0.84    0.850        515       1103    2.143
tactic-tree              search            9.32       2.19    0.235        536       1192    2.221
repl-mathlib             prover           14.57       8.23    0.564       6759       8070    1.194
repl-multi-client        prover            1.38       0.59    0.424       1884       4085    2.168
library-search           mathlib          13.13       7.68    0.585       9700      11372    1.172
startup-tactics          mathlib           8.78       6.32    0.719       8759       9644    1.101
import-lean              workflow          0.60       0.27    0.451       1545       1667    1.079
import-lean-first        workflow          0.60       0.28    0.465       1549       1654    1.068
import-mathlib           workflow          2.69       2.55    0.950       6672       7284    1.092
import-mathlib-first     workflow          2.43       2.57    1.057       6674       7276    1.090
lake-mathlib-edit        workflow          6.02       2.65    0.440       1598       1917    1.200
lsp-open-mathlib         workflow          8.91       4.66    0.523       6701       6662    0.994
mathlib-headers          workflow          7.77       6.04    0.777        870       1499    1.724
proofs-100               workflow          3.15       2.92    0.925       6749       7258    1.075

geometric mean per category:
  build        time   0.559  rss   2.260  (4 programs)
  compiled     time   0.731  rss   0.781  (22 programs)
  compiler     time   0.436  rss   1.886  (1 program)
  elaboration  time   0.517  rss   1.443  (6 programs)
  incremental  time   0.483  rss   1.480  (9 programs)
  kernel       time   0.049  rss   1.624  (3 programs)
  mathlib      time   0.649  rss   1.136  (2 programs)
  programs     time   0.855  rss   0.876  (1 program)
  prover       time   0.489  rss   1.609  (2 programs)
  runtime      time   0.282  rss   0.849  (3 programs)
  search       time   0.448  rss   2.182  (2 programs)
  tactics      time   0.473  rss   1.472  (4 programs)
  workflow     time   0.657  rss   1.149  (8 programs)

geometric mean ratio over 67 programs: time 0.520, peak RSS 1.169
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.542, peak RSS 1.143

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +22 MiB  other    +132 MiB   settled: base     +11 MiB  other    +132 MiB
  lsp-soak                 base     +22 MiB  other    +121 MiB   settled: base     +16 MiB  other    +121 MiB
  mathlib-edit-field-lsp   base     +12 MiB  other     +53 MiB   settled: base      +2 MiB  other     +53 MiB
  mathlib-edit-matrix-lsp  base     +36 MiB  other    +144 MiB   settled: base     +21 MiB  other    +144 MiB
  mathlib-edit-order-lsp   base     +11 MiB  other     +98 MiB   settled: base      -7 MiB  other     +98 MiB
```
