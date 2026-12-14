# v4.36.0-slean.1.3.1 against stock Lean v4.36.0

**slean v4.36.0-slean.1.3.1 runs the 29 benchmarks 2.36x faster than Lean v4.36.0 by their
geometric mean (time 0.423), with 2% more peak memory (1.020).** On the everyday compilation
geometric mean (every benchmark but `interpreter` and the `search` and `prover` categories, 25
benchmarks), it is 2.12x faster (0.472) with 9% more memory (1.088).

## What was measured

- **Toolchains.** Stock: `leanprover/lean4:v4.36.0`, installed by elan. slean: the Linux release
  archive `slean-4.36.0-slean.1.3.1-linux.tar.zst` (SHA-256
  `dcf8725efb18474eac08824d3214e551b13629633bd4999274060ee89d619c24`, commit `a6f7d6251`), as
  verified for release, unpacked and used as is: no environment variable is set for any
  benchmark. Its region cache was filled by a first `lean` run before the measurements, as the
  installer `slean-install-linux` does at install (an elan install pays it once, about 6 s, on its
  first `lean` run).
- **Machine G.** AMD EPYC (Genoa) virtual machine, 40 cores, one thread per core, 98 GiB, CentOS
  Stream 9, Linux 6.16. Nothing else ran on it during the measurements (load 4 to 7, from system
  services).
- **Method.** 3 runs of each benchmark per toolchain, alternating between the toolchains (in
  reverse order on even runs); each row is the best run. The Mathlib benchmarks run on the
  Mathlib v4.36.0 that stock Lean's `lake exe cache get` downloaded (the same `.olean` files for
  both toolchains, which share Lean's githash). `cold-cache-restore` downloads both caches over
  the suite's loopback HTTP server at 100 Mbit/s with 30 ms per request: stock Lean Mathlib's
  `.ltar` archives (9,117 requests, 439 MiB), slean the published CDN channel `v4.36.0-f6.4`
  (3 requests, 324 MiB; served from a copy whose `index.json` is identical to the published one).

```sh
# December 14, 2026, lean-bench f5edbf1
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <unpacked slean-4.36.0-slean.1.3.1> \
  --label v4.36.0 --label slean-1.3.1 --mathlib-from leanprover/lean4:v4.36.0 --runs 3 --out-dir run
LEAN_BENCH_SLEAN_CDN=<copy of the v4.36.0-f6.4 channel> lean-bench run --toolchain ... --filter cold-cache-restore --runs 3 --out-dir restore
lean-bench merge --replace --out v4.36.0.json run/v4.36.0.json restore/v4.36.0.json   # and the same for slean-1.3.1
lean-bench compare v4.36.0.json slean-1.3.1.json --json compare.json > compare.txt
```

The first command's own `cold-cache-restore` row downloaded from the published servers instead,
not throttled; the second command measured it again over the throttled loopback server as
`bench.toml` defines it, and that row replaced it.

## Results

```
benchmark             category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat               tactics          10.71       6.14    0.574        906        523    0.577
bv-sat                tactics          15.78      11.00    0.697        876        554    0.633
grind                 tactics          24.31      13.10    0.539       1583       1357    0.857
simp                  tactics          16.02       6.84    0.427        796        563    0.707
doomed-tc-search      elaboration       7.07       2.34    0.332        816        966    1.183
generated-data-heavy  elaboration      22.53      14.58    0.647       1371       2020    1.473
parser-macro          elaboration      18.86       9.99    0.530       1188        931    0.784
pretty-print          elaboration       5.20       2.94    0.566       1623        759    0.468
recursion-match       elaboration      24.76      12.00    0.485       1934       1600    0.827
structures            elaboration      12.21       5.77    0.472        530        382    0.720
big-proof             kernel           42.29       2.48    0.059       2572       2640    1.027
kernel-check          kernel           70.59       3.04    0.043       1068       3849    3.605
kernel-reduce         kernel           21.07      11.89    0.564        957        726    0.758
codegen               compiler         16.45       8.74    0.531        771        571    0.740
interpreter           runtime          16.88       1.24    0.074       1746        758    0.434
native-runtime        runtime           6.23       6.21    0.997        125        125    1.000
lake-incremental      build             0.83       0.38    0.460        312        502    1.612
lake-parallel         build             2.15       1.86    0.867        342       1089    3.180
lakefile-lean-custom  build             3.22       2.82    0.876        867        917    1.057
precompile-tactics    build             6.60       2.01    0.305       1618       1154    0.713
cli-proof-edit        incremental      11.41       6.88    0.604        577       2783    4.825
lsp-proof-edit        incremental       9.63       3.93    0.408        624        658    1.055
lsp-soak              incremental      13.70       8.10    0.591        571        521    0.913
dsp-portfolio         search            1.48       0.37    0.250        520        444    0.854
tactic-tree           search            9.57       1.32    0.138        549        450    0.820
repl-multi-client     prover            1.33       1.07    0.804       1941       1368    0.705
library-search        mathlib          16.12       9.48    0.588       9587       9647    1.006
startup-tactics       mathlib          10.80       7.11    0.658       8697       9030    1.038
cold-cache-restore    setup            67.19      77.14    1.148       2786       6944    2.493

geometric mean per category:
  build        time   0.571  rss   1.402  (4 programs)
  compiler     time   0.531  rss   0.740  (1 program)
  elaboration  time   0.495  rss   0.851  (6 programs)
  incremental  time   0.526  rss   1.669  (3 programs)
  kernel       time   0.112  rss   1.411  (3 programs)
  mathlib      time   0.622  rss   1.022  (2 programs)
  prover       time   0.804  rss   0.705  (1 program)
  runtime      time   0.271  rss   0.659  (2 programs)
  search       time   0.186  rss   0.837  (2 programs)
  setup        time   1.148  rss   2.493  (1 program)
  tactics      time   0.551  rss   0.686  (4 programs)

geometric mean ratio over 29 programs: time 0.423, peak RSS 1.020
everyday compilation geometric mean over 25 benchmarks (all but interpreter and the search/prover harnesses): time 0.472, peak RSS 1.088

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit        base     +15 MiB  other    +152 MiB   settled: base      +4 MiB  other    +135 MiB
  lsp-soak              base     +28 MiB  other    +140 MiB   settled: base     +17 MiB  other    +120 MiB
```

Every benchmark is faster on slean but two: `cold-cache-restore` (1.148x) and
`native-runtime` (0.997x: both toolchains build the same executable, byte for byte).

Peak memory is above stock on 12 benchmarks:

- `cli-proof-edit` (4.8x) and `kernel-check` (3.6x);
- `lake-parallel` (3.2x), `lake-incremental` (1.6x) and `lakefile-lean-custom` (1.06x);
- `cold-cache-restore` (2.5x), `generated-data-heavy` (1.5x), `doomed-tc-search` (1.2x) and
  `big-proof` (1.03x);
- `lsp-proof-edit` (1.06x), whose file worker also keeps about 135 MiB more than stock's after
  the edits, and the Mathlib benchmarks (1.01x and 1.04x).

`v4.36.0.json` and `slean-1.3.1.json` hold every run; `compare.txt` and `compare.json` are
`lean-bench compare`'s output.
