# v4.36.0-slean.1.13.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.13.0 is 1.64 times as fast as Lean v4.36.0 (time 0.611, geometric mean). The sum of all of them is 341.6 s against 701.0 s, 2.05 times as fast. 10 of the 67 are slower than stock, by up to 32%. The largest process uses 1.18 times stock's memory.** Processor time is 1,092 s against 2,024 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.55 times as fast (0.643) and uses 1.19 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 3.00 | 3.98 | +32% |
| `import-mathlib-first` | 3.05 | 3.98 | +30% |
| `cb-rbmap-checkpoint` | 2.38 | 2.80 | +18% |
| `cb-select` | 0.32 | 0.37 | +13% |
| `cb-rbmap-library` | 0.98 | 1.11 | +13% |
| `cb-phashmap` | 1.10 | 1.19 | +8% |
| `proofs-100` | 3.91 | 4.18 | +7% |
| `cb-const-fold` | 1.68 | 1.76 | +5% |
| `cb-treemap` | 2.41 | 2.50 | +4% |
| `cb-hashmap` | 0.41 | 0.42 | +3% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 2.50 s, stock's 2.80 (medians of seven runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 47.2 s against 63.8 s (0.83 by geometric mean).

## Memory

54 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.7 times (1,247 MiB against 339), `kernel-check` 2.6 (2,844 against 1,079), `precompile-tactics` 2.1 (3,322 against 1,609), `lakefile-lean-custom` 1.8 (1,552 against 876).

## Against 1.12.0

1.12.0's published archive ran in the same rounds, after 1.13.0. By the sum it is as fast (340.8 s); by geometric mean 1.13.0 takes 7% less time (1.12.0 is 1.52 times as fast as stock). 23 of the 67 are faster by 5% or more, among them both imports of Mathlib and 10 of the `cb-…` programs. Nine are slower:

- **`big-proof` takes 1.8 times as long** (23.3 s, 13.0 with 1.12.0) **and 1.4 times the memory.** It gives 3,200 large proofs to the kernel, which keeps a record of every constant that it accepted since 1.13.0, and reads all of them once more at the end of the file.
- Eight more were run again, seven times each by turns with 1.12.0 (medians): `precompile-tactics` +16%, `recursion-match` +12%, `structures` +11%, `grind` +10%, `simp` +9%, `cli-proof-edit` and `parser-macro` +7%, `kernel-reduce` +6%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the published archive `slean-4.36.0-slean.1.13.0-linux.tar.zst` (commit `8d4098353c`, SHA-256 `cecec9faae5b323c4927e5ae2ca04ff9ee335cb27442ba1a788eebd639dfe6c5`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison with 1.12.0: `slean-4.36.0-slean.1.12.0-linux.tar.zst` (commit `dceaee02a1`, SHA-256 `60698f99702d2ebba7ce2a8226c4ba6bf0ea8030e72ef0187cee84e572a36c39`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 3.2 to 23.7 every five seconds (median 5.2, 359 samples, the benchmarks' own threads included), 3.4 at the start.
  - A first try on another machine was stopped after four benchmarks, since other work used half of its processors, and none of its numbers is here.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.13.0, then 1.12.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 00:38 to 01:07 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.13.0> --label slean-1.13.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.12.0> --label slean-1.12.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.13.0.json --json compare.json > compare.txt
```

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.28       8.04    0.606        916       1204    1.315
bv-sat                   tactics          19.69      14.22    0.722        870       1202    1.380
grind                    tactics          31.73      12.10    0.381       1577       1016    0.644
simp                     tactics          20.24       6.27    0.310        790       1072    1.357
doomed-tc-search         elaboration       6.86       3.23    0.471        853        850    0.997
generated-data-heavy     elaboration      28.97      20.53    0.709       1369       1698    1.240
parser-macro             elaboration      28.88      14.27    0.494       1191       1166    0.979
pretty-print             elaboration       6.76       4.38    0.648       1624       1982    1.220
recursion-match          elaboration      31.64      21.54    0.681       1934       2242    1.159
structures               elaboration      17.30       5.10    0.295        530        695    1.312
big-proof                kernel           52.75      23.29    0.442       2573       3770    1.465
kernel-check             kernel           90.36       5.21    0.058       1079       2844    2.635
kernel-reduce            kernel           25.36       4.69    0.185        964       1084    1.124
codegen                  compiler         20.81      10.87    0.522        772        978    1.266
interpreter              runtime          23.14       1.36    0.059       1754        744    0.424
layout-structs           runtime           1.25       0.63    0.503         69         59    0.864
native-runtime           runtime           9.51       8.84    0.930        123        126    1.024
cb-binarytrees           compiled          1.25       1.10    0.878        131        138    1.051
cb-binarytrees-st        compiled          5.94       5.47    0.922        131        106    0.809
cb-channel               compiled         23.49      10.24    0.436         19         16    0.818
cb-const-fold            compiled          1.68       1.76    1.051       1137       1397    1.229
cb-deriv                 compiled          0.98       0.91    0.937        425        426    1.004
cb-hashmap               compiled          0.41       0.42    1.026         13          8    0.667
cb-ilean-roundtrip       compiled          2.47       1.94    0.785        502        493    0.983
cb-io-compute            compiled          3.97       3.60    0.906        279        199    0.712
cb-iterators             compiled          0.05       0.03    0.649         20         11    0.555
cb-liasolver             compiled          0.41       0.38    0.923         66         75    1.146
cb-nat-repr              compiled          3.41       3.06    0.898          7          7    0.986
cb-parser                compiled          5.51       4.63    0.840         76         76    1.009
cb-phashmap              compiled          1.10       1.19    1.080         72         75    1.045
cb-qsort                 compiled          2.54       2.21    0.870          7         10    1.352
cb-rbmap                 compiled          0.99       0.86    0.867         83         87    1.043
cb-rbmap-checkpoint      compiled          2.38       2.80    1.176       2296       2298    1.001
cb-rbmap-fbip            compiled          0.82       0.45    0.554         83         88    1.059
cb-rbmap-library         compiled          0.98       1.11    1.127        156        158    1.016
cb-select                compiled          0.32       0.37    1.131         11         20    1.830
cb-sigma-iterator        compiled          0.17       0.04    0.241          7          9    1.324
cb-treemap               compiled          2.41       2.50    1.037         17         14    0.815
cb-unionfind             compiled          2.57       2.12    0.826         99        104    1.044
prog-cedar-authorize     programs          6.47       5.83    0.901         66         71    1.082
lake-incremental         build             0.83       0.50    0.606        312        425    1.363
lake-parallel            build             2.05       1.58    0.770        339       1247    3.679
lakefile-lean-custom     build             2.89       1.95    0.674        876       1552    1.771
precompile-tactics       build             6.44       4.33    0.673       1609       3322    2.064
cli-proof-edit           incremental      13.94       7.40    0.531        578        711    1.231
lsp-proof-edit           incremental      11.43       5.23    0.457        605        806    1.331
lsp-soak                 incremental      15.69       8.40    0.535        568        724    1.273
mathlib-edit-field-cli   incremental       5.49       3.55    0.647        751       1272    1.694
mathlib-edit-field-lsp   incremental       3.64       0.80    0.220        864       1198    1.386
mathlib-edit-matrix-cli  incremental      22.11      10.58    0.479       1107       1645    1.486
mathlib-edit-matrix-lsp  incremental      13.35       6.07    0.455       1152       1685    1.464
mathlib-edit-order-cli   incremental       6.82       5.49    0.805        683       1134    1.659
mathlib-edit-order-lsp   incremental       3.91       2.98    0.762        854       1190    1.393
dsp-portfolio            search            1.28       1.03    0.807        522        601    1.152
tactic-tree              search           11.04       3.11    0.282        539        683    1.267
repl-mathlib             prover           17.80      10.51    0.591       6762       7998    1.183
repl-multi-client        prover            1.59       0.68    0.426       1928       2281    1.183
library-search           mathlib          15.29      10.25    0.670       9722      11693    1.203
startup-tactics          mathlib          10.21       8.05    0.789       8787       9827    1.118
import-lean              workflow          0.68       0.42    0.616       1558       1978    1.269
import-lean-first        workflow          0.68       0.40    0.589       1558       1985    1.274
import-mathlib           workflow          3.00       3.98    1.325       6710       7586    1.131
import-mathlib-first     workflow          3.05       3.98    1.304       6711       7574    1.129
lake-mathlib-edit        workflow          6.84       4.46    0.652       1615       2440    1.511
lsp-open-mathlib         workflow          8.86       6.67    0.753       6731       7173    1.066
mathlib-headers          workflow          9.37       7.41    0.791        896       1462    1.632
proofs-100               workflow          3.91       4.18    1.069       6776       7577    1.118

geometric mean per category:
  build        time   0.678  rss   2.069  (4 programs)
  compiled     time   0.829  rss   0.992  (22 programs)
  compiler     time   0.522  rss   1.266  (1 program)
  elaboration  time   0.527  rss   1.144  (6 programs)
  incremental  time   0.513  rss   1.427  (9 programs)
  kernel       time   0.168  rss   1.631  (3 programs)
  mathlib      time   0.727  rss   1.160  (2 programs)
  programs     time   0.901  rss   1.082  (1 program)
  prover       time   0.502  rss   1.183  (2 programs)
  runtime      time   0.302  rss   0.722  (3 programs)
  search       time   0.477  rss   1.208  (2 programs)
  tactics      time   0.477  rss   1.122  (4 programs)
  workflow     time   0.845  rss   1.253  (8 programs)

geometric mean ratio over 67 programs: time 0.611, peak RSS 1.175
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.643, peak RSS 1.193

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +14 MiB  other    +135 MiB   settled: base      +2 MiB  other    +135 MiB
  lsp-soak                 base     +17 MiB  other    +117 MiB   settled: base     +11 MiB  other    +117 MiB
  mathlib-edit-field-lsp   base     +14 MiB  other     +37 MiB   settled: base      +3 MiB  other     +37 MiB
  mathlib-edit-matrix-lsp  base     +36 MiB  other    +151 MiB   settled: base     +36 MiB  other    +151 MiB
  mathlib-edit-order-lsp   base     +16 MiB  other     +99 MiB   settled: base      -4 MiB  other     +99 MiB
```

`v4.36.0.json` and `slean-1.13.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
