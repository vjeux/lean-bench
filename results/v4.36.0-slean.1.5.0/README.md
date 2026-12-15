# v4.36.0-slean.1.5.0 against stock Lean v4.36.0

**Across the 29 benchmarks, slean v4.36.0-slean.1.5.0 is 2.72x faster than Lean v4.36.0 (time 0.367, geometric mean) and uses 21% less peak memory (0.787).** On the everyday compilation subset (25 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 2.49x faster (0.402) and uses 19% less memory (0.810).

Five rows come out above 1.00x: one on time (`cold-cache-restore` 1.042) and four on peak memory (below).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, installed by elan.
  - slean: the Linux release archive `slean-4.36.0-slean.1.5.0-linux.tar.zst` (SHA-256 `c2204c5f3e3025a48f21895fc3c43a50cb5e1849c337a07bee52bf2057f8cca9`, commit `39aa86055`, PGO build), as verified for release. It was unpacked and used as is, with no environment variable set for any benchmark.
  - slean's region cache was filled by a first `lean` run before the measurements (5.6 s), as the installer `slean-install-linux` does at install. An elan install pays this cost once, on its first `lean` run.
- **Machine H'.** A fresh container of the same kind as `v4.36.0-slean.1.4.0`'s Machine H, on another shared, multi-tenant host:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket, of which the container may use 174.
  - Memory: the host has 251 GiB; the container has a soft limit of 100 GiB.
  - OS: CentOS Stream 10, Linux 6.16.1.
  - Not quiet:
    - Other tenants kept the 1-minute load at 7 to 15 before the start.
    - Load during the run, sampled every minute with `sar -q` (40 samples, including the benchmarks' own threads): 7.4 to 27.8 (at most 16% of the threads), median 12.5.
  - Not pinned: the container ignores CPU affinity (`sched_setaffinity` is accepted and does nothing).
  - Ratios compare across the two releases; seconds do not. Stock Lean's sum of best wall times was 487.8 s here and 589.4 s on 1.4.0's host.
- **Network.** The container has no route to the public internet.
  - Stock Lake's Reservoir lookup in `cold-cache-restore` would hang there, so public HTTPS was pointed at a closed loopback port (`https_proxy=http://127.0.0.1:1`): the lookup fails at once, for both toolchains.
  - The suite's restore server is plain HTTP on loopback and is unaffected.
- **Method.**
  - 3 runs of each benchmark per toolchain, alternating between the toolchains (in reverse order on even runs). Each row is the best run.
  - The Mathlib benchmarks run on the Mathlib v4.36.0 that stock Lean's `lake exe cache get` downloaded, the same `.olean` files for both toolchains. slean's project took stock's prepared packages and their manifest (`--mathlib-from`).
  - `cold-cache-restore` ran in the same run, through the suite's loopback HTTP server at 100 Mbit/s with 30 ms per request, for both toolchains (`LEAN_BENCH_SLEAN_CDN` set, `LEAN_BENCH_RESTORE_LIVE` unset):
    - stock Lean: Mathlib's `.ltar` archives, 9,117 requests, 439 MiB;
    - slean: the CDN channel `v4.36.0-f7.5`, 3 requests, 330 MiB, served from a mirror whose `index.json`, `.slean` object and `.lake.tar.zst` match the published assets' SHA-256 digests.
  - 1.5.0 uses the same channel as 1.4.0 because its core store, which the channel's objects install over, is byte for byte 1.4.0's (SHA-256 `d64670faacc017547c7dbb8bcc8b67f1137aa0a7d2b5561d24cfb7f3c058ee8c`).

```sh
# December 15, 2026 (UTC), lean-bench 8167d9a
https_proxy=http://127.0.0.1:1 HTTPS_PROXY=http://127.0.0.1:1 \
LEAN_BENCH_SLEAN_CDN=<copy of the v4.36.0-f7.5 channel> \
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <unpacked slean-4.36.0-slean.1.5.0> \
  --label v4.36.0 --label slean-1.5.0 --mathlib-from leanprover/lean4:v4.36.0 --runs 3 --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.5.0.json --json compare.json > compare.txt
```

## Results

```
benchmark             category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat               tactics          10.76       6.37    0.593        908        464    0.511
bv-sat                tactics          15.83      11.52    0.728        875        497    0.568
grind                 tactics          26.68       8.39    0.314       1568        618    0.394
simp                  tactics          17.28       6.95    0.403        793        505    0.637
doomed-tc-search      elaboration       5.60       2.12    0.379        851        530    0.623
generated-data-heavy  elaboration      24.20      15.00    0.620       1369       1278    0.934
parser-macro          elaboration      23.31      10.54    0.452       1185        837    0.706
pretty-print          elaboration       5.44       3.08    0.567       1616        749    0.463
recursion-match       elaboration      25.89      13.14    0.508       1926       1207    0.627
structures            elaboration      14.15       5.52    0.390        524        348    0.664
big-proof             kernel           42.51       2.66    0.063       2561       1716    0.670
kernel-check          kernel           73.72       2.74    0.037       1050       4289    4.086
kernel-reduce         kernel           23.30       1.98    0.085        959        407    0.424
codegen               compiler         18.59      10.27    0.553        764        555    0.726
interpreter           runtime          19.00       1.22    0.064       1745        492    0.282
native-runtime        runtime           7.56       6.67    0.883        125        123    0.990
lake-incremental      build             0.61       0.39    0.643        305        398    1.306
lake-parallel         build             1.64       1.25    0.762        308        687    2.228
lakefile-lean-custom  build             2.45       1.70    0.696        863        926    1.073
precompile-tactics    build             5.26       1.66    0.316       1594       1072    0.672
cli-proof-edit        incremental      11.27       3.80    0.337        564        393    0.697
lsp-proof-edit        incremental       9.55       3.96    0.415        613        528    0.861
lsp-soak              incremental      13.16       7.80    0.593        562        544    0.969
dsp-portfolio         search            0.94       0.27    0.287        519        454    0.874
tactic-tree           search            9.36       1.12    0.120        543        492    0.906
repl-multi-client     prover            1.28       1.12    0.877       1914       1614    0.843
library-search        mathlib          13.50       6.06    0.449       9744       9307    0.955
startup-tactics       mathlib           9.04       4.34    0.480       8802       8361    0.950
cold-cache-restore    setup            55.97      58.32    1.042       2776       2697    0.971

geometric mean per category:
  build        time   0.573  rss   1.204  (4 programs)
  compiler     time   0.553  rss   0.726  (1 program)
  elaboration  time   0.478  rss   0.655  (6 programs)
  incremental  time   0.436  rss   0.835  (3 programs)
  kernel       time   0.058  rss   1.051  (3 programs)
  mathlib      time   0.464  rss   0.953  (2 programs)
  prover       time   0.877  rss   0.843  (1 program)
  runtime      time   0.238  rss   0.528  (2 programs)
  search       time   0.186  rss   0.890  (2 programs)
  setup        time   1.042  rss   0.971  (1 program)
  tactics      time   0.483  rss   0.520  (4 programs)

geometric mean ratio over 29 programs: time 0.367, peak RSS 0.787
everyday compilation geometric mean over 25 benchmarks (all but interpreter and the search/prover harnesses): time 0.402, peak RSS 0.810

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit        base     +14 MiB  other     +92 MiB   settled: base      +5 MiB  other     +83 MiB
  lsp-soak              base     +24 MiB  other    +110 MiB   settled: base     +18 MiB  other     +82 MiB
```

Every benchmark is faster on slean except `cold-cache-restore` (1.042x). Every slean run (58.32 to 59.81 s) is slower than every stock run (55.97 to 56.52 s), by less than in 1.4.0 (1.057x).

`native-runtime` is now faster on slean (0.883x, against 1.050x in 1.4.0). Both releases link the executable against slean's own runtime.

Peak memory is above stock on 4 benchmarks:

- `kernel-check` (4.1x: 4,289 MiB against 1,050). It checks in parallel, with 41.5 s of CPU in 2.74 s of wall time (see below).
- `lake-parallel` (2.2x: 687 MiB against 308) and `lake-incremental` (1.3x: 398 against 305; 2.2x in 1.4.0).
- `lakefile-lean-custom` (1.07x).

The Mathlib benchmarks and `lsp-soak` are now below stock's peak (0.95x, 0.95x and 0.97x). After the edits, `lsp-proof-edit`'s and `lsp-soak`'s file workers keep 78 and 64 MiB more than stock's (settled growth).

`v4.36.0.json` and `slean-1.5.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.

## kernel-check's memory

`kernel-check` runs `leanchecker --fresh Mathlib.Logic.Relation`.

How the two checkers work:

- **slean** (`SLEAN_LOG=leanchecker`): its fast kernel first reads and decodes every constant of the import closure, 141,691 constants from 1,434 modules. It then checks the 136,172 declarations in parallel.
- **Stock Lean**: checks the declarations on one thread, from the `.olean` files mapped into memory.

To see what the memory is for, the same machine re-ran slean's `kernel-check` after the suite, varying only the number of threads that read and decode the modules (`RAYON_NUM_THREADS`), best of 2 runs:

| decode threads | wall | peak RSS | decode | check |
|---|--:|--:|--:|--:|
| 174 (default) | 2.77 s | 4,453 MiB | 0.68 s | 0.46 s |
| 40 | 2.76 s | 3,973 MiB | 0.69 s | 0.45 s |
| 8 | 3.05 s | 3,735 MiB | 1.01 s | 0.47 s |
| 1 | 6.45 s | 3,678 MiB | 4.02 s | 0.83 s |

The decoded environment plus the checking takes about 3.7 GB even with a single decode thread. Decoding on all 174 threads adds about 0.8 GB.

The check phase ran on 174 threads in every run, because its thread count follows the CPUs the process may use, which this container does not let a process lower. These runs therefore do not separate the decoded environment's share from the check workers'.

The release's core store is not the cause, and neither is the container. On another machine (192 threads, same Mathlib project, `/usr/bin/time -v`), with and without `--fresh`:

| toolchain | `--fresh` | wall | peak RSS |
|---|---|--:|--:|
| 1.5.0 release (core store) | yes | 2.66 s | 3,651 MiB |
| 1.5.0 release | no | 2.10 s | 1,237 MiB |
| development build, no core store | yes | 2.97 s | 3,722 MiB |
| development build, no core store | no | 2.37 s | 1,395 MiB |
| stock v4.36.0 | yes | 74.8 s | 1,064 MiB |
| stock v4.36.0 | no | 2.50 s | 911 MiB |

What the table shows:

- **`--fresh` is what costs memory.** It replays every declaration of the closure, and slean decodes the whole closure for that: about 2.4 GB more than without it.
- **Without `--fresh`,** slean decodes only the target module's constants.

`kernel-check-threads/` holds the four runs (`lean-bench run --toolchain '<slean>@RAYON_NUM_THREADS=<n>@SLEAN_LOG=leanchecker=<file>' --filter kernel-check --runs 2`).
