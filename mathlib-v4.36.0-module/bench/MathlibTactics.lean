module

public import Mathlib

@[expose] public section

/-!
# Mathlib tactics

Stresses the everyday automation of Mathlib: `ring` (normal forms in commutative rings),
`linarith` and `nlinarith` (Positivstellensatz certificates found by the simplex method),
`norm_num` (numerals, primality, real arithmetic), `positivity`, `field_simp` and `gcongr`.
Like Aesop, these tactics are part of Mathlib, so their code runs in the interpreter.
-/

set_option Elab.async false
set_option maxHeartbeats 0

namespace TacticsBench

/-! `ring` -/

example (a b c d : ℚ) :
    (a + b + c + d) ^ 8 = ((a + b) + (c + d)) ^ 4 * ((a + c) + (b + d)) ^ 4 := by ring

example (a b c d e : ℚ) :
    (a + b + c + d + e) ^ 6 = ((a + b + c) + (d + e)) ^ 3 * ((a + e) + (b + c + d)) ^ 3 := by ring

example (a b c d e f g h : ℤ) :
    (a ^ 2 + b ^ 2 + c ^ 2 + d ^ 2) * (e ^ 2 + f ^ 2 + g ^ 2 + h ^ 2) =
      (a * e - b * f - c * g - d * h) ^ 2 + (a * f + b * e + c * h - d * g) ^ 2 +
      (a * g - b * h + c * e + d * f) ^ 2 + (a * h + b * g - c * f + d * e) ^ 2 := by ring

example (x y z : ℝ) : (x - y) ^ 4 * (y - z) ^ 4 * (z - x) ^ 4 =
    ((x - y) * (y - z) * (z - x)) ^ 2 * ((x - y) * (y - z) * (z - x)) ^ 2 := by ring

example (x y : ℝ) : (x - y) ^ 12 = (x - y) ^ 5 * (x - y) ^ 7 := by ring

example (a b c : ℝ) :
    (a ^ 2 + b ^ 2 + c ^ 2) ^ 3 = (a ^ 2 + b ^ 2 + c ^ 2) * (a ^ 4 + b ^ 4 + c ^ 4 +
      2 * a ^ 2 * b ^ 2 + 2 * b ^ 2 * c ^ 2 + 2 * c ^ 2 * a ^ 2) := by ring

example (a b c d e f : ℚ) :
    (a + b + c + d + e + f) ^ 5 =
      ((a + b + c) + (d + e + f)) ^ 2 * ((a + d) + (b + e) + (c + f)) ^ 3 := by ring

example (x y z : ℚ) : (x + y + z) ^ 10 = ((x + y + z) ^ 5) ^ 2 := by ring

example (a b : ℝ) : ((a + b) / 2) ^ 8 = (a + b) ^ 8 / 256 := by ring

example (a b c d : ℤ) : (a * b + c * d) ^ 4 - (a * b - c * d) ^ 4 =
    8 * a * b * c * d * ((a * b) ^ 2 + (c * d) ^ 2) := by ring

example (x : ℚ) : (x ^ 2 + x + 1) ^ 6 * (x - 1) ^ 6 = (x ^ 3 - 1) ^ 6 := by ring

example (n : ℕ) (a b : ℤ) : (a + b) ^ (n + 2) = (a + b) ^ n * (a ^ 2 + 2 * a * b + b ^ 2) := by
  ring

/-! `linarith` and `nlinarith` -/

example (x y z w : ℚ) (h₁ : 3 * x + 2 * y - z ≤ 7) (h₂ : 2 * y + 5 * z - 3 * w ≤ 11)
    (h₃ : 4 * w - x + 2 * z ≤ 9) (h₄ : x ≥ 0) (_h₅ : y ≥ 0) (_h₆ : z ≥ 0) (_h₇ : w ≥ 0)
    (_h₈ : x + y + z + w ≥ 3) : 3 * x + 8 * y + 7 * z + 2 * w ≤ 60 := by linarith

example (x₁ x₂ x₃ x₄ x₅ x₆ x₇ x₈ : ℚ) (h₁ : x₁ + x₂ ≤ 3) (_h₂ : x₂ + x₃ ≤ 4) (h₃ : x₃ + x₄ ≤ 5)
    (_h₄ : x₄ + x₅ ≤ 6) (h₅ : x₅ + x₆ ≤ 7) (_h₆ : x₆ + x₇ ≤ 8) (h₇ : x₇ + x₈ ≤ 9)
    (_h₈ : x₈ + x₁ ≤ 10) (_h₉ : x₁ ≥ 0) (_h₁₀ : x₂ ≥ 0) (_h₁₁ : x₃ ≥ 0) (_h₁₂ : x₄ ≥ 0)
    (_h₁₃ : x₅ ≥ 0) (_h₁₄ : x₆ ≥ 0) (_h₁₅ : x₇ ≥ 0) (_h₁₆ : x₈ ≥ 0) :
    x₁ + x₂ + x₃ + x₄ + x₅ + x₆ + x₇ + x₈ ≤ 26 := by linarith

example (a b c d e : ℝ) (h₁ : a < b) (h₂ : b < c) (h₃ : c < d) (h₄ : d < e)
    (h₅ : 2 * a + 3 * e < 10) (_h₆ : a + b + c + d + e > 4) : a < 2 := by linarith

example (a b c : ℝ) : a * b + b * c + c * a ≤ a ^ 2 + b ^ 2 + c ^ 2 := by
  nlinarith [sq_nonneg (a - b), sq_nonneg (b - c), sq_nonneg (c - a)]

example (x y : ℝ) (_hx : 0 ≤ x) (_hy : 0 ≤ y) (h : x ^ 2 + y ^ 2 = 2) : x + y ≤ 2 := by
  nlinarith [sq_nonneg (x - y), sq_nonneg (x + y - 2)]

example (a b c : ℝ) (ha : 0 < a) (hb : 0 < b) (hc : 0 < c) :
    (a + b) * (b + c) * (c + a) ≥ 8 * a * b * c := by
  nlinarith [mul_pos ha hb, mul_pos hb hc, mul_pos hc ha, sq_nonneg (a - b), sq_nonneg (b - c),
    sq_nonneg (c - a), mul_pos (mul_pos ha hb) hc]

example (a b c d : ℝ) (_ha : 0 ≤ a) (_hb : 0 ≤ b) (_hc : 0 ≤ c) (_hd : 0 ≤ d) :
    (a + b + c + d) ^ 2 ≤ 4 * (a ^ 2 + b ^ 2 + c ^ 2 + d ^ 2) := by
  nlinarith [sq_nonneg (a - b), sq_nonneg (a - c), sq_nonneg (a - d), sq_nonneg (b - c),
    sq_nonneg (b - d), sq_nonneg (c - d)]

example (x y z : ℝ) (h : x + y + z = 3) : x * y + y * z + z * x ≤ 3 := by
  nlinarith [sq_nonneg (x - y), sq_nonneg (y - z), sq_nonneg (z - x)]

example (a b c : ℝ) (ha : 0 ≤ a) (hb : 0 ≤ b) (hc : 0 ≤ c) :
    a ^ 3 + b ^ 3 + c ^ 3 ≥ a ^ 2 * b + b ^ 2 * c + c ^ 2 * a := by
  nlinarith [sq_nonneg (a - b), sq_nonneg (b - c), sq_nonneg (c - a), mul_nonneg ha hb,
    mul_nonneg hb hc, mul_nonneg hc ha, mul_nonneg (mul_nonneg ha hb) hc]

example (x y : ℝ) (h₁ : x ^ 2 + y ^ 2 ≤ 1) : x + y ≤ 2 := by
  nlinarith [sq_nonneg (x - y), sq_nonneg (x + y)]

example (a b : ℝ) (ha : 0 < a) (hb : 0 < b) : a / b + b / a ≥ 2 := by
  rw [ge_iff_le, div_add_div _ _ (ne_of_gt hb) (ne_of_gt ha), le_div_iff₀ (by positivity)]
  nlinarith [sq_nonneg (a - b)]

/-! `norm_num` -/

example : Nat.Prime 104729 := by norm_num
example : Nat.Prime 999983 := by norm_num
example : Nat.Prime 1000003 := by norm_num
example : ¬ Nat.Prime 1000001 := by norm_num
example : (2 : ℝ) ^ 20 - 1 = 1048575 := by norm_num
example : (123456789 : ℚ) / 987654321 < 1 / 8 := by norm_num
example : (3.14159 : ℝ) < 22 / 7 := by norm_num
example : Nat.gcd 1234567890 9876543210 = 90 := by norm_num
example : (17 : ℤ) ^ 13 % 1000 = 937 := by norm_num
example : (1 : ℝ) / 2 + 1 / 3 + 1 / 4 + 1 / 5 + 1 / 6 + 1 / 7 = 223 / 140 := by norm_num

example : (∑ i ∈ Finset.range 30, (1 : ℚ) / (i + 1)) < 4 := by
  simp only [Finset.sum_range_succ, Finset.sum_range_zero]; norm_num

/-! `positivity` -/

example (x y : ℝ) (hx : 0 < x) : 0 < x ^ 3 + Real.exp y + Real.sqrt x * x + |y| + 1 := by
  positivity
example (a b c : ℝ) (ha : 0 < a) (hb : 0 < b) :
    0 < a * b / (a + b) + c ^ 2 * Real.exp c + a ^ 4 + 1 / (b ^ 2 + 1) := by positivity
example (x : ℝ) (n : ℕ) : 0 ≤ (x ^ n) ^ 2 + Real.exp x + |x| * x ^ 2 := by positivity
example (a b : ℝ) (hb : 0 < b) : 0 < Real.exp a * b ^ 7 / (Real.sqrt b + 3) + 2 := by positivity

/-! `field_simp` -/

example (a b c d : ℝ) (hb : b ≠ 0) (hd : d ≠ 0) : a / b + c / d = (a * d + b * c) / (b * d) := by
  field_simp

example (x y : ℝ) (hx : x ≠ 0) (hy : y ≠ 0) : 1 / x + 1 / y = (x + y) / (x * y) := by
  field_simp; ring

example (x : ℝ) (hx : x ≠ 0) (hx1 : x + 1 ≠ 0) (hx2 : x + 2 ≠ 0) :
    1 / x - 2 / (x + 1) + 1 / (x + 2) = 2 / (x * (x + 1) * (x + 2)) := by
  field_simp; ring

example (a b : ℚ) (ha : a ≠ 0) (hb : b ≠ 0) (hab : a ≠ b) :
    (a ^ 2 - b ^ 2) / (a - b) / (a * b) = 1 / b + 1 / a := by
  have h : a - b ≠ 0 := sub_ne_zero.mpr hab
  field_simp; ring

/-! `gcongr` -/

example (x y : ℝ) (h : x ≤ y) (n : ℕ) : x + 2 ^ n ≤ y + 2 ^ n := by gcongr

example (a b c d : ℝ) (h₁ : a ≤ b) (h₂ : c ≤ d) (hc : 0 ≤ c) (hb : 0 ≤ b) :
    a * c ≤ b * d := by gcongr

example (a b : ℕ) (h : a ≤ b) : ∑ i ∈ Finset.range a, i ^ 2 ≤ ∑ i ∈ Finset.range b, i ^ 2 := by
  gcongr

end TacticsBench
