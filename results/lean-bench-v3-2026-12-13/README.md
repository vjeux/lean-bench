# lean-bench v3: the 8 new programs, validated (Dec 13 2026)

Single runs of the programs added in v3 on stock `leanprover/lean4:v4.36.0` and a slean gate
build (profile `gate`, not PGO) of main `accc8633e` with the parser-context leak fix (landed as
`9b5160b2f`), on the shared 30-core machine E at load 20-30. These runs check that every program
passes on both toolchains. They are not a scorecard: one run each, a busy machine, and no PGO.

| Program | stock s | slean s | time x | stock MiB | slean MiB | rss x |
|---|--:|--:|--:|--:|--:|--:|
| core/generated-data-heavy | 26.18 | 152.36 | 5.820 | 1352 | 27422 | 20.278 |
| core/doomed-tc-search | 14.25 | 8.63 | 0.606 | 766 | 756 | 0.986 |
| build/lakefile-lean-custom | 4.34 | 3.47 | 0.800 | 848 | 873 | 1.030 |
| incremental/lsp-soak | 15.69 | 14.79 | 0.943 | 563 | 595 | 1.058 |
| prover/repl-multi-client | 6.65 | 6.89 | 1.035 | 1906 | 1676 | 0.879 |
| mathlib/library-search | 16.54 | 20.50 | 1.239 | 9424 | 9247 | 0.981 |
| build/precompile-tactics | 6.39 | 5.71 | 0.894 | 1604 | 1383 | 0.862 |
| verify/kernel-check | 72.44 | 49.12 | 0.678 | 1066 | 1125 | 1.055 |
| setup/cold-cache-restore | 60.94 | — | — | 2787 | — | — |

What they found in slean, before any of them was committed:

- `core/generated-data-heavy`: compiling the 10,000-entry table is quadratic in slean (120 s and
  28 GB for the table alone, against 11 s and 0.87 GB). The 200 derived types are at parity. A
  profile puts the time in slean's LCNF port (`elim_dead_branches` and `lcnf::basic`), which clones
  a whole hash set per binding where Lean shares a persistent one.
- `incremental/lsp-soak`: the file worker grows 204 MiB over the 25 edits, against 44 MiB for
  stock. With the parser-context leak fixed, its live Lean objects stay flat. The growth is pages
  that slean-rt's thread heaps keep after use.
- `mathlib/library-search`: 1.24x slower. slean spends 54 s of CPU against stock's 176 s, so the
  searches run on fewer threads.
- `prover/repl-multi-client`: at parity (1.035). The `search/*` programs are 6x faster on slean
  through its snapshot requests, but four sessions making plain edits are not faster.

`setup/cold-cache-restore` ran on stock only: a slean run needs a release toolchain (its core store, which CDN objects are deltas over) and slean-cdn accepting `http://` on loopback.

`slean-gate-vs-v4.36.0.json` is the `compare --json` of the two files.
