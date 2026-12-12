# slean against stock v4.36.0 (Dec 12 2026)

The first full v2 scorecard of [slean](https://github.com/vjeux/slean) (a Rust port of Lean
v4.36.0) against the official release, all 20 programs, both toolchains interleaved in one run,
three runs each, best run reported:

- [`v4.36.0.json`](v4.36.0.json): `leanprover/lean4:v4.36.0` (commit `611c117bfaf7`), the
  official release.
- [`slean-pgo-a7fcc7f50.json`](slean-pgo-a7fcc7f50.json): slean's profile-guided release build
  (`cargo xtask slean --pgo`, the toolchain its nightly builds; `slean-profile.txt` says
  `release`) of slean `main` at `a7fcc7f50`. Its `lean --version` and githash are v4.36.0's on
  purpose: it reads the release's `.olean` files, Mathlib's included. Not to be confused with
  slean's quicker `gate` builds, which are slower.
- [`v4.36.0-search-tree.json`](v4.36.0-search-tree.json) and
  [`slean-pgo-a7fcc7f50-search-tree.json`](slean-pgo-a7fcc7f50-search-tree.json): the two
  `search/` programs again with `LEAN_BENCH_SNAPSHOT_MODE=tree`. The main run uses the default,
  `holes`. Stock Lean advertises no snapshot RPC, so it runs the edits in both.
- [`slean-pgo-vs-v4.36.0.json`](slean-pgo-vs-v4.36.0.json) and
  [`slean-pgo-vs-v4.36.0-search-tree.json`](slean-pgo-vs-v4.36.0-search-tree.json): the
  comparisons below, as written by `lean-bench compare --json`.

Machine E: AMD EPYC (Genoa) KVM virtual machine, 30 vCPUs, 78 GiB, CentOS Stream 9, Linux
6.16, btrfs. It is a shared development machine, measured in a window agreed with its other
user, with no build or benchmark of theirs running.

A possible bias of about 1% in slean's favor on time: this run used the runner's old fixed
order, the stock toolchain first and slean second in every round. On these machines the second of
two back-to-back runs takes about 1.3% fewer cycles (an A/A test found it after this run), so
slean's times may be up to about 1% too low. The instruction counts and peak memory (RSS) are
unaffected. The runner now reverses the order on every other run. This scorecard will be run
again with it once slean's all-Rust build is ready.

```sh
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <slean-pgo-a7fcc7f50> \
  --label v4.36.0 --label slean-pgo-a7fcc7f50 --mathlib-from leanprover/lean4:v4.36.0 \
  --runs 3 --machine-id E --out-dir results/slean-2026-12-12
LEAN_BENCH_SNAPSHOT_MODE=tree lean-bench run <same toolchains> --filter search/ \
  --label v4.36.0-search-tree --label slean-pgo-a7fcc7f50-search-tree ...
lean-bench compare results/slean-2026-12-12/v4.36.0.json \
  results/slean-2026-12-12/slean-pgo-a7fcc7f50.json
```

```
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                   category        base s    other s   time x   base MiB  other MiB    rss x
core/simp                   tactics          15.99       9.15    0.572        791        650    0.822
core/grind                  tactics          25.12      18.12    0.721       1577       1428    0.905
core/bv-lrat                tactics          10.55       6.40    0.607        913        483    0.529
core/bv-sat                 tactics          15.50      10.75    0.694        872        517    0.593
core/parser-macro           elaboration      19.07      16.73    0.877       1188        941    0.792
core/recursion-match        elaboration      24.36      23.32    0.957       1934       1213    0.627
core/pretty-print           elaboration       4.92       6.02    1.224       1622        784    0.483
core/structures             elaboration      12.03       8.74    0.727        526        356    0.678
core/kernel-reduce          kernel           21.92      14.25    0.650        959        805    0.839
core/big-proof              kernel           43.13      30.80    0.714       2480       1661    0.670
core/codegen                compiler         15.22      13.84    0.909        772        715    0.925
core/interpreter            runtime          16.82       8.39    0.499       1740       1215    0.698
core/native-runtime         runtime           6.22       6.18    0.995        125        125    1.000
build/lake-parallel         build             1.96       2.42    1.234        335        426    1.272
build/lake-incremental      build             0.83       0.44    0.528        310        312    1.008
incremental/lsp-proof-edit  incremental       3.50       3.50    1.000        628        912    1.452
incremental/cli-proof-edit  incremental      11.61       7.67    0.660        575        422    0.734
search/dsp-portfolio        search            6.54       1.06    0.162        519        414    0.798
search/tactic-tree          search            9.36       2.41    0.257        546        467    0.855
mathlib/startup-tactics     mathlib          10.10      10.53    1.043       8614       7985    0.927

geometric mean per category:
  build        time   0.807  rss   1.133  (2 programs)
  compiler     time   0.909  rss   0.925  (1 program)
  elaboration  time   0.930  rss   0.635  (4 programs)
  incremental  time   0.812  rss   1.033  (2 programs)
  kernel       time   0.681  rss   0.750  (2 programs)
  mathlib      time   1.043  rss   0.927  (1 program)
  runtime      time   0.704  rss   0.836  (2 programs)
  search       time   0.204  rss   0.826  (2 programs)
  tactics      time   0.646  rss   0.695  (4 programs)

geometric mean ratio over 20 programs: time 0.684, peak RSS 0.801
```

With `LEAN_BENCH_SNAPSHOT_MODE=tree`:

```
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark             category     base s    other s   time x   base MiB  other MiB    rss x
search/dsp-portfolio  search         6.56       0.37    0.056        520        405    0.780
search/tactic-tree    search         9.18       0.51    0.056        545        428    0.785

geometric mean ratio over 2 programs: time 0.056, peak RSS 0.782
```

Over the 20 programs slean takes 0.684 of the release's time (1.46x faster) and 0.801 of its peak
memory. It is slower on three:

- `build/lake-parallel` (1.234): slean's import-image cache (spec 011). The ~20 `lean` processes
  that start together share one import key. The first leaves the cache's first-miss marker, and
  the other 19 each compact and write the same 26 MB image. That is
  `slean_olean::writer::Compactor::compact_root` at 13% of the CPU, plus 13% in kernel spin-lock
  contention. The image is never used, because the key changes with every cold build. With
  `SLEAN_IMAGES=0` the build takes 1.82 s against the release's 2.04 s (0.89).
- `core/pretty-print` (1.224, at 0.48 of the memory): the ported parenthesizer and formatter
  combinators run as boxed Rust closures (`Closure::monadic_with` and `call`, ~7%) with heavy object
  churn (`Obj::drop` and `lean_del_core_other` ~15%, `memmove` 4%), plus the delaborator's
  name-resolution checks (`contains_decl_or_reserved` 2%, string hashing 1.4%).
- `mathlib/startup-tactics` (1.043): the first `exact?`, which builds the `LazyDiscrTree` over all
  of Mathlib, takes 8.4 s against 6.0 s. slean uses half the CPU (29 s of user time against
  69 s) but runs about 4 cores wide where the release runs about 12. Its import is faster. Its
  first two runs here also paid 10,568 and 514 major page faults reading its import image of
  Mathlib (22.2 s and 16.7 s), which the best-of-3 leaves out.

`mathlib/startup-tactics` was fixed before this run (`b3618c8`): it failed on stock v4.36.0 too.
