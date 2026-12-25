# v4.36.0-slean.1.16.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.16.0 is 1.62 times as fast as Lean v4.36.0 (time 0.618, geometric mean). The sum of all of them is 342.4 s against 697.5 s, 2.04 times as fast. 11 of the 67 are slower than stock, by up to 24%. The largest process uses 1.37 times stock's memory.** Processor time is 1,105 s against 2,005 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.54 times as fast (0.649) and uses 1.34 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib-first` | 2.88 | 3.58 | +24% |
| `import-mathlib` | 2.91 | 3.60 | +24% |
| `cb-rbmap-checkpoint` | 2.38 | 2.91 | +22% |
| `proofs-100` | 3.74 | 4.30 | +15% |
| `cb-rbmap-library` | 0.99 | 1.10 | +11% |
| `cb-binarytrees` | 1.16 | 1.27 | +9% |
| `cb-select` | 0.33 | 0.36 | +8% |
| `cb-phashmap` | 1.11 | 1.17 | +6% |
| `cb-const-fold` | 1.69 | 1.77 | +5% |
| `cb-hashmap` | 0.41 | 0.43 | +4% |
| `cb-treemap` | 2.41 | 2.47 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 2.45 s, stock's 2.69 (medians of nine runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 48.4 s against 63.9 s (0.85 by geometric mean).

## Memory

56 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 5.8 times (2,000 MiB against 342), `kernel-check` 2.7 times (2,866 MiB against 1,054), `structures` 2.6 times (1,385 MiB against 526), `repl-multi-client` 2.6 times (5,082 MiB against 1,960).

## Against 1.15.0 and 1.12.0

1.15.0's published archive ran in the same rounds, after 1.16.0: 342.2 s in all, and 1.16.0 takes 0.2% longer by geometric mean; single ones vary by more than that from run to run. By 5% or more, in one run each: `precompile-tactics` 4.35 → 3.73 s; `lsp-open-mathlib` 7.29 → 6.49 s; `import-mathlib-first` 3.78 → 3.58 s; `tactic-tree` 3.10 → 3.26 s; `cb-binarytrees-st` 5.39 → 5.85 s; `cb-binarytrees` 1.10 → 1.27 s. Those ran five times each by turns afterwards (medians): `precompile-tactics` 4.32 → 3.72 s; `import-mathlib-first` 3.57 → 3.57 s; `tactic-tree` 3.05 → 3.09 s; `lsp-open-mathlib` 6.55 → 6.67 s; `cb-binarytrees-st` 5.31 → 5.56 s; `cb-binarytrees` 1.19 → 1.26 s.

9 benchmarks took longer with 1.14.0 than with 1.12.0. These ran with 1.16.0 by turns with 1.12.0, five times each (medians); the other 58 weren't held against 1.12.0 again:

- **`big-proof` takes 1.8 times as long** (23.6 s, 13.0 with 1.12.0) **and 1.4 times the memory.** It gives 3,200 large proofs to the kernel, which keeps a record of every constant that it accepted since 1.13.0, and reads all of them once more at the end of the file.
- `simp` +14%, `recursion-match` +13%, `structures` +12%, `parser-macro` +12%, `grind` +11%, `kernel-reduce` +9%, `cli-proof-edit` +7%, `precompile-tactics` +2%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, copied anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the published archive `slean-4.36.0-slean.1.16.0-linux.tar.zst` (commit `507418dfd0`, SHA-256 `083aced8bc6efa4e3e141ed6e482dff12aa4a4cfc283855747ea4f8fb7d10cbc`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparisons: `slean-4.36.0-slean.1.15.0-linux.tar.zst` (commit `4fcdd140b4`, SHA-256 `96a21415bd5887e507b766c4564ee028cba02f4400f121dabaf99cb0e7cff96d`) and `slean-4.36.0-slean.1.12.0-linux.tar.zst` (commit `dceaee02a1`, SHA-256 `60698f99702d2ebba7ce2a8226c4ba6bf0ea8030e72ef0187cee84e572a36c39`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 3.8 to 26.1 every five seconds (median 5.4, 403 samples, the benchmarks' own threads included). 1.15.0's round, on the page before, had a median of 17.5: compare this page's sides with each other, not its seconds with that page's.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.16.0, then 1.15.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 12:50 to 13:18 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.16.0> --label slean-1.16.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.15.0> --label slean-1.15.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.16.0.json --json compare.json > compare.txt
```

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.30       8.04    0.604        919       1702    1.851
bv-sat                   tactics          19.56      14.20    0.726        874       1702    1.947
grind                    tactics          31.72      12.25    0.386       1573       1719    1.093
simp                     tactics          20.37       6.55    0.321        790       1761    2.227
doomed-tc-search         elaboration       6.85       3.43    0.501        844       1548    1.835
generated-data-heavy     elaboration      29.09      21.02    0.722       1372       2362    1.721
parser-macro             elaboration      28.92      14.83    0.513       1186       1880    1.586
pretty-print             elaboration       6.68       4.36    0.653       1619       2118    1.308
recursion-match          elaboration      31.39      21.45    0.683       1925       2390    1.242
structures               elaboration      17.41       5.17    0.297        526       1385    2.634
big-proof                kernel           52.65      23.42    0.445       2555       3887    1.522
kernel-check             kernel           89.85       5.30    0.059       1054       2866    2.720
kernel-reduce            kernel           25.18       4.71    0.187        964       1720    1.785
codegen                  compiler         20.68      11.39    0.551        770       1704    2.214
interpreter              runtime          23.16       1.42    0.061       1748       1439    0.823
layout-structs           runtime           1.24       0.60    0.485         68         58    0.853
native-runtime           runtime           9.50       8.40    0.885        123        126    1.024
cb-binarytrees           compiled          1.16       1.27    1.091        131        139    1.058
cb-binarytrees-st        compiled          6.01       5.85    0.974        131        105    0.801
cb-channel               compiled         23.82      10.75    0.451         19         17    0.896
cb-const-fold            compiled          1.69       1.77    1.046       1138       1397    1.228
cb-deriv                 compiled          0.95       0.89    0.941        423        428    1.010
cb-hashmap               compiled          0.41       0.43    1.036         13          8    0.667
cb-ilean-roundtrip       compiled          2.46       1.83    0.743        500        496    0.992
cb-io-compute            compiled          3.97       3.63    0.916        279        202    0.724
cb-iterators             compiled          0.05       0.03    0.675         18         12    0.683
cb-liasolver             compiled          0.41       0.37    0.914         68         77    1.142
cb-nat-repr              compiled          3.49       3.13    0.898          8          6    0.647
cb-parser                compiled          5.51       4.67    0.846         76         79    1.045
cb-phashmap              compiled          1.11       1.17    1.062         72         79    1.103
cb-qsort                 compiled          2.53       2.28    0.904          7          7    1.029
cb-rbmap                 compiled          1.00       0.88    0.878         83         86    1.035
cb-rbmap-checkpoint      compiled          2.38       2.91    1.221       2296       2296    1.000
cb-rbmap-fbip            compiled          0.83       0.45    0.538         83         85    1.023
cb-rbmap-library         compiled          0.99       1.10    1.111        156        161    1.033
cb-select                compiled          0.33       0.36    1.082         10         19    1.929
cb-sigma-iterator        compiled          0.17       0.04    0.245          7          6    0.824
cb-treemap               compiled          2.41       2.47    1.021         15         15    1.000
cb-unionfind             compiled          2.27       2.14    0.945         99        101    1.023
prog-cedar-authorize     programs          6.48       5.82    0.898         66         73    1.113
lake-incremental         build             0.82       0.50    0.605        310        422    1.359
lake-parallel            build             2.04       1.65    0.810        342       2000    5.843
lakefile-lean-custom     build             2.75       1.98    0.720        878       1872    2.131
precompile-tactics       build             6.22       3.73    0.601       1606       3457    2.152
cli-proof-edit           incremental      13.93       7.53    0.541        566        705    1.246
lsp-proof-edit           incremental      11.38       5.41    0.475        614       1506    2.455
lsp-soak                 incremental      15.65       8.56    0.547        560       1453    2.592
mathlib-edit-field-cli   incremental       5.37       3.48    0.648        759       1266    1.667
mathlib-edit-field-lsp   incremental       3.62       0.81    0.223        868       1531    1.764
mathlib-edit-matrix-cli  incremental      21.91      10.42    0.476       1110       1622    1.462
mathlib-edit-matrix-lsp  incremental      13.01       6.06    0.465       1140       1707    1.497
mathlib-edit-order-cli   incremental       6.78       5.34    0.788        689       1141    1.656
mathlib-edit-order-lsp   incremental       3.95       2.96    0.749        859       1525    1.775
dsp-portfolio            search            1.24       1.03    0.829        521       1305    2.505
tactic-tree              search           10.99       3.26    0.297        544       1373    2.525
repl-mathlib             prover           17.28      10.19    0.590       6763       7998    1.182
repl-multi-client        prover            1.61       0.75    0.465       1960       5082    2.594
library-search           mathlib          15.38       9.53    0.619       9735      11896    1.222
startup-tactics          mathlib          10.09       7.93    0.786       8788      10055    1.144
import-lean              workflow          0.71       0.42    0.583       1559       2105    1.350
import-lean-first        workflow          0.65       0.41    0.637       1558       2113    1.356
import-mathlib           workflow          2.91       3.60    1.238       6711       7801    1.162
import-mathlib-first     workflow          2.88       3.58    1.243       6713       7760    1.156
lake-mathlib-edit        workflow          6.64       4.27    0.643       1616       2450    1.516
lsp-open-mathlib         workflow          8.66       6.49    0.749       6730       7165    1.065
mathlib-headers          workflow          9.33       7.39    0.792        899       1528    1.699
proofs-100               workflow          3.74       4.30    1.148       6789       7766    1.144

geometric mean per category:
  build        time   0.678  rss   2.457  (4 programs)
  compiled     time   0.845  rss   0.967  (22 programs)
  compiler     time   0.551  rss   2.214  (1 program)
  elaboration  time   0.539  rss   1.667  (6 programs)
  incremental  time   0.517  rss   1.745  (9 programs)
  kernel       time   0.170  rss   1.947  (3 programs)
  mathlib      time   0.698  rss   1.182  (2 programs)
  programs     time   0.898  rss   1.113  (1 program)
  prover       time   0.524  rss   1.751  (2 programs)
  runtime      time   0.297  rss   0.895  (3 programs)
  search       time   0.496  rss   2.515  (2 programs)
  tactics      time   0.483  rss   1.721  (4 programs)
  workflow     time   0.841  rss   1.291  (8 programs)

geometric mean ratio over 67 programs: time 0.618, peak RSS 1.369
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.649, peak RSS 1.342

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +10 MiB  other    +137 MiB   settled: base      -0 MiB  other    +137 MiB
  lsp-soak                 base     +21 MiB  other    +141 MiB   settled: base     +14 MiB  other    +141 MiB
  mathlib-edit-field-lsp   base      +9 MiB  other     +39 MiB   settled: base      +2 MiB  other     +39 MiB
  mathlib-edit-matrix-lsp  base     +24 MiB  other    +134 MiB   settled: base     +24 MiB  other    +134 MiB
  mathlib-edit-order-lsp   base      +8 MiB  other     +88 MiB   settled: base     -12 MiB  other     +88 MiB
```

`v4.36.0.json` and `slean-1.16.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
