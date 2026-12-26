# v4.36.0-slean.1.21.0 against stock Lean v4.36.0

**Across 67 benchmarks, slean v4.36.0-slean.1.21.0 is 1.73 times as fast as Lean v4.36.0 (time 0.577, geometric mean). The sum of all of them is 241.3 s against 522.7 s, 2.17 times as fast. 6 of the 67 are slower than stock, by up to 15%. The largest process uses 1.28 times stock's memory.** Processor time is 812 s against 1,431 s.

One run of each benchmark on each side.

On the everyday compilation subset (62 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 1.66 times as fast (0.602) and uses 1.26 times stock's memory.

## Slower than stock

| Benchmark | Stock, s | slean, s | |
|---|--:|--:|--:|
| `proofs-100` | 3.20 | 3.68 | +15% |
| `cb-rbmap-checkpoint` | 2.00 | 2.19 | +9% |
| `import-mathlib` | 2.86 | 3.09 | +8% |
| `cb-const-fold` | 1.26 | 1.34 | +7% |
| `cb-select` | 0.21 | 0.22 | +6% |
| `import-mathlib-first` | 2.70 | 2.85 | +6% |

- **`import-mathlib`, `import-mathlib-first`, `proofs-100`:** Mathlib's `.olean` files, the same for both sides, are read here with `SLEAN_CDN=0`. Every run starts from an empty home, so slean checks each of the files, which it does once on a user's machine and remembers. The package that slean's `lake exe cache get` installs isn't measured.
- **`cb-…`:** programs that each side compiles. All 22 together take 29.3 s against 35.9 s (0.79 by geometric mean).

## Memory

55 of the 67 use more memory than with stock. The largest ratios where stock uses 100 MiB or more: `lake-parallel` 6.6 times (2,188 MiB against 332), `kernel-check` 2.7 times (2,714 MiB against 1,022), `tactic-tree` 2.3 times (1,231 MiB against 532), `lsp-soak` 2.2 times (1,251 MiB against 556). With 1.20.0 the geometric mean was 1.38 in the same rounds.

## Against 1.20.0

1.20.0's published archive ran in the same rounds, after 1.21.0: 256.3 s in all, so 1.21.0 takes 6% less, and 4% less by geometric mean. By 5% or more, in one run each:

- **Faster:** `big-proof` 12.46 → 2.12 s; `lake-mathlib-edit` 3.87 → 2.94 s; `cli-proof-edit` 4.97 → 3.96 s; `import-lean` 0.36 → 0.30 s; `import-lean-first` 0.37 → 0.31 s; `proofs-100` 4.08 → 3.68 s; `mathlib-headers` 7.41 → 6.75 s; `codegen` 10.60 → 9.76 s; `repl-mathlib` 9.68 → 8.92 s; `import-mathlib` 3.34 → 3.09 s; `mathlib-edit-order-lsp` 2.64 → 2.45 s; `kernel-reduce` 3.95 → 3.66 s; `cb-const-fold` 1.44 → 1.34 s; `lsp-open-mathlib` 5.58 → 5.19 s; `simp` 4.54 → 4.23 s.
- **Slower:** `mathlib-edit-field-cli` 2.70 → 3.18 s; `structures` 3.89 → 4.47 s; `library-search` 9.10 → 10.08 s; `tactic-tree` 2.39 → 2.59 s; `mathlib-edit-order-cli` 4.91 → 5.31 s; `cb-phashmap` 0.78 → 0.83 s; `cb-binarytrees` 0.65 → 0.69 s; `dsp-portfolio` 0.89 → 0.95 s.

Eleven, among them all ten that took 3% longer than with 1.20.0 or more in that one run, ran five times each by turns afterwards. The fastest of the five, then the median:

| Benchmark | 1.20.0, s | 1.21.0, s | | median, 1.20.0 | 1.21.0 |
|---|--:|--:|--:|--:|--:|
| `lake-incremental` | 0.40 | 0.45 | +12% | 0.42 | 0.46 |
| `mathlib-edit-order-cli` | 4.03 | 4.30 | +7% | 4.22 | 4.37 |
| `dsp-portfolio` | 0.69 | 0.73 | +6% | 0.72 | 0.75 |
| `mathlib-edit-field-cli` | 2.58 | 2.72 | +5% | 2.84 | 2.81 |
| `cb-binarytrees-st` | 3.29 | 3.41 | +4% | 3.32 | 3.44 |
| `cb-phashmap` | 0.79 | 0.81 | +3% | 0.82 | 0.84 |
| `tactic-tree` | 2.29 | 2.31 | +1% | 2.42 | 2.39 |
| `structures` | 4.48 | 4.41 | -2% | 4.58 | 4.64 |
| `lsp-proof-edit` | 4.23 | 4.15 | -2% | 4.51 | 4.27 |
| `cb-binarytrees` | 0.59 | 0.57 | -3% | 0.62 | 0.61 |
| `library-search` | 7.89 | 7.54 | -4% | 8.17 | 7.78 |

- **`lake-incremental`** is slower: a `lake build` after a small edit takes 25 to 30 ms longer than with 1.20.0. 1.21.0 makes the types and values of Lean's own library when they're first read. That costs this one, and it takes the processor time of an empty file from 0.84 s to 0.33.
- **`mathlib-edit-order-cli`, `mathlib-edit-field-cli`:** their six edits timed by hand, seven runs each by turns, take as long as with 1.20.0.
- **`dsp-portfolio`** varies by a quarter from run to run (0.72 to 0.96 s with the same archive).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, unpacked anew right before the round, so that no toolchain had lain on the disk longer than another.
  - slean: the archive `slean-4.36.0-slean.1.21.0-linux.tar.zst` as it's published (commit `7894f55328`, SHA-256 `8ffe6e96c943869ba5cd306596ae457d996fd62b97324c0cbab67fa7313a2ed6`), unpacked right before the round and used as is, with `SLEAN_CDN=0`: nothing comes from slean's package cache.
  - For the comparison: `slean-4.36.0-slean.1.20.0-linux.tar.zst` (commit `b581f9a8c9`, SHA-256 `240df00b93561d5027f47a70ff6024bc2a995cf5cc663fee4f60d97ccd02168c`).
- **Benchmarks.** All 68 but `cold-cache-restore`, which needs a network.
- **Machine.** A container on a shared host that other work used at the same time:
  - CPU: AMD EPYC 9D25, 160 processors in the container.
  - Memory: 314 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Load: 16.7 to 38.5 every five seconds (median 23.9, 277 samples, the benchmarks' own threads included). The same machine as for 1.20.0's page.
- **Network.** None. Both sides read the same files of Mathlib v4.36.0 and its dependencies: those of Mathlib's own cache, as stock Lean's `lake exe cache get` unpacks them, fetched before and copied to the machine. Stock Lean v4.36.0 compiled them, not slean. The sources of `repl-mathlib`'s program were copied the same way, and each side built it.
- **Method.** At every benchmark stock Lean runs first, then slean 1.21.0, then 1.20.0. A later run measures about 1.3% fewer cycles (`runner/src/run.rs`, `round_order`), and with one run nothing evens that out. Each side has a home directory of its own (`--fresh-home`), and what the benchmarks need is prepared before, untimed.

```sh
# December 26, 2026, 06:32 to 06:54 UTC
export SLEAN_CDN=0
lean-bench run --toolchain <stock v4.36.0> --label v4.36.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.21.0> --label slean-1.21.0 \
  --toolchain <unpacked slean-4.36.0-slean.1.20.0> --label slean-1.20.0 \
  --runs 1 --fresh-home --mathlib-cache never --mathlib-from <a prepared stock v4.36.0> \
  --exclude cold-cache-restore --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.21.0.json --json compare.json > compare.txt
```

## Results

```
base:  stock (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
other: slean-4.36.0-slean.1.21.0-linux (Lean (version 4.36.0, x86_64-unknown-linux-gnu, commit 611c117bfaf7b7ae1cfcf246ce6fba31e8f509e9, Release))
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat                  tactics          10.09       6.67    0.661        908       1340    1.476
bv-sat                   tactics          15.25      11.68    0.766        864       1337    1.547
grind                    tactics          23.37       8.61    0.369       1567       1520    0.970
simp                     tactics          15.34       4.23    0.276        785       1541    1.962
doomed-tc-search         elaboration       5.10       2.19    0.430        849       1360    1.601
generated-data-heavy     elaboration      20.92      15.29    0.731       1364       2144    1.572
parser-macro             elaboration      17.62       9.98    0.566       1182       1640    1.388
pretty-print             elaboration       4.60       3.15    0.685       1614       1665    1.032
recursion-match          elaboration      23.17      15.43    0.666       1907       2059    1.079
structures               elaboration      11.59       4.47    0.386        518       1164    2.249
big-proof                kernel           40.78       2.12    0.052       2565       2722    1.061
kernel-check             kernel           68.79       3.92    0.057       1022       2714    2.655
kernel-reduce            kernel           21.37       3.66    0.171        956       1508    1.577
codegen                  compiler         19.14       9.76    0.510        766       1443    1.885
interpreter              runtime          16.43       1.09    0.067       1737       1227    0.706
layout-structs           runtime           0.88       0.38    0.434         70         56    0.791
native-runtime           runtime           6.01       5.17    0.861        122        126    1.025
cb-binarytrees           compiled          0.82       0.69    0.840        132        136    1.027
cb-binarytrees-st        compiled          4.55       3.16    0.693        132        107    0.806
cb-channel               compiled          5.75       3.41    0.594         16         16    0.963
cb-const-fold            compiled          1.26       1.34    1.065       1137       1393    1.225
cb-deriv                 compiled          0.81       0.64    0.797        422        424    1.004
cb-hashmap               compiled          0.30       0.30    0.985         12         10    0.806
cb-ilean-roundtrip       compiled          1.75       1.26    0.723        513        498    0.972
cb-io-compute            compiled          3.62       3.34    0.923        280        200    0.712
cb-iterators             compiled          0.03       0.02    0.805         18         10    0.538
cb-liasolver             compiled          0.31       0.27    0.872         67         80    1.203
cb-nat-repr              compiled          2.15       1.88    0.874          6          8    1.349
cb-parser                compiled          4.11       3.63    0.883         75         78    1.041
cb-phashmap              compiled          0.84       0.83    0.986         71         81    1.143
cb-qsort                 compiled          2.10       1.95    0.928          8          8    1.024
cb-rbmap                 compiled          0.65       0.38    0.592         82         86    1.039
cb-rbmap-checkpoint      compiled          2.00       2.19    1.093       2295       2297    1.001
cb-rbmap-fbip            compiled          0.58       0.26    0.441         82         84    1.021
cb-rbmap-library         compiled          0.67       0.51    0.765        155        163    1.053
cb-select                compiled          0.21       0.22    1.062         10         18    1.728
cb-sigma-iterator        compiled          0.10       0.03    0.283          6          8    1.355
cb-treemap               compiled          1.77       1.74    0.981         16         14    0.884
cb-unionfind             compiled          1.49       1.27    0.856        100        103    1.024
prog-cedar-authorize     programs          3.94       3.32    0.844         65         75    1.154
lake-incremental         build             0.61       0.41    0.660        305        359    1.178
lake-parallel            build             1.54       1.12    0.725        332       2188    6.585
lakefile-lean-custom     build             2.19       1.41    0.643        860       1607    1.869
precompile-tactics       build             4.92       2.17    0.441       1594       3288    2.063
cli-proof-edit           incremental      10.51       3.96    0.376        567        503    0.887
lsp-proof-edit           incremental       8.93       4.08    0.456        604       1334    2.210
lsp-soak                 incremental      12.63       7.06    0.559        556       1251    2.250
mathlib-edit-field-cli   incremental       4.31       3.18    0.739        738       1088    1.473
mathlib-edit-field-lsp   incremental       2.44       0.76    0.312        840       1134    1.351
mathlib-edit-matrix-cli  incremental      14.38       8.01    0.557       1086       1438    1.324
mathlib-edit-matrix-lsp  incremental       8.78       5.36    0.610       1118       1542    1.379
mathlib-edit-order-cli   incremental       5.64       5.31    0.941        658        967    1.471
mathlib-edit-order-lsp   incremental       3.04       2.45    0.805        846       1192    1.409
dsp-portfolio            search            1.05       0.95    0.902        506       1138    2.247
tactic-tree              search            9.11       2.59    0.285        532       1231    2.312
repl-mathlib             prover           14.48       8.92    0.616       6738       7928    1.177
repl-multi-client        prover            1.34       0.62    0.460       1872       4182    2.233
library-search           mathlib          14.02      10.08    0.719       9701      11843    1.221
startup-tactics          mathlib           9.77       7.36    0.753       8755       9949    1.136
import-lean              workflow          0.64       0.30    0.459       1548       1657    1.070
import-lean-first        workflow          0.63       0.31    0.487       1547       1667    1.077
import-mathlib           workflow          2.86       3.09    1.082       6673       7245    1.086
import-mathlib-first     workflow          2.70       2.85    1.056       6680       7311    1.094
lake-mathlib-edit        workflow          6.17       2.94    0.476       1598       1981    1.240
lsp-open-mathlib         workflow          8.75       5.19    0.594       6697       6565    0.980
mathlib-headers          workflow          7.82       6.75    0.863        882       1431    1.622
proofs-100               workflow          3.20       3.68    1.150       6750       7250    1.074

geometric mean per category:
  build        time   0.607  rss   2.338  (4 programs)
  compiled     time   0.788  rss   1.015  (22 programs)
  compiler     time   0.510  rss   1.885  (1 program)
  elaboration  time   0.561  rss   1.436  (6 programs)
  incremental  time   0.563  rss   1.476  (9 programs)
  kernel       time   0.080  rss   1.644  (3 programs)
  mathlib      time   0.736  rss   1.178  (2 programs)
  programs     time   0.844  rss   1.154  (1 program)
  prover       time   0.532  rss   1.621  (2 programs)
  runtime      time   0.292  rss   0.831  (3 programs)
  search       time   0.507  rss   2.279  (2 programs)
  tactics      time   0.476  rss   1.444  (4 programs)
  workflow     time   0.719  rss   1.142  (8 programs)

geometric mean ratio over 67 programs: time 0.577, peak RSS 1.281
everyday compilation geometric mean over 62 benchmarks (all but interpreter and the search/prover harnesses): time 0.602, peak RSS 1.260

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit           base     +12 MiB  other    +159 MiB   settled: base      -2 MiB  other    +159 MiB
  lsp-soak                 base     +19 MiB  other    +135 MiB   settled: base     +10 MiB  other    +135 MiB
  mathlib-edit-field-lsp   base     +16 MiB  other     +46 MiB   settled: base      +2 MiB  other     +46 MiB
  mathlib-edit-matrix-lsp  base     +28 MiB  other    +152 MiB   settled: base     +12 MiB  other    +152 MiB
  mathlib-edit-order-lsp   base     +23 MiB  other    +102 MiB   settled: base      -1 MiB  other    +102 MiB
```

`v4.36.0.json` and `slean-1.21.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
