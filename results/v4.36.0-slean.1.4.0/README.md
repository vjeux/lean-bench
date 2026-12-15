# v4.36.0-slean.1.4.0 against stock Lean v4.36.0

**Across the 29 benchmarks, slean v4.36.0-slean.1.4.0 is 2.70x faster than Lean v4.36.0 (time 0.371, geometric mean) and uses 20% less peak memory (0.800).** On the everyday compilation subset (25 benchmarks: all but `interpreter` and the `search` and `prover` categories), it is 2.44x faster (0.409) and uses 17% less memory (0.828).

Nine rows come out above 1.00x: two on time (`cold-cache-restore` 1.057, `native-runtime` 1.050) and seven on peak memory (below).

## What was measured

- **Toolchains.**
  - Stock: `leanprover/lean4:v4.36.0`, installed by elan.
  - slean: the Linux release archive `slean-4.36.0-slean.1.4.0-linux.tar.zst` (SHA-256 `44b5eee817f7ef8a3ebb0925f5399ec7ae57c112b26b3af67bf71d95285bb3ac`, commit `856a879e7`, PGO build), as verified for release. It was unpacked and used as is, with no environment variable set for any benchmark.
  - slean's region cache was filled by a first `lean` run before the measurements (6.3 s), as the installer `slean-install-linux` does at install. An elan install pays this cost once, on its first `lean` run.
- **Machine H.** A container on a shared, multi-tenant host:
  - CPU: AMD EPYC 9D64, 88 cores / 176 threads, one socket.
  - Memory: the host has 251 GiB; the container has a soft limit of 100 GiB.
  - OS: CentOS Stream 10, Linux 7.1.3.
  - Not quiet:
    - Other tenants kept the 1-minute load at 6 to 16 (3.5% to 9% of the threads) before the start.
    - Load during the run, sampled every minute with `sar -q` (46 samples, including the benchmarks' own threads): 3.8 to 59.8, median 14. The peak came at the end, while `library-search` and `startup-tactics`, the suite's most parallel benchmarks, ran.
  - Not pinned: the container ignores CPU affinity (`sched_setaffinity` is accepted and does nothing), so processes float over all 176 threads.
  - Not the same machine as `v4.36.0-slean.1.3.1`'s (Machine G, 40 cores): compare ratios across the two, not seconds.
- **Network.** The container has no route to the public internet.
  - Stock Lake's Reservoir lookup in `cold-cache-restore` hung there, because its project requires Mathlib by scope. So public HTTPS was pointed at a closed loopback port (`https_proxy=http://127.0.0.1:1`): the lookup fails at once, for both toolchains, and the restore goes on.
  - On a machine with internet access, the lookup answers in under a second.
  - The suite's restore server is plain HTTP on loopback and is unaffected.
- **Method.**
  - 3 runs of each benchmark per toolchain, alternating between the toolchains (in reverse order on even runs). Each row is the best run.
  - The Mathlib benchmarks run on the Mathlib v4.36.0 that stock Lean's `lake exe cache get` downloaded: the same `.olean` files for both toolchains, which share Lean's githash. slean's project took stock's prepared packages and their `lake-manifest.json` (`--mathlib-from`, lean-bench `164db6f`).
  - `cold-cache-restore` ran in the same run, through the suite's loopback HTTP server at 100 Mbit/s with 30 ms per request, for both toolchains (`LEAN_BENCH_SLEAN_CDN` set, `LEAN_BENCH_RESTORE_LIVE` unset):
    - stock Lean: Mathlib's `.ltar` archives, 9,117 requests, 439 MiB;
    - slean: the CDN channel `v4.36.0-f7.5`, 3 requests, 330 MiB, served from a mirror whose `index.json`, `.slean` object and `.lake.tar.zst` match the published assets' SHA-256 digests.

```sh
# December 15, 2026 (UTC), lean-bench 164db6f
https_proxy=http://127.0.0.1:1 HTTPS_PROXY=http://127.0.0.1:1 \
LEAN_BENCH_SLEAN_CDN=<copy of the v4.36.0-f7.5 channel> \
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <unpacked slean-4.36.0-slean.1.4.0> \
  --label v4.36.0 --label slean-1.4.0 --mathlib-from leanprover/lean4:v4.36.0 --runs 3 --out-dir run
lean-bench compare run/v4.36.0.json run/slean-1.4.0.json --json compare.json > compare.txt
```

## Results

```
benchmark             category        base s    other s   time x   base MiB  other MiB    rss x
bv-lrat               tactics          13.50       7.95    0.589        919        468    0.509
bv-sat                tactics          19.90      14.32    0.720        876        473    0.540
grind                 tactics          31.95      10.39    0.325       1571        622    0.396
simp                  tactics          20.97       8.38    0.400        793        490    0.618
doomed-tc-search      elaboration       6.68       2.82    0.423        884        523    0.592
generated-data-heavy  elaboration      30.68      18.35    0.598       1367       1280    0.936
parser-macro          elaboration      29.42      13.02    0.442       1187        834    0.702
pretty-print          elaboration       6.71       3.84    0.573       1620        753    0.465
recursion-match       elaboration      32.16      15.11    0.470       1915       1242    0.649
structures            elaboration      17.74       7.75    0.437        524        338    0.645
big-proof             kernel           53.89       3.37    0.062       2552       1700    0.666
kernel-check          kernel           91.06       3.25    0.036       1058       4453    4.209
kernel-reduce         kernel           26.19       2.43    0.093        961        408    0.425
codegen               compiler         21.60      12.06    0.558        768        546    0.712
interpreter           runtime          23.29       1.53    0.066       1747        491    0.281
native-runtime        runtime           9.34       9.81    1.050        123        122    0.994
lake-incremental      build             0.84       0.44    0.527        308        663    2.151
lake-parallel         build             1.95       1.35    0.694        336        718    2.137
lakefile-lean-custom  build             2.80       2.03    0.727        859        905    1.054
precompile-tactics    build             5.96       1.87    0.313       1606       1103    0.687
cli-proof-edit        incremental      14.10       4.73    0.335        566        384    0.678
lsp-proof-edit        incremental      11.88       4.80    0.404        612        558    0.913
lsp-soak              incremental      16.12       8.86    0.550        548        566    1.033
dsp-portfolio         search            1.22       0.31    0.251        524        477    0.910
tactic-tree           search           11.12       1.35    0.121        532        444    0.834
repl-multi-client     prover            1.52       1.29    0.849       1924       1566    0.814
library-search        mathlib          15.80       8.62    0.545       9754       9801    1.005
startup-tactics       mathlib          10.67       6.63    0.621       8806       9037    1.026
cold-cache-restore    setup            60.30      63.75    1.057       2779       2646    0.952

geometric mean per category:
  build        time   0.537  rss   1.350  (4 programs)
  compiler     time   0.558  rss   0.712  (1 program)
  elaboration  time   0.486  rss   0.650  (6 programs)
  incremental  time   0.421  rss   0.861  (3 programs)
  kernel       time   0.059  rss   1.060  (3 programs)
  mathlib      time   0.582  rss   1.015  (2 programs)
  prover       time   0.849  rss   0.814  (1 program)
  runtime      time   0.262  rss   0.528  (2 programs)
  search       time   0.175  rss   0.871  (2 programs)
  setup        time   1.057  rss   0.952  (1 program)
  tactics      time   0.484  rss   0.509  (4 programs)

geometric mean ratio over 29 programs: time 0.371, peak RSS 0.800
everyday compilation geometric mean over 25 benchmarks (all but interpreter and the search/prover harnesses): time 0.409, peak RSS 0.828

file worker RSS growth over the edits (end minus start, median run):
  lsp-proof-edit        base     +12 MiB  other     +96 MiB   settled: base      -1 MiB  other     +86 MiB
  lsp-soak              base     +17 MiB  other     +95 MiB   settled: base     +10 MiB  other     +74 MiB
```

Every benchmark is faster on slean except two:

- **`cold-cache-restore` (1.057x).** Every slean run (63.75 to 64.61 s) is slower than every stock run (60.30 to 60.55 s), though by less than in 1.3.1 (1.148x).
- **`native-runtime` (1.050x; runs 9.81 to 10.03 s against 9.34 to 9.96 s).**
  - From 1.4.0, slean links the executable against its own runtime (`slean_rt_static`, without gmp or libuv) instead of Lean's (`leanrt`). The two toolchains no longer build the same executable (5,531,392 against 5,477,136 bytes), so this row now compares the two runtimes on the same program, with identical output.
  - Four more alternating runs of the two executables after the suite gave the same order: 9.89 to 9.91 s against 9.56 to 9.61 s.
  - The container has no performance counters, so instruction counts were not measured.

Peak memory is above stock on 7 benchmarks:

- `kernel-check` (4.2x: 4,453 MiB against 1,058). It checks in parallel, with 44 s of CPU in 3.25 s of wall time; its peak was 3,849 MiB on Machine G's 40 threads.
- `lake-incremental` (2.2x) and `lake-parallel` (2.1x), both under 720 MiB, and `lakefile-lean-custom` (1.05x).
- `lsp-soak` (1.03x). Its file worker also keeps 64 MiB more than stock's after the edits (settled growth +74 against +10 MiB; 103 MiB more in 1.3.1). `lsp-proof-edit`'s keeps 87 MiB more (+86 against -1 MiB; 131 MiB more in 1.3.1), though its peak is below stock's.
- The Mathlib benchmarks (1.005x and 1.03x).

`v4.36.0.json` and `slean-1.4.0.json` hold every run; `compare.txt` and `compare.json` are `lean-bench compare`'s output.
