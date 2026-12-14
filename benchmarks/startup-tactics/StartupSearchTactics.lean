import Mathlib

/-!
# Mathlib startup, library search, and tactics

Stresses what real Mathlib users and agents pay together:
1. Importing all of Mathlib (`.olean` loading, environment and extension initialization),
2. First interactive library-search calls (`exact?` / `apply?` building `LazyDiscrTree`),
3. Interpreted Mathlib tactics (`aesop`, `ring`, `linarith`, `nlinarith`, `norm_num`, `positivity`,
   `field_simp`, `gcongr`).
-/

set_option maxHeartbeats 0

namespace StartupSearch

example (a b : ℕ) : a + b = b + a := by exact?
example (a b c : ℕ) (h1 : a ≤ b) (h2 : b ≤ c) : a ≤ c := by exact?
example (x : ℝ) : Real.sin x ^ 2 + Real.cos x ^ 2 = 1 := by exact?

end StartupSearch

namespace TacticsMix

example (x : ℝ) (h : 0 < x) : 0 < x ^ 2 + x + 1 := by positivity

example (a b c d : ℚ) :
    (a + b + c + d) ^ 3 =
      a ^ 3 + b ^ 3 + c ^ 3 + d ^ 3 +
      3 * (a + b) * (b + c) * (c + a) +
      3 * d * (a + b + c) ^ 2 + 3 * d ^ 2 * (a + b + c) := by
  ring

example (a b c d : ℚ) (h1 : a + b ≤ 10) (h2 : b + c ≤ 12) (h3 : c + d ≤ 14)
    (h4 : d + a ≤ 16) : a + b + c + d ≤ 26 := by
  linarith

example (x y : ℝ) (hx : 0 ≤ x) (hy : 0 ≤ y) :
    x ^ 2 + y ^ 2 + 1 ≥ x * y + x + y - 1 := by
  nlinarith [sq_nonneg (x - y), sq_nonneg (x - 1), sq_nonneg (y - 1)]

example : Nat.Prime 1009 := by norm_num

example (a b c : ℚ) (ha : a ≠ 0) (hb : b ≠ 0) (hc : c ≠ 0) :
    1 / a + 1 / b + 1 / c = (b * c + a * c + a * b) / (a * b * c) := by
  field_simp

example (a b c d : ℝ) (h1 : 0 ≤ a) (h2 : a ≤ b) (h3 : 0 ≤ c) (h4 : c ≤ d) :
    a * c + a ^ 2 ≤ b * d + b ^ 2 := by
  gcongr
  linarith

example (p q r s : Prop) (h1 : p → q) (h2 : q → r) (h3 : r → s) (h4 : p ∧ True) :
    s ∧ (q ∨ False) := by
  aesop

example (α : Type) (s t u : Set α) (x : α) (hx : x ∈ s ∩ t) (hsu : s ⊆ u) :
    x ∈ u ∩ t := by
  aesop

end TacticsMix
