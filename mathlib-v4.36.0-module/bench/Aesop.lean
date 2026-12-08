module

public import Mathlib

@[expose] public section

/-!
# Aesop

Stresses Aesop, the white-box proof search tactic used throughout Mathlib (directly, and through
`continuity`, `measurability` and `aesop_cat`). Aesop is a dependency of Mathlib, not part of
Lean, so its code is not compiled into the `lean` binary: it runs in Lean's IR interpreter, and
this file measures the interpreter as much as the search. The goals need case splits on many
disjunctions (2^n branches), `subst` of long equation chains, destructuring of hypotheses,
`simp_all`, forward reasoning, user rule sets, and the `continuity` and `measurability` rule sets
on large expressions.
-/

set_option Elab.async false
set_option maxHeartbeats 0
set_option maxRecDepth 4096

namespace AesopBench

/-! Case splits: every hypothesis `aᵢ ∨ bᵢ` is split, so the search visits 2^n goals. -/

example (a₁ b₁ a₂ b₂ a₃ b₃ a₄ b₄ a₅ b₅ a₆ b₆ a₇ b₇ a₈ b₈ a₉ b₉ : Prop)
    (h₁ : a₁ ∨ b₁) (h₂ : a₂ ∨ b₂) (h₃ : a₃ ∨ b₃) (h₄ : a₄ ∨ b₄) (h₅ : a₅ ∨ b₅) (h₆ : a₆ ∨ b₆)
    (h₇ : a₇ ∨ b₇) (h₈ : a₈ ∨ b₈) (h₉ : a₉ ∨ b₉) :
    (b₉ ∨ a₉) ∧ (b₈ ∨ a₈) ∧ (b₇ ∨ a₇) ∧ (b₆ ∨ a₆) ∧ (b₅ ∨ a₅) ∧ (b₄ ∨ a₄) ∧ (b₃ ∨ a₃) ∧
      (b₂ ∨ a₂) ∧ (b₁ ∨ a₁) := by aesop

example (a₁ b₁ a₂ b₂ a₃ b₃ a₄ b₄ a₅ b₅ a₆ b₆ a₇ b₇ a₈ b₈ r : Prop)
    (h₁ : a₁ ∨ b₁) (h₂ : a₂ ∨ b₂) (h₃ : a₃ ∨ b₃) (h₄ : a₄ ∨ b₄) (h₅ : a₅ ∨ b₅) (h₆ : a₆ ∨ b₆)
    (h₇ : a₇ ∨ b₇) (h₈ : a₈ ∨ b₈) (ha : a₈ → r) (hb : b₈ → a₁ ∨ b₁ → r) : r ∧ (a₁ ∨ b₁) := by
  aesop

example (a₁ b₁ a₂ b₂ a₃ b₃ a₄ b₄ a₅ b₅ a₆ b₆ a₇ b₇ a₈ b₈ a₉ b₉ a₁₀ b₁₀ : Prop)
    (h₁ : a₁ ∨ b₁) (h₂ : a₂ ∨ b₂) (h₃ : a₃ ∨ b₃) (h₄ : a₄ ∨ b₄) (h₅ : a₅ ∨ b₅) (h₆ : a₆ ∨ b₆)
    (h₇ : a₇ ∨ b₇) (h₈ : a₈ ∨ b₈) (h₉ : a₉ ∨ b₉) (h₁₀ : a₁₀ ∨ b₁₀) :
    (b₁ ∨ a₁) ∧ (b₂ ∨ a₂) ∧ (b₃ ∨ a₃) ∧ (b₄ ∨ a₄) ∧ (b₅ ∨ a₅) ∧ (b₆ ∨ a₆) ∧ (b₇ ∨ a₇) ∧
      (b₈ ∨ a₈) ∧ (b₉ ∨ a₉) ∧ (b₁₀ ∨ a₁₀) := by aesop

example (p₁ p₂ p₃ p₄ p₅ p₆ p₇ p₈ r : Prop) (h : p₁ ∨ p₂ ∨ p₃ ∨ p₄ ∨ p₅ ∨ p₆ ∨ p₇ ∨ p₈)
    (h₁ : p₁ → r) (h₂ : p₂ → r) (h₃ : p₃ → r) (h₄ : p₄ → r) (h₅ : p₅ → r) (h₆ : p₆ → r)
    (h₇ : p₇ → r) (h₈ : p₈ → r) : r := by aesop

example (p q r s t : Prop) (h : (p ∧ q) ∨ (r ∧ s) ∨ (t ∧ p)) : (p ∨ r) ∧ (q ∨ s ∨ p) := by aesop

example (a b c : Bool) (h : (a && b) || (b && c) || (c && a)) :
    (a || b) && (b || c) && (c || a) := by aesop

example (x : ℕ ⊕ ℕ ⊕ ℕ) (f : ℕ ⊕ ℕ ⊕ ℕ → ℕ) (h₁ : ∀ n, f (.inl n) = 1)
    (h₂ : ∀ n, f (.inr (.inl n)) = 1) (h₃ : ∀ n, f (.inr (.inr n)) = 1) : f x = 1 := by aesop

/-! Equation chains: `subst` -/

example {α : Type} (x₀ x₁ x₂ x₃ x₄ x₅ x₆ x₇ x₈ x₉ x₁₀ x₁₁ x₁₂ x₁₃ x₁₄ x₁₅ x₁₆ x₁₇ x₁₈ x₁₉ x₂₀ : α)
    (h₁ : x₀ = x₁) (h₂ : x₁ = x₂) (h₃ : x₂ = x₃) (h₄ : x₃ = x₄) (h₅ : x₄ = x₅) (h₆ : x₅ = x₆)
    (h₇ : x₆ = x₇) (h₈ : x₇ = x₈) (h₉ : x₈ = x₉) (h₁₀ : x₉ = x₁₀) (h₁₁ : x₁₀ = x₁₁)
    (h₁₂ : x₁₁ = x₁₂) (h₁₃ : x₁₂ = x₁₃) (h₁₄ : x₁₃ = x₁₄) (h₁₅ : x₁₄ = x₁₅) (h₁₆ : x₁₅ = x₁₆)
    (h₁₇ : x₁₆ = x₁₇) (h₁₈ : x₁₇ = x₁₈) (h₁₉ : x₁₈ = x₁₉) (h₂₀ : x₁₉ = x₂₀)
    (P : α → Prop) (h : P x₀) : P x₂₀ := by aesop

example {α : Type} (x y z w v : α) (g : α → α → α) (h₁ : x = g y z) (h₂ : y = w) (h₃ : z = w)
    (h₄ : v = g w w) (P : α → Prop) (hP : P v) : P x := by aesop

example (a b c d e : ℕ) (h₁ : a = b + 1) (h₂ : b = c) (h₃ : c = d) (h₄ : d = e) (h₅ : e = 4) :
    a = 5 := by aesop

example (p : ℕ × ℕ × ℕ) (h₁ : p.1 = 1) (h₂ : p.2.1 = 2) (h₃ : p.2.2 = 3) :
    p = (1, 2, 3) := by aesop

example {α : Type} (f g : α → α) (x y : α) (h₁ : f = g) (h₂ : x = y) (h₃ : g y = x) :
    f (f x) = x := by aesop

/-! Sets, lists and finsets -/

section Sets

variable {α β : Type}

example (s t u : Set α) : ∀ x, x ∈ s ∩ t → x ∈ s ∪ u := by aesop
example (s t u : Set α) (h : s ⊆ t) (h' : t ⊆ u) : ∀ x ∈ s, x ∈ u := by aesop
example (s t : Set α) (f : α → β) (h : s ⊆ t) : ∀ y ∈ f '' s, y ∈ f '' t := by aesop
example (s t u v : Set α) (h₁ : s ⊆ t) (h₂ : u ⊆ v) : ∀ x ∈ s ∩ u, x ∈ t ∩ v := by aesop
example (s : Set α) (g : β → α) (h : ∀ b, g b ∈ s) : ∀ x ∈ Set.range g, x ∈ s := by aesop
example (s t u : Set α) : s ∩ (t ∪ u) = s ∩ t ∪ s ∩ u := by ext; aesop
example (s t u : Set α) : (s ∪ t) ∩ (s ∪ u) = s ∪ t ∩ u := by ext; aesop
example (s t u : Set α) : s \ (t ∪ u) = (s \ t) \ u := by ext; aesop
example (s t : Set α) (f : α → β) : f '' (s ∪ t) = f '' s ∪ f '' t := by ext; aesop
example (s t : Set α) : (sᶜ ∪ tᶜ)ᶜ = s ∩ t := by ext; aesop
example (xs ys : List ℕ) (x : ℕ) (h : x ∈ xs ++ ys) (h₁ : ∀ y ∈ xs, y < 5)
    (h₂ : ∀ y ∈ ys, y < 5) : x < 5 := by aesop
example (s : Finset ℕ) (h : ∀ x ∈ s, x ≠ 0) : 0 ∉ s := by aesop
example (s t : Finset ℕ) (h : ∀ x ∈ s, x ∈ t) (x : ℕ) (hx : x ∈ s ∪ t) : x ∈ t := by aesop

end Sets

/-! Inductive predicates and user rules -/

inductive Even' : ℕ → Prop
  | zero : Even' 0
  | add_two {n : ℕ} : Even' n → Even' (n + 2)

attribute [aesop safe constructors] Even'

@[aesop safe forward]
theorem Even'.of_add_two {n : ℕ} (h : Even' (n + 2)) : Even' n := by cases h; assumption

example : Even' 40 := by aesop
example : Even' 56 := by aesop
example (n : ℕ) (h : Even' n) : Even' (n + 20) := by aesop
example (n : ℕ) (h : Even' (n + 12)) : Even' n := by aesop

/-! `continuity`, `measurability`, `aesop_cat` -/

example : Continuous fun x : ℝ =>
    x ^ 2 + 3 * x + 1 + Real.sin x * x + Real.cos (x ^ 3) + Real.exp x * Real.sin x + x ^ 5 +
      7 * x ^ 4 + Real.cos x * Real.cos x + |x| := by continuity
example : Continuous fun x : ℝ =>
    Real.sin (Real.cos (x ^ 2)) + Real.exp (Real.sin x) * x ^ 3 + |x - 1| * |x + 1| +
      Real.cos (x * x + 2) * Real.sin (x - 3) := by continuity
example : Continuous fun p : ℝ × ℝ =>
    p.1 * p.2 + p.1 ^ 3 + Real.sin p.2 * Real.cos p.1 + |p.1 - p.2| + Real.exp (p.1 * p.2) := by
  continuity
example (f g : ℝ → ℝ) (hf : Continuous f) (hg : Continuous g) :
    Continuous fun x => f x * g x + f (g x) + g (f (x ^ 2)) * Real.sin (f x) := by continuity
example : Measurable fun x : ℝ => x ^ 2 + Real.exp x + Real.sin x * Real.cos x := by
  measurability
example (f : ℝ → ℝ) (hf : Measurable f) : Measurable fun x => f x + f (x ^ 2) * f (x + 1) := by
  measurability

open CategoryTheory in
example {C : Type} [Category C] {W X Y Z : C} (f : W ⟶ X) (g : X ⟶ Y) (h : Y ⟶ Z) :
    (f ≫ 𝟙 X ≫ g) ≫ h ≫ 𝟙 Z = 𝟙 W ≫ f ≫ g ≫ h := by aesop_cat

end AesopBench
