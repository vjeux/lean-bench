# Reproducers: three declarations slowed down by Mathlib #45063

Each file here is a file of the benchmark (the vendored `grh/` library or a `bench/` file) with
`#count_heartbeats in` in front of one declaration, which makes Lean print the heartbeats it used
(unit: 1000 heartbeats, as in `maxHeartbeats`). They show that Mathlib commit
[`3aae103`](https://github.com/leanprover-community/mathlib4/commit/3aae103a67408fe3a11c1ac7950740a41a3cc5b1)
("chore: replace `irreducible_def` with `no_expose`", #45063) makes them much slower than its parent
[`88126f7`](https://github.com/leanprover-community/mathlib4/commit/88126f75a3ddb644aad4808bd1381ee4e3242c62),
with Lean v4.36.0-rc2 on both sides (see "Lean versions" in the top-level README), when they
are compiled as ordinary files rather than modules; as modules they are not slower (below).

To run one against a Mathlib commit:

1. Make a Lake project from [`../mathlib-v4.36.0/`](../mathlib-v4.36.0/): copy its `lakefile.toml`
   and `grh/`, set `rev` in `lakefile.toml` to the Mathlib commit and `globs` to `["Lib.+"]`, and
   write `leanprover/lean4:v4.36.0-rc2` to `lean-toolchain`.
2. In it: `lake update`, `lake exe cache get`, then
   `lake build Lib.General.NumberTheory.ZeroSymmetry Lib.Adelic.Adeles.CoprimeValuation Lib.General.Analysis.ZpowSum`.
3. `lake env lean --tstack=400000 path/to/repro/File.lean`.

| file | declaration | `88126f7` | `3aae103` |
|---|---|--:|--:|
| [`SmulBernoulliMemLifts.lean`](SmulBernoulliMemLifts.lean) | `smul_bernoulli_mem_lifts` (its proof ends with `solve_by_elim`) | 11,142 | not finished after 10 min |
| [`SmulBernoulliMemLiftsTerm.lean`](SmulBernoulliMemLiftsTerm.lean) | the same, with an explicit term instead of `solve_by_elim` | 6,341 | 6,356 |
| [`RootsMapConjugate.lean`](RootsMapConjugate.lean) | `roots_map_conjugate` (a one-line term) | 865 | not finished after 10 min |
| [`IntegralIdemMulEqZero.lean`](IntegralIdemMulEqZero.lean) | `integral_idem_mul_eq_zero` | 134,667 | 5,699,641 |

`integral_idem_mul_eq_zero` has two errors in its proof at both commits (they appear between
`625d891` and `88126f7`), and `3aae103` adds a `tauto` failure in an earlier lemma of the same file.

## As modules

[`module/`](module/) holds the same four files as modules (`module`, `public import`,
`@[expose] public section`), and in `module/grh/` the 8 files of `grh/` they import, as modules.
Two of those needed a change to compile as modules, the same at both commits:
`Lib/General/Analysis/ZpowSum.lean` uses `rootDiscr_def` where it unfolded Mathlib's `rootDiscr`,
and `Lib/General/Analysis/OstrowskiTaussky.lean` has `integral_eq` instead of `integral` in a
`simp` set. To run them, copy `module/grh/` over the project's `grh/` before building, then run
the files of `module/`. As modules, nothing slows down at `3aae103`:

| file | declaration | `88126f7` | `3aae103` |
|---|---|--:|--:|
| [`module/SmulBernoulliMemLifts.lean`](module/SmulBernoulliMemLifts.lean) | `smul_bernoulli_mem_lifts` (`solve_by_elim`) | 9,683 | 9,683 |
| [`module/SmulBernoulliMemLiftsTerm.lean`](module/SmulBernoulliMemLiftsTerm.lean) | the same, with an explicit term | 6,050 | 6,050 |
| [`module/RootsMapConjugate.lean`](module/RootsMapConjugate.lean) | `roots_map_conjugate` | 872 | 871 |
| [`module/IntegralIdemMulEqZero.lean`](module/IntegralIdemMulEqZero.lean) | `integral_idem_mul_eq_zero` | 129,345 | 129,277 |

This is by design: `@[no_expose]` hides a definition's value from modules only (see "Lean
versions" in the top-level README, and
[riemann-hypothesis#6397](https://github.com/leanprover-community/riemann-hypothesis/issues/6397)).
