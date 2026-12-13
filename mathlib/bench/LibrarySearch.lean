import Mathlib

/-!
# Library search over all of Mathlib

What agents and users do most with Mathlib open: ask the library for the lemma that closes a goal.
Each `exact?` and `apply?` searches the `LazyDiscrTree` index of every lemma (100k+, built on the
first call from the per-module slices) and checks the candidates; `rw?` searches for rewrites.
`mathlib/startup-tactics` times the first search once together with the import and interpreted
tactics; this program is dominated by the searches.
-/

set_option maxHeartbeats 0

namespace LibrarySearch

-- algebra
example (a b : ℕ) : a * b = b * a := by exact?
example (a b c : ℤ) : a * (b + c) = a * b + a * c := by exact?
example (G : Type) [Group G] (a b : G) : (a * b)⁻¹ = b⁻¹ * a⁻¹ := by exact?
example (R : Type) [CommRing R] (a b : R) : (a + b) * (a - b) = a ^ 2 - b ^ 2 := by exact?
example (a b : ℚ) (ha : 0 < a) (hb : 0 < b) : 0 < a * b := by exact?
example (a : ℤ) (h : a ≠ 0) : 0 < a ^ 2 := by exact?

-- order and arithmetic
example (a b c : ℕ) (h1 : a ≤ b) (h2 : b ≤ c) : a ≤ c := by exact?
example (n m : ℕ) (h : n ∣ m) (hm : 0 < m) : n ≤ m := by exact?
example (n : ℕ) : n < 2 ^ n := by exact?
example (f : ℕ → ℕ) (hf : Monotone f) (a b : ℕ) (h : a ≤ b) : f a ≤ f b := by exact?
example (a b : ℕ) (h : a < b) : a ≤ b := by apply?
example (x y : ℤ) (h : x ≤ y) (z : ℤ) : x + z ≤ y + z := by exact?

-- sets, lists, finsets
example (s t : Set ℕ) : s ∩ t ⊆ s := by exact?
example (s t : Set ℕ) : s ⊆ s ∪ t := by exact?
example (l : List ℕ) : l.reverse.reverse = l := by exact?
example (l₁ l₂ : List ℕ) : (l₁ ++ l₂).length = l₁.length + l₂.length := by exact?
example (s : Finset ℕ) (h : s.Nonempty) : 0 < s.card := by exact?
example (s t : Finset ℕ) (h : s ⊆ t) : s.card ≤ t.card := by exact?

-- real analysis
example (x y : ℝ) : |x + y| ≤ |x| + |y| := by exact?
example (x : ℝ) : 0 < Real.exp x := by exact?
example (x : ℝ) (h : 0 ≤ x) : Real.sqrt (x ^ 2) = x := by exact?
example (x : ℝ) : Real.sin x ^ 2 + Real.cos x ^ 2 = 1 := by exact?
example (x : ℝ) (hx : 0 < x) : Real.log (Real.exp x) = x := by exact?
example (x y : ℝ) (hx : x ≠ 0) (hy : y ≠ 0) : Real.log (x * y) = Real.log x + Real.log y := by exact?

-- logic
example (p q : Prop) (hp : p) (hq : q) : p ∧ q := by exact?
example (p q : Prop) (h : p → q) (hnq : ¬q) : ¬p := by exact?
example (s t : Set ℕ) (h : s ⊆ t) (x : ℕ) (hx : x ∈ s) : x ∈ t := by apply?

-- rewriting
example (a b c : ℕ) : a + b + c = a + (b + c) := by rw?
example (l : List ℕ) : (l ++ []).length = l.length := by rw?
example (a b : ℤ) : a - b + b = a := by rw?

end LibrarySearch
