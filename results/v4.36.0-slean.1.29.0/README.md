# v4.36.0-slean.1.29.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.29.0 is 2.12 times as fast as Lean v4.36.0 (time 0.471, geometric mean). The sum of all of them is 277.0 s against 705.6 s, 2.55 times as fast. 4 of the 67 are slower than stock, by up to 8%. The largest process uses 0.84 times stock's memory.** Processor time is 1,074 s against 2,038 s.

One run of each benchmark on each side, the three toolchains one after the other at every benchmark. A single run of one benchmark can be off by a tenth or more, and the one that comes later is quicker by a few percent, so go by the sums and means.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 2.00 times as fast (0.501) and uses 0.86 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `import-mathlib` | 2.96 | 3.20 | +8% |
| `cb-rbmap-checkpoint` | 2.46 | 2.58 | +5% |
| `proofs-100` | 3.58 | 3.61 | +1% |
| `cb-const-fold` | 1.67 | 1.68 | +0.1% |

- **`import-mathlib`**, **`proofs-100`**: Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 44.4 s against 65.7 s (0.72 by geometric mean).
- **Not in the suite, and slower than stock:** `lean` on a single small file. One theorem by `omega` takes 0.23 s against 0.17, by `simp` 0.19 against 0.17, by `grind` 0.26 against 0.18 (medians of nine, 8 threads). See below.

## Memory

20 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 3.6 times (1,224 MiB against 340), `kernel-check` 1.7 times (1,836 MiB against 1,064), `repl-mathlib` 1.2 times (8,240 MiB against 6,797). The smallest: `interpreter` 0.26 times (448 MiB against 1,740), `import-lean` 0.33 times (507 MiB against 1,553), `grind` 0.45 times (714 MiB against 1,578). With 1.28.0 the geometric mean was 1.21 beside it: Lean's own library is one packed file now, of which a process unpacks what it needs.

## Against 1.28.0

1.28.0's published archive ran beside it: 283.2 s in all, so 1.29.0 takes 2% less in sum, and 7% less by geometric mean. It takes 11% more processor time (1,074 s against 966 s), most of it in the system, and most of that in `lsp-open-mathlib`. By 5% or more, in this one run each:

- **Faster:** `mathlib-edit-matrix-lsp` 5.18 → 0.78 s; `lsp-proof-edit` 4.37 → 1.32 s; `tactic-tree` 2.74 → 0.89 s; `dsp-portfolio` 1.00 → 0.70 s; `repl-multi-client` 0.66 → 0.51 s; `kernel-reduce` 3.83 → 3.13 s; `precompile-tactics` 2.13 → 1.87 s; `mathlib-edit-order-lsp` 2.66 → 2.43 s; `import-mathlib-first` 3.16 → 2.91 s.
- **Slower:** `lake-incremental` 0.50 → 0.71 s; `cb-channel` 9.00 → 9.77 s; `simp` 5.57 → 5.98 s; `mathlib-headers` 6.86 → 7.36 s; `lakefile-lean-custom` 1.62 → 1.73 s; `mathlib-edit-field-cli` 3.23 → 3.43 s; `mathlib-edit-order-cli` 5.21 → 5.52 s; `cli-proof-edit` 5.27 → 5.55 s.

What was slower was run again by turns on a second machine of the same kind, five or seven times each (medians):

| Benchmark | Stock, s | 1.28.0, s | 1.29.0, s | against stock | against 1.28.0 |
|---|--:|--:|--:|--:|--:|
| `lake-incremental` | 0.61 | 0.42 | 0.61 | 0% | +44% |
| `import-mathlib` | 2.91 | 2.60 | 3.07 | +5% | +18% |
| `lakefile-lean-custom` | 2.33 | 1.40 | 1.52 | -35% | +8% |
| `cli-proof-edit` | 11.19 | 4.30 | 4.63 | -59% | +8% |
| `mathlib-headers` | 7.86 | 5.79 | 6.18 | -21% | +7% |
| `simp` | 17.05 | 4.68 | 4.97 | -71% | +6% |
| `mathlib-edit-order-cli` | 6.19 | 4.62 | 4.89 | -21% | +6% |
| `mathlib-edit-field-cli` | 4.58 | 2.76 | 2.89 | -37% | +5% |
| `proofs-100` | 3.28 | 2.97 | 3.04 | -7% | +2% |
| `cb-channel` | 7.52 | 3.48 | 3.56 | -53% | +2% |
| `cb-rbmap-checkpoint` | 2.23 | 2.41 | 2.34 | +5% | -3% |

- **Each `lean` that checks a small file by itself takes 0.02 to 0.08 s longer than with 1.28.0** with four threads or more: it makes what it needs of Lean's library when it's read. That's `lake-incremental`, and the `-cli` edits, each of them five fresh `lean`s. The next release is to be quicker there.
- **`cb-channel`** was chance.

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`.
  - slean: the archive `slean-4.36.0-slean.1.29.0-linux.tar.zst` as it's published (commit `1df6ca5bd8`, SHA-256 `e28102826cf22caf1e18ec2d353df401e9ace2675f24911bfe37475248faaa2a`), unpacked and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.28.0-linux.tar.zst` (commit `1e25ec0f24`, SHA-256 `50e51df7ae1e1d873e3101d03cf129a079f109c4790a25f0897fa43dd205ebf1`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D64 88-Core Processor, 176 processors.
  - Memory: 251 GiB.
  - OS: CentOS Stream 10 (Coughlan), Linux 7.1.3.
  - Other work on the host: 2 to 7 processors busy, every ten seconds (median 3, 165 samples); beside the repeated runs 8 to 20 (median 14). Compare the ratios with other pages', not the seconds.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies, compiled by stock Lean v4.36.0 and copied to the machine. The sources of `repl-mathlib`'s program were copied the same way, and each side built it. The C compiler is `gcc` 14.
- **Method.** At every benchmark the three toolchains run one after the other: stock, 1.29.0, 1.28.0. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# from 2026-12-30 14:56:09 UTC on
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.29.0> --label slean-1.29.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.28.0> --label slean-1.28.0 \
  --runs 1 --fresh-home --mathlib-cache never \
  --exclude cold-cache-restore --out-dir run
lean-bench compare v4.36.0.json slean-1.29.0.json --json compare.json --any-order > compare.txt
```

## Results

```
base:  leanprover/lean4:v4.36.0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.29.0-linux@SLEAN_CDN=0 (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
note: 67 of the programs ran without turns: read nothing into a few percent of time
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          13.37       8.04    0.601        915        574    0.627
bv-sat                   tactics          19.52      14.22    0.729        874        558    0.638
grind                    tactics          31.73      10.36    0.327       1578        714    0.452
simp                     tactics          20.60       5.98    0.290        791        703    0.889
doomed-tc-search         elaboration       6.95       2.97    0.428        856        620    0.725
generated-data-heavy     elaboration      29.94      18.76    0.626       1370       1319    0.963
parser-macro             elaboration      28.96      13.92    0.481       1183        879    0.743
pretty-print             elaboration       6.78       4.27    0.630       1623        814    0.502
recursion-match          elaboration      31.57      20.25    0.642       1927       1445    0.750
structures               elaboration      17.39       5.25    0.302        525        385    0.734
big-proof                kernel           53.09       2.37    0.045       2558       2570    1.005
kernel-check             kernel           91.01       1.78    0.020       1064       1836    1.725
kernel-reduce            kernel           25.88       3.13    0.121        960        586    0.610
codegen                  compiler         21.04       9.92    0.471        766        624    0.814
interpreter              runtime          22.98       1.37    0.060       1740        448    0.257
layout-structs           runtime           1.27       0.51    0.404         67         56    0.839
native-runtime           runtime           9.71       7.43    0.766        123        125    1.016
cb-binarytrees           compiled          1.24       1.22    0.980        131        137    1.046
cb-binarytrees-st        compiled          5.92       5.29    0.893        131        104    0.796
cb-channel               compiled         25.31       9.77    0.386         19         17    0.865
cb-const-fold            compiled          1.67       1.68    1.001       1136       1266    1.114
cb-deriv                 compiled          0.97       0.86    0.879        423        425    1.003
cb-hashmap               compiled          0.42       0.38    0.908         13          6    0.492
cb-ilean-roundtrip       compiled          2.50       1.60    0.641        505        481    0.952
cb-io-compute            compiled          4.15       3.61    0.871        279        196    0.703
cb-iterators             compiled          0.05       0.03    0.576         20          9    0.455
cb-liasolver             compiled          0.40       0.18    0.457         67         60    0.886
cb-nat-repr              compiled          3.39       2.91    0.859          7          6    0.901
cb-parser                compiled          5.55       4.82    0.868         74         64    0.874
cb-phashmap              compiled          1.12       1.04    0.926         73         63    0.859
cb-qsort                 compiled          2.53       2.24    0.885          7          5    0.700
cb-rbmap                 compiled          1.00       0.57    0.567         83         84    1.005
cb-rbmap-checkpoint      compiled          2.46       2.58    1.049       2296       2295    1.000
cb-rbmap-fbip            compiled          0.83       0.32    0.392         83         85    1.017
cb-rbmap-library         compiled          0.99       0.73    0.731        154        144    0.935
cb-select                compiled          0.32       0.32    0.994         10         18    1.818
cb-sigma-iterator        compiled          0.17       0.04    0.224          7          5    0.690
cb-treemap               compiled          2.39       2.37    0.992         17         12    0.702
cb-unionfind             compiled          2.30       1.89    0.820         99        100    1.012
prog-cedar-authorize     programs          6.52       5.73    0.879         64         59    0.920
lake-incremental         build             0.83       0.71    0.859        305        295    0.969
lake-parallel            build             2.15       1.12    0.520        340       1224    3.600
lakefile-lean-custom     build             2.91       1.73    0.595        865        925    1.069
precompile-tactics       build             6.45       1.87    0.290       1611       1862    1.156
cli-proof-edit           incremental      13.92       5.55    0.398        568        463    0.814
lsp-proof-edit           incremental      11.33       1.32    0.117        608        355    0.583
lsp-soak                 incremental      15.56       7.70    0.495        567        380    0.670
mathlib-edit-field-cli   incremental       5.46       3.43    0.628        744        783    1.054
mathlib-edit-field-lsp   incremental       3.69       0.68    0.185        849        673    0.793
mathlib-edit-matrix-cli  incremental      22.12      10.22    0.462       1097       1214    1.106
mathlib-edit-matrix-lsp  incremental      12.92       0.78    0.060       1147       1080    0.942
mathlib-edit-order-cli   incremental       6.82       5.52    0.808        677        767    1.133
mathlib-edit-order-lsp   incremental       3.85       2.43    0.631        841        807    0.959
dsp-portfolio            search            1.20       0.70    0.584        524        347    0.661
tactic-tree              search           10.97       0.89    0.081        534        362    0.677
repl-mathlib             prover           17.82       9.28    0.521       6797       8240    1.212
repl-multi-client        prover            1.52       0.51    0.332       1930       1186    0.615
library-search           mathlib          15.62       8.90    0.570       9745      10807    1.109
startup-tactics          mathlib          10.57       7.05    0.666       8800       9137    1.038
import-lean              workflow          0.78       0.28    0.363       1553        507    0.327
import-lean-first        workflow          0.68       0.28    0.412       1555        502    0.323
import-mathlib           workflow          2.96       3.20    1.082       6722       6456    0.960
import-mathlib-first     workflow          3.03       2.91    0.962       6723       6476    0.963
lake-mathlib-edit        workflow          6.76       2.99    0.443       1609       1396    0.867
lsp-open-mathlib         workflow          8.78       5.25    0.598       6743       6098    0.904
mathlib-headers          workflow          9.35       7.36    0.787        885        896    1.013
proofs-100               workflow          3.58       3.61    1.009       6800       6731    0.990

geometric mean per category:
  build        time   0.527  rss   1.441  (4 programs)
  compiled     time   0.721  rss   0.867  (22 programs)
  compiler     time   0.471  rss   0.814  (1 program)
  elaboration  time   0.500  rss   0.723  (6 programs)
  incremental  time   0.323  rss   0.875  (9 programs)
  kernel       time   0.047  rss   1.019  (3 programs)
  mathlib      time   0.616  rss   1.073  (2 programs)
  programs     time   0.879  rss   0.920  (1 program)
  prover       time   0.416  rss   0.863  (2 programs)
  runtime      time   0.264  rss   0.603  (3 programs)
  search       time   0.217  rss   0.669  (2 programs)
  tactics      time   0.451  rss   0.633  (4 programs)
  workflow     time   0.652  rss   0.726  (8 programs)

geometric mean ratio over 67 programs: time 0.471, peak RSS 0.837
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.501, peak RSS 0.858

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +20 MiB  other     +31 MiB   settled: base      +9 MiB  other     +31 MiB
  lsp-soak                 base     +25 MiB  other    +111 MiB   settled: base     +16 MiB  other    +111 MiB
  mathlib-edit-field-lsp   base     +22 MiB  other     +51 MiB   settled: base      +6 MiB  other     +51 MiB
  mathlib-edit-matrix-lsp  base     +33 MiB  other     +65 MiB   settled: base     +33 MiB  other     +65 MiB
  mathlib-edit-order-lsp   base     +18 MiB  other    +105 MiB   settled: base      -3 MiB  other    +105 MiB
```
