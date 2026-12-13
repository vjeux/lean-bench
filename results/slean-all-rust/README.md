# slean all-Rust PGO against stock v4.36.0 (Dec 12 2026, evening)

The fresh v2 scorecard after Gate 0 of slean's post-port plan: [slean](https://github.com/vjeux/slean)
built all-Rust, against the official release. It covers all 20 programs, with both toolchains
interleaved in one run in alternating order, three runs each, best run reported:

- [`v4.36.0.json`](v4.36.0.json): `leanprover/lean4:v4.36.0` (commit `611c117bfaf7`), the
  official release.
- [`slean-pgo-94fe2194a.json`](slean-pgo-94fe2194a.json): slean `main` at `94fe2194a`, which
  holds Gate 0's last pieces (olean/db batch 18, perf-jit's `dladdr` fix), built all-Rust:
  `cargo xtask perf-ports --on --all-held` (every ported declaration switched on; 0 left off for
  performance), `cargo xtask abi-gen --exports --constants`, then `cargo xtask abi-gen --exports`,
  then `cargo xtask slean --pgo`, the profile-guided release build (`slean-profile.txt` says
  `release`). `cargo xtask link-check` on the same tree: "slean links without Lean's compiled
  implementation" (no unresolved symbol). Its `lean --version` and githash are v4.36.0's on
  purpose: it reads the release's `.olean` files, Mathlib's included.
- [`v4.36.0-search-tree.json`](v4.36.0-search-tree.json) and
  [`slean-pgo-94fe2194a-search-tree.json`](slean-pgo-94fe2194a-search-tree.json): the two
  `search/` programs again with `LEAN_BENCH_SNAPSHOT_MODE=tree`. The main run uses the default,
  `holes`. Stock Lean advertises no snapshot RPC, so it runs the edits in both.
- [`slean-pgo-vs-v4.36.0.json`](slean-pgo-vs-v4.36.0.json) and
  [`slean-pgo-vs-v4.36.0-search-tree.json`](slean-pgo-vs-v4.36.0-search-tree.json): the
  comparisons below, as written by `lean-bench compare --json`.

Machine E: AMD EPYC (Genoa) KVM virtual machine, 30 vCPUs, 78 GiB, CentOS Stream 9, Linux
6.16, btrfs. It is a shared development machine. This run used a window agreed with its two other
users, who ran no build or benchmark of theirs during it. The machine's own backup (a
single-threaded `tar`) and a configuration-management run were active for part of the window.
Their disk reads are the likely cause of the major page faults in the first two runs of
`mathlib/startup-tactics` on both toolchains. The best-of-3 leaves those runs out, but that row
is the noisiest. The runner now reverses the toolchain order on every other run (`42220ce`),
so neither toolchain gets the "second of two" advantage of the morning's run.

```sh
lean-bench setup --toolchain leanprover/lean4:v4.36.0 --toolchain <slean-pgo-94fe2194a> \
  --label v4.36.0 --label slean-pgo-94fe2194a --mathlib-from leanprover/lean4:v4.36.0
lean-bench run --toolchain leanprover/lean4:v4.36.0 --toolchain <slean-pgo-94fe2194a> \
  --label v4.36.0 --label slean-pgo-94fe2194a --mathlib-from leanprover/lean4:v4.36.0 \
  --runs 3 --machine-id E --out-dir results/slean-all-rust
LEAN_BENCH_SNAPSHOT_MODE=tree lean-bench run <same toolchains> --filter search/ \
  --label v4.36.0-search-tree --label slean-pgo-94fe2194a-search-tree ...
lean-bench compare results/slean-all-rust/v4.36.0.json \
  results/slean-all-rust/slean-pgo-94fe2194a.json
```

```
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark                   category        base s    other s   time x   base MiB  other MiB    rss x
core/simp                   tactics          15.83       8.21    0.519        794        574    0.723
core/grind                  tactics          25.59      17.68    0.691       1562       1338    0.857
core/bv-lrat                tactics          10.59       6.23    0.589        899        481    0.535
core/bv-sat                 tactics          15.88      10.75    0.677        865        512    0.592
core/parser-macro           elaboration      19.45      14.18    0.729       1180        861    0.730
core/recursion-match        elaboration      24.68      17.76    0.720       1925       1187    0.617
core/pretty-print           elaboration       5.04       3.92    0.778       1623        776    0.478
core/structures             elaboration      12.17       7.79    0.640        529        354    0.670
core/kernel-reduce          kernel           20.88      16.01    0.767        958        805    0.841
core/big-proof              kernel           43.08      10.45    0.243       2476       1652    0.667
core/codegen                compiler         15.53      12.67    0.816        766        698    0.911
core/interpreter            runtime          16.64       1.20    0.072       1742        450    0.258
core/native-runtime         runtime           6.30       6.18    0.980        125        125    1.000
build/lake-parallel         build             2.05       2.23    1.086        319        476    1.492
build/lake-incremental      build             0.83       0.44    0.535        310        316    1.018
incremental/lsp-proof-edit  incremental       3.50       3.33    0.951        617        897    1.455
incremental/cli-proof-edit  incremental      11.10       4.69    0.423        581        433    0.746
search/dsp-portfolio        search            6.55       1.07    0.163        521        424    0.815
search/tactic-tree          search            8.94       1.46    0.164        545        495    0.909
mathlib/startup-tactics     mathlib          10.89      11.31    1.039       8397       8706    1.037

geometric mean per category:
  build        time   0.763  rss   1.233  (2 programs)
  compiler     time   0.816  rss   0.911  (1 program)
  elaboration  time   0.715  rss   0.616  (4 programs)
  incremental  time   0.634  rss   1.042  (2 programs)
  kernel       time   0.431  rss   0.749  (2 programs)
  mathlib      time   1.039  rss   1.037  (1 program)
  runtime      time   0.266  rss   0.508  (2 programs)
  search       time   0.163  rss   0.860  (2 programs)
  tactics      time   0.615  rss   0.666  (4 programs)

geometric mean ratio over 20 programs: time 0.526, peak RSS 0.765
```

With `LEAN_BENCH_SNAPSHOT_MODE=tree`:

```
ratio = other / base (wall time + peak RSS; below 1 means other is better)

benchmark             category     base s    other s   time x   base MiB  other MiB    rss x
search/dsp-portfolio  search         6.57       0.38    0.058        520        426    0.820
search/tactic-tree    search         9.08       0.36    0.040        541        466    0.861

geometric mean ratio over 2 programs: time 0.048, peak RSS 0.840
```

Over the 20 programs slean takes 0.526 of the release's time (1.90x faster) and 0.765 of its peak
memory. The morning's scorecard of the hybrid PGO build ([`../slean-2026-12-12`](../slean-2026-12-12/README.md),
`a7fcc7f50`) had 0.684 and 0.801. Most programs' three runs agree within 6%. The exceptions:
`mathlib/startup-tactics` (above), `build/lake-parallel` (15-18% on both toolchains),
`incremental/lsp-proof-edit` (slean 3.33-3.81 s) and `core/bv-lrat` (slean 6.23-6.91 s). The
largest moves since the morning:

- `core/interpreter` 0.499 → 0.072 (16.64 s against 1.20 s, at 0.26 of the memory). Its five
  `#eval` programs print exactly the release's output (the logs are byte-identical).
- `core/big-proof` 0.714 → 0.243, `core/pretty-print` 1.224 → 0.778,
  `incremental/cli-proof-edit` 0.660 → 0.423, `core/recursion-match` 0.957 → 0.720,
  `core/parser-macro` 0.877 → 0.729, `search/tactic-tree` 0.257 → 0.164, `core/structures`
  0.727 → 0.640, `core/simp` 0.572 → 0.519.
- `core/kernel-reduce` went the other way, 0.650 → 0.767 (16.01 s against the morning's
  14.25 s; this run's three are within 4%). It is a lead for the kernel track, not yet explained.

slean is slower on two programs:

- `build/lake-parallel` (1.086, morning 1.234): about 20 `lean` processes start together on a
  cold build. In the morning the import-image cache (spec 011) dominated the gap: they all wrote
  the same image. Since then runtime's one-saver lock (FR10) landed. On a gate build at 13:05,
  `SLEAN_IMAGES=0` moved the ratio only from 1.22 to 1.17, while the cold build ran 133-135 G
  instructions against the release's 99 G. So the images are no longer the main cost. The rest
  of the gap, and the higher peak memory (1.49), were not profiled for this run.
- `mathlib/startup-tactics` (1.039, morning 1.043): the first `exact?` builds the
  `LazyDiscrTree` over all of Mathlib. It was not re-profiled for this run, and this row carries
  the run's disk noise.

Peak memory is also higher on `incremental/lsp-proof-edit` (1.455) and
`mathlib/startup-tactics` (1.037), neither analyzed yet.
