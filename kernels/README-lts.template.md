### A computation-heavy proof: Left to Solve's arxiv-2609.15081

One more export, from outside the suite: the proof that `212 ≤ χ(B_211)` from
[Left to Solve](https://github.com/lefttosolve2/open-math-agents) (`proofs/arxiv-2609.15081.lean`
at `1789ce62`), whose 77 `decide` steps keep Lean's kernel busy for about 19 minutes. It was
compiled with Lean v4.33.1 against formal-conjectures `9097e2f9` (Mathlib `0df444a`), with the
statement file `statements/arxiv-2609.15081.lean` staged in it as the library module
`OMAStatements.S_arxiv_2609_15081`; compiling the proof took 1240 s. It was exported with
lean4export at `15f6055`, the last version for Lean v4.33 (which ships no `leanexport`), by
`lean-bench kernels export-module`: the 7 non-internal constants of the proof's module and their
dependency closure, 33,064 declarations, 192 MB (SHA-256 `56c79efe8fc6c4f9…`, see
[`kernels/exports-lts.json`](kernels/exports-lts.json)).

The official checker (v4.35.0's `leanchecker`) ran on M4 only, with a timeout of 3600 s, and
took 1136 s. Every other checker ran on the machine where it ran the suite, with a timeout of
600 s, about half of the official checker's time, so a timeout here means more than half of the
official checker's time. The ratios are relative to the official run on M4.

{{summary}}

22 checkers accept the proof besides the official checker, all of them in less time. The
evaluation based ones gain the most: `gruszka` (21 s) and `nano-lean` (22 s) check it about 50
times faster than the official checker with 0.07–0.09× its instructions, `rpylean` takes 34 s
(keeping 16 cores busy), `pestka` 53 s, `nanoclo` 56 s, `lazylean` 74 s, and `alien`, on one
thread, 135 s with 0.11× the instructions. `sokonanoda` and `mathgraph` need about 0.28× the
instructions but take 3 and 6 minutes, with a peak memory of 17–18 GB. `tenet` runs out of stack
on `searchAfterSeven_spec` and reports it as a rejection. `lean4lean`'s rejection is a version
mismatch, not a kernel verdict: lean4lean checks the prelude against the Lean it is built with,
and this export's prelude is that of Lean v4.33.1 (`unknown constant 'Bool.Reflects'`). `kiota`
declines a `Nat` literal of more than 256 bits. `oxilean` declines (9 declarations
over its budget), and so do `canonical-min`, `evmlean`, `mini` and `metalean-slow`. The official
checker's own variants (`official-nightly`, `official-paranoid`, `lake check` with and without
`--paranoid`), `ind-models`, `tenet-hs`, `eink0rn` and `lean4cobol` take more than 600 s, and
`overfull` and `vow-lean-kernel` stop at their own limit of 30 s.

<details><summary>Every run that did not end in an acceptance, with the end of the checker's output</summary>

{{failures}}

</details>

The raw results are in [`results/kernels-lts-2026-12-07.json`](results/kernels-lts-2026-12-07.json).
