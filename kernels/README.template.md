## Kernel checkers: every independent Lean kernel on the benchmark exports

Lean's own kernel is one of many implementations of Lean's type checker. The
[Lean Kernel Arena](https://arena.lean-lang.org) lists 37 checkers, written in Rust, Lean, C++,
Haskell, C#, Java, Fortran, COBOL, Common Lisp, x86 assembly, Solidity, RPython, Aver, Vow and
plain TeX. This section runs all of them on exports of the 20 programs of the suite, together
with four more: OxiLean's `oxilean-verify`, and three that ship with Lean v4.35.0 (the hardened
build of the official kernel, `leanchecker-paranoid`, and `lake check` with and without
`--paranoid`). Measured on 7 December 2026.

**What is measured: kernel re-checking only.** Each program was compiled once with Lean
v4.35.0 and exported with the toolchain's `leanexport` (the NDJSON format 3.1.0 of
[lean4export](https://github.com/leanprover/lean4export)). A checker reads that file and type
checks every declaration in it. Elaboration, tactics, compilation and Lake are not measured, so
these numbers say nothing about the other categories of the suite: a program that is heavy for
the elaborator can be light for the kernel, and the other way around.

### The exports

{{exports}}

*Official instructions* are those of the official checker (Lean v4.35.0's `leanchecker`) on
M1; on the four machines they agree within 0.5% for every program. Its wall time is given on
every machine, since each machine's own run is the reference for the checkers that ran there.

How the exports are made (`lean-bench kernels export`, in [`runner/src/kernels.rs`](runner/src/kernels.rs)):

- Each program is compiled with `lean -o`: the Mathlib programs with the `LEAN_PATH` of the
  pinned Mathlib project, `core/compiled` and `core/lake-parallel` with `lake build` (all their
  modules are exported together). The constants of the program's own modules are listed from
  their `.olean` files, and `leanexport <modules> -- <constants>` exports those *roots* and
  their dependency closure. A core program brings in only the part of `Init`, `Std` and `Lean`
  it uses, and a Mathlib program only the part of Mathlib it uses.
- Constants with internal names (`_unsafe_rec`, `_sunfold`, macro implementations, …) are not
  roots, as `leanexport` does by default for whole modules; they are in the export when a root
  uses them.
- An `example` is not a constant, so its proof would not be exported. Each `example` is renamed
  to `theorem lean_bench_example_<line>` (`noncomputable def` when it has no type) before
  compiling, which keeps every proof the program checks.
- `mathlib/kernel-grh` re-checks four theorems of grh with `Kernel.Environment.addDecl`. Its
  export is those four theorems and their closure.
- The exports are 2.6 GB, so they are not committed. [`kernels/exports.json`](kernels/exports.json)
  lists their roots, declarations by kind, axioms, sizes and SHA-256, and
  [`kernels/arena-tests/`](kernels/arena-tests) holds the arena test definitions made from them.

### How the checkers ran

Each checker was built from its definition in the arena's `checkers/` directory at
[`9921794`](https://github.com/leanprover/lean-kernel-arena/commit/992179410db7959a6fa98dc5eb4c3a9af21a8184),
at the revision pinned there. Every one of them built. The four additions are defined in
[`kernels/checkers/`](kernels/checkers). The exports were added to the arena as a test group
`lean-bench/` (`lean-bench kernels arena-tests`), with the expected outcome *accept*, and run with
the arena's own harness (`lka.py run`). The harness records the exit status: 0 accepted,
1 rejected, 2 declined (the checker says it cannot handle the input), anything else an error,
and a run killed at its timeout is a timeout. It measures wall time, CPU time and retired
instructions with `perf stat`, over all threads and child processes, and the peak RSS with GNU
time.

Each checker ran once on each export, with the number of threads it declares to the arena, on
one of four identical machines (of the type described under [Hardware](#hardware)), one run at
a time per machine. The official checker ran on all four, and each machine's run of it is the
reference for the checkers that ran there:

{{machines}}

Instruction counts hardly depend on the machine: the official checker's totals on the four
machines differ by 0.5%, and its total wall time by 1.6% (up to 8% for a single program,
`core/lake-parallel`). A second run of `gruszka` (4 threads) on another machine agreed within
1% in instructions on every program above 1 G instructions, and within 15% in wall time on its
sub-second runs. Ratios that differ by a few percent are within the noise, and so are the wall
times of runs well under a second.

Timeouts follow the arena's: 10× the official checker's wall time on M1, but at most the larger
of 600 s and 3× that time, and at least 60 s. That is 60 s for most core programs, 600 s for
`core/lake-parallel`, `mathlib/typeclass-grh` and `mathlib/linter-grh`, and 1069 s for
`mathlib/kernel-grh`. Some checkers set a smaller timeout of their own in the arena
(30 s for `vow-lean-kernel`, `overfull` and `mini`).

### Results

One row per checker. Checkers that accept all 20 programs come first, ordered by the geometric
mean of their instruction count relative to the official checker; the other rows are ordered by
how many programs they accept. The means and totals are over the programs the checker
accepts, so rows with fewer accepted programs are not directly comparable with the rest.
Instructions are summed over all threads, so for a multi-threaded checker they measure the total
work and the wall time shows the parallel speedup. *Threads declared* is what the checker
declares to the arena; *CPU ÷ wall* is how many cores it actually kept busy on average (CPU time
over wall time, over its accepted runs). They differ: several checkers declare one thread to the
arena and run worker threads anyway (`nanoda`, `nanobruijn`, `nanoclo` and `sokonanoda` are
configured with four, and `rpylean` keeps five cores busy).

{{summary}}

Instructions relative to the official checker, per program (✗ rejected, – declined,
⌛ timeout, 💥 error):

{{instructions}}

<details><summary>Wall time relative to the official checker on the same machine, per program</summary>

{{wall}}

</details>

### Findings

- **Most independent checkers are faster than Lean's own kernel.** Besides the official checker,
  17 checkers accept all 20 exports, and 11 of them need fewer instructions (geometric mean over
  the programs). The fastest need 6–10% of the official checker's instructions: `nano-lean`
  (Rust, 4 threads) checks the 20 exports with 188 G instructions in 18.5 s, against 4247 G and
  808 s for the official checker; `gruszka` (Rust, 4 threads) takes 12.9 s, `rpylean` (RPython,
  about 5 cores) 13.7 s and `alien` (Common Lisp, one thread) 70 s. `mathgraph` and `sokonanoda`
  are as fast but time out on `core/omega`.
- **The gap is largest where the kernel computes.** The official checker spends 356 s on
  `mathlib/kernel-grh` (whose largest proof takes the kernel 20 s), 101 s on
  `core/lake-parallel` (42 modules of `decide` proofs) and 14 s on `core/decide`. `gruszka` needs
  3.1 s, 0.32 s and 1.4 s for them, and `rpylean` 3.7 s, 0.27 s and 0.59 s; `alien`, on one
  thread, needs 39 G instructions for `mathlib/kernel-grh` against the official checker's
  1677 G. `core/decide` is the program where the fast checkers gain least: `nano-lean` needs
  0.17× the official checker's instructions there, against about 0.06× elsewhere, and `alien`
  1.55×, its only program slower than the official checker.
- **A decide-heavy proof.** On the Left to Solve proof arxiv-2609.15081
  ([below](#a-computation-heavy-proof-left-to-solves-arxiv-260915081)), the official checker
  takes 1136 s, `gruszka` 21.4 s and `nano-lean` 22.3 s. `lean4lean`'s rejection of that proof
  is a version mismatch, not a kernel verdict: lean4lean checks the prelude against the Lean it
  is built with, and the export's prelude is that of Lean v4.33.1.
- **Lean's own variants.** The nightly of 2026-11-14 needs 0.83× the instructions of v4.35.0's
  checker (0.85× the time). The hardened build `leanchecker-paranoid` needs 1.34× (1.16× the
  time). `lake check` needs 1.32×, but the same as the official checker on `core/decide`, whose
  export is 0.8 MB, so its overhead grows with the size of the export. It rejects `core/simp` and
  `core/bv-decide` by design, because they declare axioms of their own (`bv_decide` adds one per
  call). `lake check --paranoid` runs six kernels one after the other (6.6× the instructions) and
  accepts only when all of them do. It also rejects `core/decide`: the copies of lean4lean,
  con-leche and con-ron bundled with v4.35.0 give up on `Primes.prime_20011._proof_1` (a
  deterministic timeout, and "fuel exhausted: defeq loop"), while the arena's newer con-leche and
  con-ron accept it.
- **Crashes.** `con-ron` overflows its stack on `core/bv-decide` (SIGABRT). `nanoclo` overflows
  its stack on `core/omega`; the arena's wrapper for it turns every failure into exit code 1, so
  this is recorded as a rejection.
- **Wrong rejections.** `oxilean` rejects the `sizeOf` equation that Lean generates for a nested
  inductive type (`ParserMacro.JVal._sizeOf_3_eq` in `core/parser-macro`,
  `Deriving.Json'._sizeOf_3_eq` in `core/deriving`, and in each the lemma that uses it), with a
  type mismatch between a type and its β-reduct. `lean4cobol` rejects every export at its last
  record, as it rejects the arena's own `init` test. `canonical-min` rejects 12 programs without
  giving a reason; it describes itself as incomplete. `lean4lean` reports its deterministic
  timeout on `core/decide` as a rejection.
- **Timeouts.** `core/omega`, which the official checker checks in 3.2 s, trips the most
  checkers: `mathgraph`, `sokonanoda`, `nanoclo-fortran` and `logos-kernel` all exceed its 60 s.
  On `core/bv-decide`, `nanoclo` and `nanoclo-fortran` exceed 183 s while their memory grows until
  the machine has to swap; swap was turned off on all machines after these two runs, so that a
  runaway checker is killed instead of slowing its machine down. `kiota` exceeds 60 s on
  `core/codegen`, and `logos-kernel` times out on four more programs. Within its own 30 s limit,
  `vow-lean-kernel` finishes two programs, and `overfull` none.
- **Declines.** `con-leche`, `con-ron`, `con-ron-stream` and `con-agua` support only the three
  standard axioms, so they decline `core/simp` and `core/bv-decide`. `kefir` and `kefir-wasm`
  decline `core/bv-decide` because one of its records is larger than they allow, and `kiota`
  because of a depth limit of its weak head normalization. `logos-kernel` declines five programs
  (a recursion depth limit on a proof about `ByteArray.utf8DecodeChar?` from `Init`), `oxilean`
  two (nested inductive types, which it does not support, and in `core/wf-recursion` one
  declaration over its budget), `canonical-min` eight (inductive types it cannot translate),
  `evmlean` all 20 (it declines exports larger than 512 KB), and `mini` and `metalean-slow` all
  20 (`Nat` literals).

<details><summary>Every run that did not end in an acceptance, with the end of the checker's output</summary>

{{failures}}

</details>

<!-- kernels-lts:begin -->
<!-- kernels-lts:end -->

### The checkers

{{checkers}}

### The arena's own numbers on Mathlib

For context, the whole of Mathlib (Lean v4.36.0, a 5.9 GB export) as measured by the arena's CI
on {{arena-date}} (arena commit `{{arena-commit}}`, from
[`results.json`](https://arena.lean-lang.org/results.json); a copy of these results is in
[`results/arena-mathlib-2026-12-06.json`](results/arena-mathlib-2026-12-06.json)). The arena runs
on other machines, with a timeout of 4120 s for this test, so its times are not comparable with
the tables above:

{{arena-mathlib}}

### Reproducing

From the root of this repository, with [Nix](https://nixos.org) for the arena's development
shell (`elan`, Rust, GHC, .NET, a JDK, Node, TeX, …):

```sh
cargo build --release --manifest-path runner/Cargo.toml
LB=$PWD/runner/target/release/lean-bench
$LB setup --toolchain v4.35.0 --filter mathlib/            # Mathlib, for the Mathlib programs
$LB kernels export --toolchain v4.35.0 --out-dir exports   # writes exports/*.ndjson and exports/exports.json
git clone https://github.com/leanprover/lean-kernel-arena arena && cd arena
git checkout 992179410db7959a6fa98dc5eb4c3a9af21a8184 && cp ../kernels/checkers/*.yaml checkers/
nix develop -c ./lka.py build-checker                      # all checkers (or one name or glob)
# a first official run gives the timeouts of the tests
$LB --suite .. kernels arena-tests --exports ../exports --arena . --min-timeout 3600
nix develop -c ./lka.py build-test 'lean-bench/*'
nix develop -c ./lka.py run --checker official --test 'lean-bench/*'
$LB --suite .. kernels arena-tests --exports ../exports --arena . --official-results _results
nix develop -c ./lka.py build-test 'lean-bench/*'
nix develop -c ./lka.py run --checker <checker> --test 'lean-bench/*'   # for each checker
$LB kernels collect --arena . --exports ../exports/exports.json --machine-id M1 --out kernels-M1.json
$LB kernels merge --out kernels.json kernels-M*.json       # results of several machines
```

The tables of this section are generated from the committed results, so they can be
regenerated, and a new result file shown the same way:

```sh
$LB kernels table results/kernels-2026-12-07.json --arena-results results/arena-mathlib-2026-12-06.json \
  --template kernels/README.template.md --readme README.md
$LB kernels table results/kernels-lts-2026-12-07.json --reference-machine M4 \
  --template kernels/README-lts.template.md --readme README.md --marker kernels-lts
```

The raw results, with every run's status, exit code, wall and CPU time, instructions, peak RSS
and, when it did not accept, the end of the checker's output, are in
[`results/kernels-2026-12-07.json`](results/kernels-2026-12-07.json).
