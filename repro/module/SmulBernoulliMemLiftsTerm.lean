module

public import Lib.General.NumberTheory.ZeroSymmetry

@[expose] public section

-- lean-bench: grh-compact's src/Lib/Cyclotomic/Voronoi/StickelbergerInteger.lean
-- (https://github.com/lsernau/grh-lean; Copyright 2026 Anthropic, PBC; Apache License 2.0;
-- see NOTICE). Changed: these options, which grh-compact's lakefile.toml sets for every file,
-- are set here; the file stops after `smul_bernoulli_mem_lifts`, with `#count_heartbeats in` in
-- front of it, and its `solve_by_elim` is replaced by an explicit term; the file is a module (see ../README.md).
set_option autoImplicit false
set_option relaxedAutoImplicit false
set_option maxSynthPendingDepth 3
set_option pp.unicode.fun true
set_option maxHeartbeats 4000000

/-! Known result: Voronoi's congruence for twisted power sums and trivial zeros of Dirichlet
L-functions. The form here is twisted by a possibly imprimitive character and stated for power sums.
One non-zero integer with an explicit size bound is divisible by the Stickelberger elements for all
primes, characters ψ with ψ(−1) = −(−1)^e, and coefficient rings. Source: K. Ireland, M. Rosen, A
Classical Introduction to Modern Number Theory, 2nd ed. 1990; for the untwisted statement also M.
Eberl, Kummer's congruence, Archive of Formal Proofs 2024.

This file: Twisted Voronoi congruence, trivial zeros, one bounded integer divisible by all
Stickelberger elements. -/

open Finset DirichletCharacter Matrix Nat Polynomial Complex NeZero ZMod Real

lemma Nat.ModEq.coprime_of_modEq_one {a b} (h : a ≡ 1 [MOD b]) : a.Coprime b := by simpa using
  h.gcd_eq


variable (N e : ℕ) [NeZero N]

#count_heartbeats in
lemma smul_bernoulli_mem_lifts n : ((n + 1)! * N ^ n) • Polynomial.bernoulli n ∈
  (liftsRing (algebraMap ℤ ℚ)).comap (C N.cast⁻¹ * X).compRingHom := by
  rw [factorial, mul_assoc, mul_nsmul, bernoulli_eq_sub_sum, smul_sub, sum_range, smul_sum]
  refine sub_mem ⟨monomial _ (n + 1)!, funext (by simp [factorial, field, mul_pow])⟩ (sum_mem ?_)
  intros; rw [smul_comm, ← @Nat.div_mul_cancel _ (_ * _), mul_smul]
  exact nsmul_mem (nsmul_mem (smul_bernoulli_mem_lifts _) _) _
  gcongr <;> lia
