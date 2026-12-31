# v4.36.0-slean.1.30.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.30.0 is 2.22 times as fast as Lean v4.36.0 (time 0.450, geometric mean). The sum of all of them is 267.8 s against 700.8 s, 2.62 times as fast. 5 of the 67 are slower than stock, by up to 12%. The largest process uses 0.83 times stock's memory.** Processor time is 1,098 s against 2,036 s.

One run of each benchmark on each side, the three toolchains one after the other at every benchmark. A single run of one benchmark can be off by a tenth or more, and the one that comes later is quicker by a few percent, so go by the sums and means.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 2.09 times as fast (0.478) and uses 0.85 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `cb-rbmap-checkpoint` | 2.37 | 2.64 | +12% |
| `import-mathlib` | 3.00 | 3.23 | +8% |
| `cb-binarytrees` | 1.13 | 1.19 | +6% |
| `cb-select` | 0.32 | 0.33 | +1% |
| `cb-const-fold` | 1.69 | 1.70 | +1% |

- **Run again by turns,** slower than stock by more than 1.5%: `cb-rbmap-checkpoint` by 6%, `import-mathlib` by 5%. That table is below.
- **`import-mathlib`**: Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 43.8 s against 64.9 s (0.73 by geometric mean).

## Memory

22 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.4 times (1,154 MiB against 338), `kernel-check` 1.7 times (1,834 MiB against 1,065), `repl-mathlib` 1.2 times (8,232 MiB against 6,764). The smallest: `interpreter` 0.26 times (446 MiB against 1,747), `import-lean-first` 0.30 times (474 MiB against 1,555), `import-lean` 0.31 times (482 MiB against 1,554). With 1.29.0 the geometric mean was 0.84 beside it.

## Against 1.29.0

1.29.0's published archive ran beside it: 276.7 s in all, so 1.30.0 takes 3% less in sum, and 5% less by geometric mean. By 5% or more, in this one run each:

- **Faster:** `mathlib-edit-order-lsp` 2.39 → 0.77 s; `lake-incremental` 0.72 → 0.48 s; `import-lean-first` 0.28 → 0.20 s; `import-lean` 0.28 → 0.20 s; `lake-mathlib-edit` 3.03 → 2.54 s; `import-mathlib-first` 3.44 → 2.94 s; `lakefile-lean-custom` 1.76 → 1.50 s; `interpreter` 1.40 → 1.25 s; `startup-tactics` 7.38 → 6.62 s; `lake-parallel` 1.15 → 1.04 s; `precompile-tactics` 1.90 → 1.72 s; `mathlib-headers` 7.28 → 6.64 s; `mathlib-edit-field-cli` 3.40 → 3.12 s; `mathlib-edit-order-cli` 5.54 → 5.11 s; `lsp-open-mathlib` 5.37 → 5.01 s; `doomed-tc-search` 3.12 → 2.92 s; `cb-channel` 9.58 → 9.07 s; `cli-proof-edit` 5.64 → 5.35 s.
- **Slower:** `cb-rbmap` 0.56 → 0.67 s; `native-runtime` 7.58 → 8.50 s; `kernel-check` 1.62 → 1.72 s; `cb-sigma-iterator` 0.037 → 0.039 s.

What was slower than with 1.29.0 or with stock Lean was run again by turns on the same machine (medians):

| Benchmark | Runs | Stock, s | 1.29.0, s | 1.30.0, s | against stock | against 1.29.0 |
|---|--:|--:|--:|--:|--:|--:|
| `cb-rbmap-checkpoint` | 9 | 2.48 | 2.57 | 2.63 | +6% | +3% |
| `cb-rbmap` | 9 | 1.00 | 0.56 | 0.57 | -43% | +2% |
| `cb-sigma-iterator` | 9 | 0.18 | 0.039 | 0.039 | -78% | +1% |
| `cb-select` | 9 | 0.34 | 0.33 | 0.34 | 0% | +1% |
| `cb-const-fold` | 9 | 1.69 | 1.69 | 1.70 | +1% | 0% |
| `kernel-check` | 3 | 90.81 | 1.71 | 1.72 | -98% | 0% |
| `cb-binarytrees-st` | 9 | 5.93 | 5.28 | 5.28 | -11% | 0% |
| `native-runtime` | 9 | 9.33 | 7.58 | 7.57 | -19% | 0% |
| `cb-binarytrees` | 9 | 1.18 | 1.15 | 1.15 | -2% | 0% |
| `proofs-100` | 9 | 3.65 | 3.61 | 3.56 | -2% | -1% |
| `import-mathlib` | 9 | 3.01 | 3.29 | 3.17 | +5% | -4% |

- **Slower than 1.29.0 by more than 1.5% by turns:** `cb-rbmap-checkpoint` by 3%, `cb-rbmap` by 2%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the archive `slean-4.36.0-slean.1.30.0-linux.tar.zst` as it's published (commit `c7270f103c`, SHA-256 `affc44fe73ff33a367b6c7b27c26466c0caecc7d94fc5a43a8506b8c82deba02`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.29.0-linux.tar.zst` (commit `1df6ca5bd8`, SHA-256 `e28102826cf22caf1e18ec2d353df401e9ace2675f24911bfe37475248faaa2a`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64 88-Core Processor, 176 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 7.1.3.
  - Other work on the host: 1 to 5 processors busy, every ten seconds (median 1, 166 samples). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program and of `prog-cedar-authorize`'s dependencies were copied the same way, and each side built them.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.30.0, 1.29.0. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# from 2026-12-31 22:49:22 UTC on
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.30.0> --label slean-1.30.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.29.0> --label slean-1.29.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.30.0.json --json compare.json --any-order > compare.txt
```

## Results

```
base:  leanprover/lean4:v4.36.0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.30.0-linux@SLEAN_CDN=0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
note: 67 of the programs ran without turns: read nothing into a few percent of time
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.32       7.86    0.590        916        550    0.600
bv-sat                   tactics          19.48      13.92    0.715        873        520    0.595
grind                    tactics          31.47       9.93    0.315       1580        681    0.431
simp                     tactics          20.45       5.75    0.281        792        704    0.889
doomed-tc-search         elaboration       6.93       2.92    0.422        854        550    0.644
generated-data-heavy     elaboration      28.79      18.07    0.628       1373       1274    0.928
parser-macro             elaboration      28.94      13.66    0.472       1185        869    0.733
pretty-print             elaboration       6.77       4.16    0.615       1621        831    0.513
recursion-match          elaboration      31.42      19.99    0.636       1924       1396    0.726
structures               elaboration      17.38       5.08    0.293        528        367    0.695
big-proof                kernel           52.67       2.29    0.043       2566       2571    1.002
kernel-check             kernel           89.89       1.72    0.019       1065       1834    1.722
kernel-reduce            kernel           25.38       2.97    0.117        960        597    0.622
codegen                  compiler         20.88       9.49    0.454        767        617    0.804
interpreter              runtime          23.30       1.25    0.054       1747        446    0.255
layout-structs           runtime           1.25       0.50    0.402         69         58    0.850
native-runtime           runtime           9.29       8.50    0.915        123        127    1.028
cb-binarytrees           compiled          1.13       1.19    1.056        131        139    1.061
cb-binarytrees-st        compiled          5.87       5.44    0.926        131        106    0.811
cb-channel               compiled         24.95       9.07    0.363         17         13    0.802
cb-const-fold            compiled          1.69       1.70    1.006       1137       1271    1.118
cb-deriv                 compiled          0.95       0.85    0.901        423        426    1.005
cb-hashmap               compiled          0.42       0.39    0.927         13          8    0.619
cb-ilean-roundtrip       compiled          2.47       1.60    0.647        504        479    0.952
cb-io-compute            compiled          3.96       3.47    0.875        279        200    0.716
cb-iterators             compiled          0.05       0.03    0.576         20          9    0.455
cb-liasolver             compiled          0.40       0.18    0.456         68         61    0.897
cb-nat-repr              compiled          3.41       2.90    0.851          7          8    1.183
cb-parser                compiled          5.46       4.70    0.861         76         65    0.849
cb-phashmap              compiled          1.10       0.99    0.905         73         63    0.866
cb-qsort                 compiled          2.53       2.28    0.899          7          8    1.183
cb-rbmap                 compiled          1.00       0.67    0.674         85         87    1.024
cb-rbmap-checkpoint      compiled          2.37       2.64    1.117       2296       2297    1.000
cb-rbmap-fbip            compiled          0.82       0.32    0.392         83         86    1.038
cb-rbmap-library         compiled          0.99       0.72    0.725        156        145    0.933
cb-select                compiled          0.32       0.33    1.012         11         18    1.584
cb-sigma-iterator        compiled          0.18       0.04    0.221          7          5    0.690
cb-treemap               compiled          2.38       2.38    0.999         17         12    0.713
cb-unionfind             compiled          2.47       1.88    0.763         99        102    1.032
prog-cedar-authorize     programs          6.48       5.73    0.884         66         57    0.869
lake-incremental         build             0.73       0.48    0.656        308        270    0.876
lake-parallel            build             2.05       1.04    0.509        338       1154    3.417
lakefile-lean-custom     build             2.80       1.50    0.538        869        874    1.006
precompile-tactics       build             6.23       1.72    0.276       1606       1816    1.130
cli-proof-edit           incremental      14.10       5.35    0.380        573        387    0.675
lsp-proof-edit           incremental      11.25       1.34    0.119        607        336    0.553
lsp-soak                 incremental      15.73       7.58    0.482        576        369    0.640
mathlib-edit-field-cli   incremental       5.48       3.12    0.569        744        769    1.034
mathlib-edit-field-lsp   incremental       3.65       0.68    0.186        847        649    0.766
mathlib-edit-matrix-cli  incremental      22.24       9.86    0.443       1100       1241    1.128
mathlib-edit-matrix-lsp  incremental      12.90       0.77    0.060       1135       1055    0.930
mathlib-edit-order-cli   incremental       6.79       5.11    0.752        673        750    1.116
mathlib-edit-order-lsp   incremental       3.90       0.77    0.197        845        770    0.911
dsp-portfolio            search            1.22       0.79    0.643        520        309    0.594
tactic-tree              search           11.01       0.89    0.081        538        310    0.576
repl-mathlib             prover           17.84       9.18    0.515       6764       8232    1.217
repl-multi-client        prover            1.55       0.50    0.323       1953       1146    0.587
library-search           mathlib          15.44       8.83    0.572       9710      10751    1.107
startup-tactics          mathlib          10.52       6.62    0.630       8774       9006    1.026
import-lean              workflow          0.74       0.20    0.275       1554        482    0.310
import-lean-first        workflow          0.67       0.20    0.307       1555        474    0.305
import-mathlib           workflow          3.00       3.23    1.079       6701       6450    0.963
import-mathlib-first     workflow          3.01       2.94    0.979       6700       6427    0.959
lake-mathlib-edit        workflow          6.74       2.54    0.377       1607       1384    0.861
lsp-open-mathlib         workflow          8.73       5.01    0.574       6719       6056    0.901
mathlib-headers          workflow          9.42       6.64    0.705        882        860    0.974
proofs-100               workflow          4.05       3.28    0.811       6774       6691    0.988

geometric mean per category:
  build        time   0.472  rss   1.358  (4 programs)
  compiled     time   0.729  rss   0.904  (22 programs)
  compiler     time   0.454  rss   0.804  (1 program)
  elaboration  time   0.493  rss   0.695  (6 programs)
  incremental  time   0.275  rss   0.837  (9 programs)
  kernel       time   0.046  rss   1.024  (3 programs)
  mathlib      time   0.600  rss   1.066  (2 programs)
  programs     time   0.884  rss   0.869  (1 program)
  prover       time   0.408  rss   0.845  (2 programs)
  runtime      time   0.270  rss   0.607  (3 programs)
  search       time   0.228  rss   0.585  (2 programs)
  tactics      time   0.440  rss   0.608  (4 programs)
  workflow     time   0.569  rss   0.711  (8 programs)

geometric mean ratio over 67 programs: time 0.450, peak RSS 0.829
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.478, peak RSS 0.854

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +16 MiB  other     +42 MiB   settled: base      +6 MiB  other     +42 MiB
  lsp-soak                 base     +24 MiB  other    +115 MiB   settled: base     +14 MiB  other    +115 MiB
  mathlib-edit-field-lsp   base     +13 MiB  other     +50 MiB   settled: base      +0 MiB  other     +50 MiB
  mathlib-edit-matrix-lsp  base     +26 MiB  other     +56 MiB   settled: base     +26 MiB  other     +56 MiB
  mathlib-edit-order-lsp   base     +15 MiB  other     +69 MiB   settled: base      -4 MiB  other     +69 MiB
```
