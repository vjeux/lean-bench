module

public import Mathlib

@[expose] public section

/-!
# Mathlib startup

Stresses what every file that imports Mathlib pays before doing any real work: importing all of
Mathlib (reading and memory-mapping thousands of `.olean` files, building the environment and
its extensions), then the first use of common tactics on trivial goals, which initializes their
state (simp sets and discrimination trees, instance indices) and loads their code into the
interpreter.
-/

example (a b : ℕ) : a + b = b + a := by simp [Nat.add_comm]

example (x : ℝ) (h : 0 < x) : 0 < x ^ 2 + x := by positivity

example (a b : ℚ) : (a + b) ^ 2 = a ^ 2 + 2 * a * b + b ^ 2 := by ring

example (x y : ℤ) (h₁ : x < y) (h₂ : y < 3) : x < 3 := by linarith

example : (17 : ℝ) / 4 > 4 := by norm_num

example (s : Set ℕ) (h : 3 ∈ s) : ∃ x, x ∈ s := by aesop

example : Nat.Prime 97 := by norm_num

example (f : ℕ → ℕ) (hf : StrictMono f) : f 1 < f 2 := hf (by norm_num)

example (x : ℝ) : Real.cos x ^ 2 + Real.sin x ^ 2 = 1 := by rw [add_comm]; exact Real.sin_sq_add_cos_sq x
