# v4.36.0-slean.1.17.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.17.0 is 1.65 times as fast as Lean v4.36.0 (time 0.606, geometric mean). The sum of all of them is 345.9 s against 713.0 s, 2.06 times as fast. 9 of the 67 are slower than stock, by up to 31%. The largest process uses 1.38 times stock's memory.** Processor time is 1,115 s against 2,032 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.57 times as fast (0.636) and uses 1.35 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib-first` | 2.99 | 3.92 | +31% |
| `import-mathlib` | 2.98 | 3.63 | +22% |
| `proofs-100` | 3.65 | 4.35 | +19% |
| `cb-rbmap-checkpoint` | 2.53 | 2.80 | +10% |
| `cb-phashmap` | 1.10 | 1.19 | +9% |
| `cb-hashmap` | 0.41 | 0.45 | +8% |
| `cb-select` | 0.33 | 0.35 | +6% |
| `cb-treemap` | 2.38 | 2.48 | +4% |
| `cb-const-fold` | 1.73 | 1.76 | +1% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 2.51 s, stock's 2.83; the first time 3.33 s, stock's 2.81 (medians of nine runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 45.9 s against 65.4 s (0.80 by geometric mean).

## Memory

57 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.8 times (1,944 MiB against 338), `kernel-check` 2.7 times (2,892 MiB against 1,060), `repl-multi-client` 2.7 times (5,086 MiB against 1,914), `structures` 2.7 times (1,391 MiB against 525).

## Against 1.16.0

1.16.0's published archive ran in the same rounds, after 1.17.0: 347.6 s in all, and 1.17.0 takes 1.2% less by geometric mean; single ones vary by more than that from run to run. By 5% or more, in one run each: `cb-rbmap` 0.92 → 0.67 s; `cb-rbmap-library` 1.09 → 0.89 s; `cb-rbmap-fbip` 0.45 → 0.40 s; `cb-channel` 9.66 → 8.87 s; `doomed-tc-search` 3.45 → 3.25 s; `library-search` 9.75 → 10.30 s; `import-lean` 0.42 → 0.44 s; `cb-hashmap` 0.42 → 0.45 s; `proofs-100` 4.03 → 4.35 s; `mathlib-edit-order-lsp` 2.89 → 3.24 s. Those and some that moved less ran five times each by turns afterwards (medians): `cb-rbmap` 0.87 → 0.67 s; `cb-rbmap-library` 1.09 → 0.90 s; `cb-channel` 10.59 → 9.07 s; `cb-rbmap-fbip` 0.45 → 0.39 s; `cb-rbmap-checkpoint` 2.84 → 2.79 s; `cb-phashmap` 1.19 → 1.19 s; `doomed-tc-search` 3.37 → 3.38 s; `library-search` 9.96 → 9.99 s; `startup-tactics` 7.96 → 8.06 s; `cb-hashmap` 0.43 → 0.44 s; `import-lean` 0.41 → 0.42 s; `import-lean-first` 0.41 → 0.42 s; `proofs-100` 4.25 → 4.41 s; `mathlib-edit-order-lsp` 2.96 → 3.08 s.

What takes longer than with 1.12.0 wasn't measured again: see [1.16.0's page](../v4.36.0-slean.1.16.0/README.md#against-1150-and-1120).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, copied anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.17.0-linux.tar.zst` (commit `526254359f`, SHA-256 `ff9023d52de76f8aa1ec7352cc06085a52285dd5b17d9257258c6522ea5496ce`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.16.0-linux.tar.zst` (commit `507418dfd0`, SHA-256 `083aced8bc6efa4e3e141ed6e482dff12aa4a4cfc283855747ea4f8fb7d10cbc`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 18.2 to 42.6 every five seconds (median 22.5, 356 samples, the benchmarks' own threads included). Another machine than for 1.16.0's page, whose round had a median of 5.4: compare this page's sides with each other, not its seconds with that page's.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.17.0, then 1.16.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 16:14 to 16:43 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.17.0> --label slean-1.17.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.16.0> --label slean-1.16.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.17.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.17.0-linux@SLEAN_CDN=0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.59       8.20    0.604        913       1696    1.857
bv-sat                   tactics          19.80      14.51    0.733        870       1697    1.951
grind                    tactics          32.19      12.59    0.391       1581       1733    1.096
simp                     tactics          21.02       6.76    0.322        792       1760    2.223
doomed-tc-search         elaboration       6.99       3.25    0.464        848       1547    1.825
generated-data-heavy     elaboration      29.82      20.98    0.704       1370       2405    1.755
parser-macro             elaboration      30.13      14.85    0.493       1184       1848    1.561
pretty-print             elaboration       6.68       4.48    0.671       1617       2108    1.303
recursion-match          elaboration      32.16      22.14    0.688       1933       2377    1.230
structures               elaboration      17.46       5.28    0.302        525       1391    2.651
big-proof                kernel           53.13      23.93    0.450       2556       3883    1.519
kernel-check             kernel           91.04       5.61    0.062       1060       2892    2.728
kernel-reduce            kernel           26.42       4.91    0.186        960       1710    1.781
codegen                  compiler         23.25      11.79    0.507        767       1697    2.212
interpreter              runtime          23.13       1.44    0.062       1748       1431    0.819
layout-structs           runtime           1.24       0.60    0.483         67         57    0.844
native-runtime           runtime           9.65       8.17    0.847        123        126    1.026
cb-binarytrees           compiled          1.23       1.21    0.977        131        140    1.070
cb-binarytrees-st        compiled          5.96       5.69    0.956        131        106    0.810
cb-channel               compiled         24.54       8.87    0.362         21         17    0.825
cb-const-fold            compiled          1.73       1.76    1.014       1137       1399    1.230
cb-deriv                 compiled          0.99       0.89    0.901        423        425    1.004
cb-hashmap               compiled          0.41       0.45    1.079         11          8    0.764
cb-ilean-roundtrip       compiled          2.51       1.83    0.730        506        496    0.979
cb-io-compute            compiled          4.16       3.78    0.907        279        202    0.725
cb-iterators             compiled          0.05       0.03    0.687         20         11    0.550
cb-liasolver             compiled          0.41       0.37    0.909         68         80    1.186
cb-nat-repr              compiled          3.41       3.08    0.904          7         10    1.319
cb-parser                compiled          5.57       4.68    0.841         74         83    1.116
cb-phashmap              compiled          1.10       1.19    1.086         72         79    1.096
cb-qsort                 compiled          2.55       2.26    0.886          9          7    0.769
cb-rbmap                 compiled          1.04       0.67    0.644         83         86    1.040
cb-rbmap-checkpoint      compiled          2.53       2.80    1.104       2296       2297    1.001
cb-rbmap-fbip            compiled          0.83       0.40    0.480         83         86    1.036
cb-rbmap-library         compiled          1.00       0.89    0.897        154        162    1.054
cb-select                compiled          0.33       0.35    1.057         11         19    1.712
cb-sigma-iterator        compiled          0.18       0.04    0.230          7          8    1.143
cb-treemap               compiled          2.38       2.48    1.042         17         12    0.738
cb-unionfind             compiled          2.47       2.14    0.866         99        102    1.029
prog-cedar-authorize     programs          6.51       5.88    0.903         66         75    1.142
lake-incremental         build             0.83       0.50    0.608        307        404    1.317
lake-parallel            build             2.05       1.64    0.803        338       1944    5.761
lakefile-lean-custom     build             2.89       2.02    0.700        863       1816    2.103
precompile-tactics       build             6.31       3.82    0.605       1607       3372    2.098
cli-proof-edit           incremental      14.00       7.61    0.543        569        703    1.235
lsp-proof-edit           incremental      11.53       5.33    0.462        610       1490    2.442
lsp-soak                 incremental      15.91       8.38    0.526        552       1420    2.572
mathlib-edit-field-cli   incremental       5.56       3.57    0.643        743       1254    1.687
mathlib-edit-field-lsp   incremental       3.63       0.79    0.219        852       1525    1.791
mathlib-edit-matrix-cli  incremental      22.10      10.61    0.480       1096       1619    1.477
mathlib-edit-matrix-lsp  incremental      12.86       6.09    0.473       1130       1720    1.522
mathlib-edit-order-cli   incremental       6.97       5.42    0.778        669       1137    1.699
mathlib-edit-order-lsp   incremental       4.12       3.24    0.786        843       1532    1.818
dsp-portfolio            search            1.25       1.03    0.824        519       1301    2.509
tactic-tree              search           11.24       3.22    0.287        536       1374    2.562
repl-mathlib             prover           17.76      10.51    0.592       6766       8009    1.184
repl-multi-client        prover            1.70       0.75    0.440       1914       5086    2.658
library-search           mathlib          15.50      10.30    0.664       9706      11899    1.226
startup-tactics          mathlib          10.51       8.31    0.790       8775      10064    1.147
import-lean              workflow          0.67       0.44    0.660       1553       2126    1.369
import-lean-first        workflow          0.67       0.43    0.639       1552       2110    1.360
import-mathlib           workflow          2.98       3.63    1.218       6698       7797    1.164
import-mathlib-first     workflow          2.99       3.92    1.311       6697       7822    1.168
lake-mathlib-edit        workflow          7.10       4.38    0.617       1606       2458    1.531
lsp-open-mathlib         workflow          9.23       6.89    0.747       6712       7157    1.066
mathlib-headers          workflow          9.42       7.51    0.797        883       1522    1.722
proofs-100               workflow          3.65       4.35    1.194       6795       7786    1.146

geometric mean per category:
  build        time   0.674  rss   2.406  (4 programs)
  compiled     time   0.797  rss   0.981  (22 programs)
  compiler     time   0.507  rss   2.212  (1 program)
  elaboration  time   0.531  rss   1.664  (6 programs)
  incremental  time   0.516  rss   1.761  (9 programs)
  kernel       time   0.173  rss   1.947  (3 programs)
  mathlib      time   0.725  rss   1.186  (2 programs)
  programs     time   0.903  rss   1.142  (1 program)
  prover       time   0.510  rss   1.774  (2 programs)
  runtime      time   0.294  rss   0.892  (3 programs)
  search       time   0.486  rss   2.536  (2 programs)
  tactics      time   0.486  rss   1.724  (4 programs)
  workflow     time   0.859  rss   1.300  (8 programs)

geometric mean ratio over 67 programs: time 0.606, peak RSS 1.377
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.636, peak RSS 1.351

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base      +8 MiB  other    +127 MiB   settled: base      -4 MiB  other    +127 MiB
  lsp-soak                 base     +22 MiB  other    +110 MiB   settled: base     +16 MiB  other    +110 MiB
  mathlib-edit-field-lsp   base     +20 MiB  other     +41 MiB   settled: base     +11 MiB  other     +41 MiB
  mathlib-edit-matrix-lsp  base     +26 MiB  other    +134 MiB   settled: base     +26 MiB  other    +134 MiB
  mathlib-edit-order-lsp   base      +8 MiB  other    +100 MiB   settled: base      -9 MiB  other    +100 MiB
```

`v4.36.0.json` and `slean-1.17.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
