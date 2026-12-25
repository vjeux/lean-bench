# v4.36.0-slean.1.14.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.14.0 is 1.65 times as fast as Lean v4.36.0 (time 0.604, geometric mean). The sum of all of them is 339.7 s against 699.9 s, 2.06 times as fast. 10 of the 67 are slower than stock, by up to 21%. The largest process uses 1.21 times stock's memory.** Processor time is 1,092 s against 2,032 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.57 times as fast (0.636) and uses 1.22 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib-first` | 3.15 | 3.81 | +21% |
| `import-mathlib` | 3.14 | 3.78 | +20% |
| `cb-rbmap-checkpoint` | 2.41 | 2.85 | +18% |
| `proofs-100` | 3.69 | 4.10 | +11% |
| `cb-rbmap-library` | 0.98 | 1.09 | +11% |
| `cb-select` | 0.33 | 0.36 | +10% |
| `cb-const-fold` | 1.69 | 1.78 | +5% |
| `cb-phashmap` | 1.13 | 1.17 | +4% |
| `cb-treemap` | 2.37 | 2.47 | +4% |
| `cb-hashmap` | 0.41 | 0.42 | +2% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. With that remembered, `import Mathlib` took 2.52 s, stock's 2.87 (medians of seven runs by turns on the same machine). The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 48.4 s against 63.8 s (0.83 by geometric mean).

## Memory

56 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.8 times (1,298 MiB against 343), `kernel-check` 2.7 (2,866 against 1,078), `precompile-tactics` 2.1 (3,396 against 1,611), `lakefile-lean-custom` 2.0 (1,698 against 868).

## Against 1.13.0 and 1.12.0

1.13.0's published archive ran in the same rounds, after 1.14.0: 337.7 s in all, and the same by geometric mean (1.00).

Nine benchmarks take longer than with 1.12.0. They were run again by turns with 1.12.0, five times each (medians):

- **`big-proof` takes 1.8 times as long** (23.6 s, 12.9 with 1.12.0) **and 1.3 times the memory.** It gives 3,200 large proofs to the kernel, which keeps a record of every constant that it accepted since 1.13.0, and reads all of them once more at the end of the file.
- `precompile-tactics` +17%, `recursion-match` +12%, `structures` +11%, `grind` and `simp` +10%, `cli-proof-edit` +9%, `parser-macro` +8%, `kernel-reduce` +6%.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the published archive `slean-4.36.0-slean.1.14.0-linux.tar.zst` (commit `bb5e2cb359`, SHA-256 `8bc6d5c2c6605c7f8aa902bc8c10e7a5626a7e1bd23dd22724ff2a54c1ff73fa`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparisons: `slean-4.36.0-slean.1.13.0-linux.tar.zst` (commit `8d4098353c`, SHA-256 `cecec9faae5b323c4927e5ae2ca04ff9ee335cb27442ba1a788eebd639dfe6c5`) and `slean-4.36.0-slean.1.12.0-linux.tar.zst` (commit `dceaee02a1`, SHA-256 `60698f99702d2ebba7ce2a8226c4ba6bf0ea8030e72ef0187cee84e572a36c39`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network. `repl-mathlib` with slean 1.14.0 ran 34 minutes after the others: the source of its program wasn't in that toolchain's directory at first. In that second round stock Lean took 17.81 s (17.80 in the first).
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Load: 3.6 to 46.4 every five seconds (median 5.2, 339 samples, the benchmarks' own threads included), 4.6 at the start.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.14.0, then 1.13.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 25, 2026, 05:14 to 05:42 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.14.0> --label slean-1.14.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.13.0> --label slean-1.13.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.14.0.json --json compare.json > compare.txt
```

## Results

```
benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.27       8.03    0.605        917       1440    1.570
bv-sat                   tactics          19.61      14.24    0.726        872       1430    1.640
grind                    tactics          31.09      12.02    0.387       1576       1052    0.667
simp                     tactics          20.37       6.31    0.310        796       1082    1.359
doomed-tc-search         elaboration       6.95       3.20    0.460        873        899    1.030
generated-data-heavy     elaboration      29.10      20.63    0.709       1374       1685    1.226
parser-macro             elaboration      28.90      14.36    0.497       1191       1195    1.003
pretty-print             elaboration       6.74       4.27    0.633       1623       2008    1.237
recursion-match          elaboration      31.44      21.40    0.681       1929       2266    1.175
structures               elaboration      17.37       5.06    0.292        530        701    1.321
big-proof                kernel           52.53      24.04    0.458       2566       3822    1.489
kernel-check             kernel           90.66       5.09    0.056       1078       2866    2.659
kernel-reduce            kernel           25.36       4.71    0.186        963       1058    1.099
codegen                  compiler         20.75      11.00    0.530        770        989    1.285
interpreter              runtime          23.06       1.34    0.058       1750        768    0.439
layout-structs           runtime           1.24       0.63    0.505         69         57    0.827
native-runtime           runtime           9.33       8.35    0.895        123        128    1.041
cb-binarytrees           compiled          1.25       1.21    0.972        131        140    1.070
cb-binarytrees-st        compiled          5.91       5.53    0.936        131        105    0.800
cb-channel               compiled         23.64      11.25    0.476         21         17    0.829
cb-const-fold            compiled          1.69       1.78    1.053       1137       1397    1.229
cb-deriv                 compiled          0.96       0.92    0.963        423        428    1.011
cb-hashmap               compiled          0.41       0.42    1.022         13         10    0.754
cb-ilean-roundtrip       compiled          2.48       1.94    0.783        503        493    0.981
cb-io-compute            compiled          4.01       3.64    0.907        279        202    0.722
cb-iterators             compiled          0.05       0.03    0.642         20         11    0.555
cb-liasolver             compiled          0.42       0.37    0.882         68         78    1.156
cb-nat-repr              compiled          3.41       3.07    0.902          7         10    1.319
cb-parser                compiled          5.50       4.60    0.836         74         82    1.108
cb-phashmap              compiled          1.13       1.17    1.043         70         78    1.108
cb-qsort                 compiled          2.53       2.21    0.871          8          7    0.812
cb-rbmap                 compiled          1.00       0.86    0.858         83         85    1.026
cb-rbmap-checkpoint      compiled          2.41       2.85    1.184       2296       2298    1.001
cb-rbmap-fbip            compiled          0.82       0.45    0.544         83         86    1.034
cb-rbmap-library         compiled          0.98       1.09    1.105        154        159    1.030
cb-select                compiled          0.33       0.36    1.097         13         19    1.532
cb-sigma-iterator        compiled          0.18       0.04    0.232          7          8    1.127
cb-treemap               compiled          2.37       2.47    1.039         16         14    0.879
cb-unionfind             compiled          2.28       2.13    0.934         99        102    1.029
prog-cedar-authorize     programs          6.39       5.83    0.913         66         73    1.110
lake-incremental         build             0.83       0.48    0.582        310        451    1.455
lake-parallel            build             2.04       1.53    0.751        343       1298    3.782
lakefile-lean-custom     build             2.79       1.84    0.659        868       1698    1.955
precompile-tactics       build             6.44       4.14    0.643       1611       3396    2.108
cli-proof-edit           incremental      13.94       7.38    0.529        572        720    1.260
lsp-proof-edit           incremental      11.36       5.45    0.480        613        837    1.367
lsp-soak                 incremental      15.67       8.29    0.529        559        750    1.341
mathlib-edit-field-cli   incremental       5.53       3.39    0.613        755       1450    1.922
mathlib-edit-field-lsp   incremental       3.56       0.80    0.224        861       1351    1.568
mathlib-edit-matrix-cli  incremental      21.94      10.29    0.469       1108       1787    1.613
mathlib-edit-matrix-lsp  incremental      12.79       5.93    0.464       1142       1864    1.631
mathlib-edit-order-cli   incremental       6.77       5.26    0.777        688       1327    1.927
mathlib-edit-order-lsp   incremental       3.82       2.83    0.740        858       1348    1.571
dsp-portfolio            search            1.26       1.04    0.820        522        620    1.188
tactic-tree              search           10.97       3.06    0.279        541        692    1.281
repl-mathlib             prover           17.80      10.16    0.571       6767       8013    1.184
repl-multi-client        prover            1.61       0.68    0.423       1938       2382    1.229
library-search           mathlib          15.26      10.12    0.663       9726      11692    1.202
startup-tactics          mathlib          10.64       7.71    0.725       8793       9924    1.129
import-lean              workflow          0.68       0.37    0.551       1559       2054    1.318
import-lean-first        workflow          0.68       0.37    0.543       1558       2005    1.287
import-mathlib           workflow          3.14       3.78    1.202       6710       7657    1.141
import-mathlib-first     workflow          3.15       3.81    1.212       6713       7668    1.142
lake-mathlib-edit        workflow          6.72       4.20    0.624       1616       2561    1.585
lsp-open-mathlib         workflow          9.59       6.60    0.689       6731       7273    1.081
mathlib-headers          workflow          9.34       7.16    0.767        895       1616    1.806
proofs-100               workflow          3.69       4.10    1.111       6781       7661    1.130

geometric mean per category:
  build        time   0.656  rss   2.182  (4 programs)
  compiled     time   0.834  rss   0.983  (22 programs)
  compiler     time   0.530  rss   1.285  (1 program)
  elaboration  time   0.523  rss   1.160  (6 programs)
  incremental  time   0.509  rss   1.562  (9 programs)
  kernel       time   0.168  rss   1.633  (3 programs)
  mathlib      time   0.693  rss   1.165  (2 programs)
  programs     time   0.913  rss   1.110  (1 program)
  prover       time   0.491  rss   1.206  (2 programs)
  runtime      time   0.298  rss   0.723  (3 programs)
  search       time   0.478  rss   1.234  (2 programs)
  tactics      time   0.479  rss   1.236  (4 programs)
  workflow     time   0.795  rss   1.291  (8 programs)

geometric mean ratio over 67 programs: time 0.604, peak RSS 1.205
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.636, peak RSS 1.224

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base      +8 MiB  other    +138 MiB   settled: base      -4 MiB  other    +138 MiB
  lsp-soak                 base     +15 MiB  other    +110 MiB   settled: base     +10 MiB  other    +110 MiB
  mathlib-edit-field-lsp   base     +12 MiB  other     +45 MiB   settled: base      +4 MiB  other     +45 MiB
  mathlib-edit-matrix-lsp  base     +31 MiB  other    +143 MiB   settled: base     +31 MiB  other    +143 MiB
  mathlib-edit-order-lsp   base     +10 MiB  other     +89 MiB   settled: base      -7 MiB  other     +89 MiB
```

`v4.36.0.json` and `slean-1.14.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
