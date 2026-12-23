# v4.36.0-slean.1.11.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.11.0 is 1.53 times as fast as Lean v4.36.0 (time 0.653, geometric mean). The sum of all of them is 280.7 s against 573.1 s, 2.04 times as fast. 13 of the 67 are slower than stock, by up to 50%. The largest process uses 1.30 times stock's memory.** Processor time is 908 s against 1,637 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.47 times as fast (0.678) and uses 1.33 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.66 | 3.98 | +50% |
| `proofs-100` | 3.21 | 4.39 | +37% |
| `cb-sigma-iterator` | 0.14 | 0.20 | +37% |
| `import-mathlib-first` | 2.91 | 3.96 | +36% |
| `cb-rbmap-library` | 0.82 | 1.10 | +34% |
| `dsp-portfolio` | 0.95 | 1.22 | +29% |
| `cb-parser` | 4.54 | 5.83 | +28% |
| `cb-iterators` | 0.04 | 0.05 | +24% |
| `cb-liasolver` | 0.33 | 0.39 | +16% |
| `cb-select` | 0.27 | 0.30 | +13% |
| `cb-phashmap` | 0.90 | 0.98 | +10% |
| `cb-treemap` | 1.87 | 1.98 | +6% |
| `cb-rbmap-checkpoint` | 2.35 | 2.43 | +3% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. `cb-iterators` takes under half a second.

## Memory

60 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.6 times (1,240 MiB against 341), `kernel-check` 2.7 (2,830 against 1,057), `codegen` 2.5 (1,929 against 768), `precompile-tactics` 2.1 (3,438 against 1,602).

## Against 1.10.0

1.10.0 was measured on the same machine five hours before, on the same 67 benchmarks, and is as fast: 1.53 times stock's speed by geometric mean and 2.05 times by the sum, with 1.30 times its memory. The largest difference is `big-proof` (11.12 s, now 13.30). It executes as many instructions as with 1.10.0, so that's this one run.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the Linux release archive `slean-4.36.0-slean.1.11.0-linux.tar.zst` (SHA-256 `9ca8a83ed69a568825f345542513552fc1abcc49b3d06b40df06097f7d6dc721`, commit `455a170695`, PGO build), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket, of which the container may use 174.
  - Memory: the host has 251 GiB; the container has a soft limit of 100 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 5.4 to 18.0 by the minute (median 13.6, 19 samples, the benchmarks' own threads included), 5.4 before the start.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. Every `.olean`, `.olean.server` and `.olean.private` file is identical on the two sides (SHA-256). The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first and slean right after it. The second of two runs measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.
- **How much one run says.** Three rounds on the same machine earlier the same day, with a candidate of 1.10.0, gave 1.52 times by geometric mean and 15 of 66 slower. `import-mathlib` was 30%, 34% and 68% slower there.

```sh
# December 23, 2026, 17:24 to 17:43 UTC
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.11.0>@SLEAN_CDN=0 --label slean-1.11.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.11.0.json --json compare.json > compare.txt
```

It ran in three parts (all but Mathlib's, Mathlib's, `prog-cedar-authorize`), which `lean-bench merge` put together.

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.88       6.56    0.603        915       1279    1.398
bv-sat                   tactics          16.00      11.53    0.720        867       1284    1.482
grind                    tactics          26.81       9.74    0.363       1572       1063    0.676
simp                     tactics          17.23       5.15    0.299        790       1095    1.385
doomed-tc-search         elaboration       5.63       2.54    0.451        850        954    1.122
generated-data-heavy     elaboration      24.24      16.80    0.693       1371       1692    1.234
parser-macro             elaboration      23.62       7.46    0.316       1184       1201    1.015
pretty-print             elaboration       5.47       3.64    0.666       1616       2044    1.265
recursion-match          elaboration      25.97      16.61    0.640       1927       2350    1.219
structures               elaboration      14.27       3.73    0.262        524        740    1.412
big-proof                kernel           43.00      13.30    0.309       2550       2776    1.089
kernel-check             kernel           73.58       4.75    0.065       1057       2830    2.677
kernel-reduce            kernel           22.52       3.85    0.171        956       1092    1.141
codegen                  compiler         17.71       8.40    0.475        768       1929    2.510
interpreter              runtime          19.10       1.15    0.060       1740        807    0.464
layout-structs           runtime           1.02       0.48    0.470         69         63    0.905
native-runtime           runtime           7.61       6.98    0.917        123        131    1.066
cb-binarytrees           compiled          0.93       0.82    0.881        131        144    1.099
cb-binarytrees-st        compiled          4.80       4.28    0.892        131        110    0.843
cb-channel               compiled          8.13       4.14    0.509         20         22    1.080
cb-const-fold            compiled          1.43       1.39    0.974       1137       1272    1.119
cb-deriv                 compiled          0.85       0.69    0.807        423        430    1.016
cb-hashmap               compiled          0.34       0.33    0.959         13         18    1.421
cb-ilean-roundtrip       compiled          2.10       1.74    0.827        476        513    1.078
cb-io-compute            compiled          3.74       3.58    0.957        281        203    0.723
cb-iterators             compiled          0.04       0.05    1.238         20         18    0.895
cb-liasolver             compiled          0.33       0.39    1.162         68         97    1.437
cb-nat-repr              compiled          2.76       2.66    0.966          7         12    1.761
cb-parser                compiled          4.54       5.83    1.284         72         98    1.349
cb-phashmap              compiled          0.90       0.98    1.096         72         97    1.356
cb-qsort                 compiled          2.07       1.80    0.867          7         12    1.761
cb-rbmap                 compiled          0.84       0.84    0.996         83         90    1.087
cb-rbmap-checkpoint      compiled          2.35       2.43    1.033       2296       2300    1.002
cb-rbmap-fbip            compiled          0.70       0.52    0.741         83         90    1.088
cb-rbmap-library         compiled          0.82       1.10    1.335        155        153    0.988
cb-select                compiled          0.27       0.30    1.130         11         24    2.098
cb-sigma-iterator        compiled          0.14       0.20    1.367          7         21    2.930
cb-treemap               compiled          1.87       1.98    1.057         17         21    1.247
cb-unionfind             compiled          1.83       1.72    0.942         99        106    1.074
prog-cedar-authorize     programs          5.29       4.41    0.835         66         91    1.387
lake-incremental         build             0.61       0.41    0.672        303        440    1.451
lake-parallel            build             1.74       1.43    0.823        341       1240    3.634
lakefile-lean-custom     build             2.49       1.61    0.648        868       1612    1.859
precompile-tactics       build             5.38       2.99    0.556       1602       3438    2.146
cli-proof-edit           incremental      11.38       5.57    0.489        560        769    1.374
lsp-proof-edit           incremental       9.60       4.73    0.493        619        801    1.293
lsp-soak                 incremental      13.49       7.75    0.575        557        739    1.326
mathlib-edit-field-cli   incremental       4.64       2.90    0.625        747       1273    1.704
mathlib-edit-field-lsp   incremental       2.94       0.88    0.298        851       1231    1.447
mathlib-edit-matrix-cli  incremental      18.07       9.25    0.512       1093       1565    1.432
mathlib-edit-matrix-lsp  incremental      10.49       5.25    0.501       1132       1760    1.554
mathlib-edit-order-cli   incremental       5.58       4.65    0.833        669       1157    1.730
mathlib-edit-order-lsp   incremental       3.26       2.63    0.807        838       1222    1.459
dsp-portfolio            search            0.95       1.22    1.288        513        628    1.225
tactic-tree              search            9.27       3.23    0.349        541        711    1.313
repl-mathlib             prover           14.59      11.21    0.768       6772       8411    1.242
repl-multi-client        prover            1.28       0.67    0.524       1885       2354    1.249
library-search           mathlib          13.69      11.17    0.816       9720      11415    1.174
startup-tactics          mathlib           9.28       8.49    0.915       8782       9862    1.123
import-lean              workflow          0.65       0.33    0.509       1552       2047    1.319
import-lean-first        workflow          0.64       0.33    0.508       1555       2055    1.321
import-mathlib           workflow          2.66       3.98    1.497       6706       7681    1.145
import-mathlib-first     workflow          2.91       3.96    1.358       6708       7688    1.146
lake-mathlib-edit        workflow          6.29       3.89    0.617       1601       2572    1.607
lsp-open-mathlib         workflow          7.73       6.07    0.785       6722       7283    1.083
mathlib-headers          workflow          8.52       6.84    0.803        884       1429    1.616
proofs-100               workflow          3.21       4.39    1.368       6783       7703    1.136

geometric mean per category:
  build        time   0.668  rss   2.141  (4 programs)
  compiled     time   0.979  rss   1.226  (22 programs)
  compiler     time   0.475  rss   2.510  (1 program)
  elaboration  time   0.471  rss   1.205  (6 programs)
  incremental  time   0.548  rss   1.473  (9 programs)
  kernel       time   0.151  rss   1.493  (3 programs)
  mathlib      time   0.864  rss   1.148  (2 programs)
  programs     time   0.835  rss   1.387  (1 program)
  prover       time   0.634  rss   1.246  (2 programs)
  runtime      time   0.296  rss   0.765  (3 programs)
  search       time   0.670  rss   1.268  (2 programs)
  tactics      time   0.466  rss   1.180  (4 programs)
  workflow     time   0.853  rss   1.282  (8 programs)

geometric mean ratio over 67 programs: time 0.653, peak RSS 1.301
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.678, peak RSS 1.326

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +10 MiB  other    +108 MiB   settled: base      -0 MiB  other    +108 MiB
  lsp-soak                 base     +22 MiB  other    +109 MiB   settled: base     +13 MiB  other    +109 MiB
  mathlib-edit-field-lsp   base     +18 MiB  other     +50 MiB   settled: base      +6 MiB  other     +50 MiB
  mathlib-edit-matrix-lsp  base     +24 MiB  other    +134 MiB   settled: base     +13 MiB  other    +134 MiB
  mathlib-edit-order-lsp   base     +15 MiB  other     +90 MiB   settled: base      +1 MiB  other     +90 MiB
```

`v4.36.0.json` and `slean-1.11.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
