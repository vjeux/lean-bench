# v4.36.0-slean.1.15.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.15.0 is 1.62 times as fast as Lean v4.36.0 (time 0.617, geometric mean). The sum of all of them is 353.3 s against 719.6 s, 2.04 times as fast. 9 of the 67 are slower than stock, by up to 29%. The largest process uses 1.38 times stock's memory.** Processor time is 1,139 s against 2,057 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.55 times as fast (0.646) and uses 1.35 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 3.08 | 3.97 | +29% |
| `import-mathlib-first` | 3.18 | 3.99 | +26% |
| `cb-rbmap-checkpoint` | 2.55 | 2.95 | +16% |
| `cb-rbmap-library` | 1.00 | 1.12 | +12% |
| `proofs-100` | 3.71 | 4.15 | +12% |
| `cb-select` | 0.33 | 0.36 | +11% |
| `cb-phashmap` | 1.10 | 1.20 | +9% |
| `cb-const-fold` | 1.78 | 1.93 | +9% |
| `cb-treemap` | 2.40 | 2.45 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 2.53 s, stock's 2.87 (medians of nine runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 49.2 s against 64.4 s (0.83 by geometric mean).

## Memory

57 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.7 times (1,970 MiB against 344), `kernel-check` 2.6 times (2,839 MiB against 1,079), `structures` 2.6 times (1,381 MiB against 530), `repl-multi-client` 2.6 times (5,102 MiB against 1,963).

## Against 1.14.0 and 1.12.0

1.14.0's published archive ran in the same rounds, after 1.15.0: 350.8 s in all, and 1.15.0 takes 0.6% longer by geometric mean; single ones vary by more than that from run to run. By 5% or more, in one run each: `layout-structs` 0.92 → 0.61 s; `cb-binarytrees` 1.30 → 1.12 s; `cb-ilean-roundtrip` 2.09 → 1.85 s; `import-mathlib` 4.35 → 3.97 s; `cb-parser` 5.08 → 4.70 s; `structures` 5.69 → 5.26 s; `lsp-soak` 8.95 → 8.38 s; `pretty-print` 4.68 → 4.40 s; `prog-cedar-authorize` 6.23 → 5.88 s; `cb-deriv` 0.93 → 0.88 s; `cb-const-fold` 1.84 → 1.93 s; `mathlib-edit-matrix-lsp` 6.14 → 6.49 s; `interpreter` 1.36 → 1.48 s; `import-lean-first` 0.39 → 0.42 s; `codegen` 11.16 → 12.18 s; `cb-liasolver` 0.37 → 0.41 s; `lake-parallel` 1.57 → 1.73 s; `import-lean` 0.39 → 0.43 s; `tactic-tree` 3.08 → 3.52 s; `mathlib-edit-field-cli` 3.59 → 4.16 s; `cb-channel` 10.15 → 11.83 s; `repl-multi-client` 0.70 → 0.90 s.

9 benchmarks took longer with 1.14.0 than with 1.12.0. These ran with 1.15.0 by turns with 1.12.0, five times each (medians); the other 58 weren't held against 1.12.0 again:

- **`big-proof` takes 1.8 times as long** (23.3 s, 12.9 with 1.12.0) **and 1.4 times the memory.** It gives 3,200 large proofs to the kernel, which keeps a record of every constant that it accepted since 1.13.0, and reads all of them once more at the end of the file.
- `precompile-tactics` +16%, `structures` +13%, `recursion-match` +13%, `simp` +13%, `grind` +12%, `parser-macro` +10%, `kernel-reduce` +9%, `cli-proof-edit` +7%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, copied anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.15.0-linux.tar.zst` (commit `4fcdd140b4`, SHA-256 `96a21415bd5887e507b766c4564ee028cba02f4400f121dabaf99cb0e7cff96d`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparisons: `slean-4.36.0-slean.1.14.0-linux.tar.zst` (commit `bb5e2cb359`, SHA-256 `8bc6d5c2c6605c7f8aa902bc8c10e7a5626a7e1bd23dd22724ff2a54c1ff73fa`) and `slean-4.36.0-slean.1.12.0-linux.tar.zst` (commit `dceaee02a1`, SHA-256 `60698f99702d2ebba7ce2a8226c4ba6bf0ea8030e72ef0187cee84e572a36c39`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 8.9 to 25.9 every five seconds (median 17.5, 359 samples, the benchmarks' own threads included). That's busier than in 1.14.0's round, whose median was 5.0. So compare this page's two sides with each other, not its seconds with that page's.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.15.0, then 1.14.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 09:03 to 09:33 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.15.0> --label slean-1.15.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.14.0> --label slean-1.14.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.15.0.json --json compare.json > compare.txt
```

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.39       8.12    0.607        914       1702    1.862
bv-sat                   tactics          19.46      14.30    0.735        871       1696    1.947
grind                    tactics          32.89      12.96    0.394       1569       1617    1.031
simp                     tactics          20.70       6.52    0.315        802       1751    2.184
doomed-tc-search         elaboration       7.48       3.30    0.441        860       1562    1.815
generated-data-heavy     elaboration      30.37      21.60    0.711       1373       2300    1.675
parser-macro             elaboration      29.79      14.97    0.503       1191       1877    1.576
pretty-print             elaboration       6.87       4.40    0.641       1623       2121    1.307
recursion-match          elaboration      32.07      22.33    0.696       1936       2358    1.218
structures               elaboration      17.57       5.26    0.299        530       1381    2.604
big-proof                kernel           56.18      24.04    0.428       2569       3875    1.508
kernel-check             kernel           92.31       5.40    0.059       1079       2839    2.631
kernel-reduce            kernel           26.38       4.85    0.184        965       1740    1.803
codegen                  compiler         21.20      12.18    0.574        771       1681    2.180
interpreter              runtime          23.29       1.48    0.064       1755       1446    0.824
layout-structs           runtime           1.25       0.61    0.491         67         57    0.854
native-runtime           runtime           9.63       8.60    0.892        123        126    1.023
cb-binarytrees           compiled          1.24       1.12    0.907        131        138    1.054
cb-binarytrees-st        compiled          5.99       5.33    0.890        131        104    0.792
cb-channel               compiled         23.57      11.83    0.502         19         16    0.823
cb-const-fold            compiled          1.78       1.93    1.085        972       1397    1.437
cb-deriv                 compiled          0.95       0.88    0.923        423        428    1.012
cb-hashmap               compiled          0.42       0.42    0.997         13         11    0.873
cb-ilean-roundtrip       compiled          2.48       1.85    0.744        504        496    0.985
cb-io-compute            compiled          4.12       3.69    0.896        279        202    0.723
cb-iterators             compiled          0.05       0.03    0.676         20         11    0.555
cb-liasolver             compiled          0.42       0.41    0.972         68         78    1.147
cb-nat-repr              compiled          3.49       3.09    0.885          7         10    1.338
cb-parser                compiled          5.52       4.70    0.851         74         78    1.047
cb-phashmap              compiled          1.10       1.20    1.093         73         77    1.052
cb-qsort                 compiled          2.54       2.28    0.898          9         10    1.044
cb-rbmap                 compiled          1.04       0.87    0.841         83         88    1.056
cb-rbmap-checkpoint      compiled          2.55       2.95    1.157       2296       2297    1.001
cb-rbmap-fbip            compiled          0.84       0.46    0.544         83         88    1.052
cb-rbmap-library         compiled          1.00       1.12    1.120        158        160    1.017
cb-select                compiled          0.33       0.36    1.106         10         18    1.818
cb-sigma-iterator        compiled          0.18       0.04    0.235          7          6    0.800
cb-treemap               compiled          2.40       2.45    1.021         16         15    0.909
cb-unionfind             compiled          2.41       2.16    0.895         99        102    1.030
prog-cedar-authorize     programs          6.62       5.88    0.889         66         73    1.113
lake-incremental         build             0.83       0.49    0.590        309        422    1.363
lake-parallel            build             2.05       1.73    0.844        344       1970    5.730
lakefile-lean-custom     build             2.92       2.04    0.699        878       1853    2.110
precompile-tactics       build             6.73       4.35    0.646       1608       3515    2.186
cli-proof-edit           incremental      14.29       7.44    0.521        569        733    1.287
lsp-proof-edit           incremental      11.99       5.68    0.473        609       1514    2.488
lsp-soak                 incremental      16.29       8.38    0.514        560       1450    2.589
mathlib-edit-field-cli   incremental       5.58       4.16    0.745        756       1279    1.692
mathlib-edit-field-lsp   incremental       3.69       0.81    0.218        862       1537    1.784
mathlib-edit-matrix-cli  incremental      22.78      11.18    0.491       1109       1626    1.466
mathlib-edit-matrix-lsp  incremental      13.51       6.49    0.480       1139       1710    1.501
mathlib-edit-order-cli   incremental       7.46       5.51    0.738        690       1151    1.669
mathlib-edit-order-lsp   incremental       4.04       3.07    0.761        851       1534    1.802
dsp-portfolio            search            1.35       1.11    0.824        526       1308    2.486
tactic-tree              search           11.48       3.52    0.306        544       1390    2.556
repl-mathlib             prover           18.21      10.46    0.574       6766       7988    1.181
repl-multi-client        prover            1.71       0.90    0.526       1963       5102    2.599
library-search           mathlib          15.44      10.31    0.668       9732      11795    1.212
startup-tactics          mathlib          10.41       8.41    0.808       8799      10046    1.142
import-lean              workflow          0.68       0.43    0.638       1560       2112    1.354
import-lean-first        workflow          0.70       0.42    0.601       1562       2110    1.351
import-mathlib           workflow          3.08       3.97    1.289       6718       7760    1.155
import-mathlib-first     workflow          3.18       3.99    1.256       6724       7792    1.159
lake-mathlib-edit        workflow          6.95       4.35    0.625       1619       2450    1.514
lsp-open-mathlib         workflow          9.32       6.58    0.706       6740       7197    1.068
mathlib-headers          workflow          9.40       7.44    0.792        896       1524    1.701
proofs-100               workflow          3.71       4.15    1.120       6801       7771    1.143

geometric mean per category:
  build        time   0.689  rss   2.450  (4 programs)
  compiled     time   0.834  rss   0.997  (22 programs)
  compiler     time   0.574  rss   2.180  (1 program)
  elaboration  time   0.525  rss   1.646  (6 programs)
  incremental  time   0.519  rss   1.764  (9 programs)
  kernel       time   0.166  rss   1.927  (3 programs)
  mathlib      time   0.735  rss   1.176  (2 programs)
  programs     time   0.889  rss   1.113  (1 program)
  prover       time   0.550  rss   1.752  (2 programs)
  runtime      time   0.303  rss   0.896  (3 programs)
  search       time   0.502  rss   2.520  (2 programs)
  tactics      time   0.485  rss   1.690  (4 programs)
  workflow     time   0.838  rss   1.290  (8 programs)

geometric mean ratio over 67 programs: time 0.617, peak RSS 1.380
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.646, peak RSS 1.354

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +14 MiB  other    +136 MiB   settled: base      +3 MiB  other    +136 MiB
  lsp-soak                 base     +17 MiB  other    +132 MiB   settled: base     +10 MiB  other    +132 MiB
  mathlib-edit-field-lsp   base     +24 MiB  other     +41 MiB   settled: base     +10 MiB  other     +41 MiB
  mathlib-edit-matrix-lsp  base     +31 MiB  other    +147 MiB   settled: base     +31 MiB  other    +147 MiB
  mathlib-edit-order-lsp   base     +10 MiB  other     +94 MiB   settled: base      -4 MiB  other     +94 MiB
```

`v4.36.0.json` and `slean-1.15.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
