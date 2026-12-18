import Mathlib

theorem c00_t01 (a b : ℕ) : a + b = b + a := by omega

theorem c01_t02 (a b c : ℕ) : a * (b + c) = a * b + a * c := by ring

theorem c02_t03 (x : ℝ) (h : 0 < x) : 0 < x ^ 2 := by positivity

theorem c03_t04 (x y : ℝ) (h : x < y) : x < y + 1 := by linarith

theorem c04_t05 : (2 : ℝ) + 2 = 4 := by norm_num

theorem c05_t06 (n : ℕ) (h : n % 2 = 1) : n ≠ 0 := by omega

theorem c06_t07 (x : ℝ) : x ^ 2 - 2 * x + 1 ≥ 0 := by nlinarith [sq_nonneg (x - 1)]

theorem c07_t08 (s t : Set ℕ) : s ∩ t ⊆ s := Set.inter_subset_left

theorem c08_t09 (l : List ℕ) : (l ++ []).length = l.length := by simp

theorem c09_t10 (p q : Prop) (hp : p) (hq : q) : p ∧ q := ⟨hp, hq⟩

theorem c10_t11 (a b : ℤ) (h : a = b) : a + 1 = b + 1 := by rw [h]

theorem c11_t12 : Nat.Prime 97 := by norm_num

theorem c12_t13 (x : ℝ) (hx : 2 ≤ x) : 4 ≤ x ^ 2 := by nlinarith

theorem c13_t14 (a b : ℝ) (ha : 0 ≤ a) (hb : 0 ≤ b) : 0 ≤ a * b := mul_nonneg ha hb

theorem c14_t15 (f : ℕ → ℕ) (hf : ∀ n, f n = n + 1) : f 3 = 4 := by simp [hf]

theorem c15_t16 : (Finset.range 10).sum id = 45 := by decide

theorem c16_t17 (a : ℤ) : a ^ 2 ≥ 0 := by positivity

theorem c17_t18 (x y : ℝ) (h₁ : x + y = 10) (h₂ : x - y = 2) : x = 6 := by linarith

theorem c18_t19 (n : ℕ) : n * 2 % 2 = 0 := by omega

theorem c19_t20 (a b : ℚ) (h : a < b) : (a + b) / 2 < b := by linarith

theorem c20_t21 (x : ℝ) (h : x ^ 2 = 4) (hx : 0 < x) : x = 2 := by nlinarith [sq_nonneg (x - 2), sq_nonneg (x + 2)]

theorem c21_t22 (a b c : ℝ) : a * b * c = c * b * a := by ring

theorem c22_t23 (z : ℂ) : z + 0 = z := by simp

theorem c23_t24 (n : ℕ) (hn : 0 < n) : 1 ≤ n := hn

theorem c24_t25 (x : ℝ) : Real.cos x ^ 2 + Real.sin x ^ 2 = 1 := Real.cos_sq_add_sin_sq x

theorem c25_t26 (a b : ℕ) (h : a ≤ b) : a < b + 1 := by omega

theorem c26_t27 (x : ℝ) (h : 0 ≤ x) : Real.sqrt (x ^ 2) = x := Real.sqrt_sq h

theorem c27_t28 (l : List ℕ) : l.reverse.reverse = l := by simp

theorem c28_t29 (p : Prop) : p ∨ ¬p := em p

theorem c29_t30 (a b : ℝ) (hab : a < b) : ¬ (b < a) := by linarith

theorem c30_t31 (x : ℝ) (hx : 0 < x) : x / x = 1 := div_self (ne_of_gt hx)

theorem c31_t32 (m n : ℕ) (h : m ∣ n) (hn : n ∣ m) : m = n := Nat.dvd_antisymm h hn

theorem c32_t33 (a b : ℤ) : (a + b) ^ 2 = a ^ 2 + 2 * a * b + b ^ 2 := by ring

theorem c33_t34 (s : Finset ℕ) (h : s = {1, 2, 3}) : s.card = 3 := by subst h; rfl

theorem c34_t35 (x y : ℝ) (hx : 0 < x) (hy : 0 < y) : 0 < x * y + x := by positivity

theorem c35_t36 : (7 : ℤ) ∣ 49 := by norm_num

theorem c36_t37 (n : ℕ) : (n + 1).factorial = (n + 1) * n.factorial := Nat.factorial_succ n

theorem c37_t38 (a b : ℕ) (h₁ : a + b = 7) (h₂ : a = 3) : b = 4 := by omega

theorem c38_t39 (x : ℝ) (h : 3 * x + 2 = 11) : x = 3 := by linarith

theorem c39_t40 (f : ℝ → ℝ) (hf : ∀ x, f x = 2 * x) : f 5 = 10 := by rw [hf]; norm_num

theorem c40_t41 (A B : Set ℕ) (h : A ⊆ B) (x : ℕ) (hx : x ∈ A) : x ∈ B := h hx

theorem c41_t42 (a : ℝ) (h : a ^ 2 = 0) : a = 0 := by nlinarith [sq_nonneg a]

theorem c42_t43 (n : ℕ) (h : 3 ≤ n) : 9 ≤ n ^ 2 := by nlinarith

theorem c43_t44 (a b : ℝ) (h : a = 2 * b) (hb : b = 3) : a = 6 := by subst hb; linarith

theorem c44_t45 (q : ℚ) (h : 2 * q = 1) : q = 1 / 2 := by linarith

theorem c45_t46 : Real.sqrt 4 = 2 := by rw [show (4 : ℝ) = 2 ^ 2 by norm_num]; exact Real.sqrt_sq (by norm_num)

theorem c46_t47 (x : ℕ) (h : x + 3 = 5) : x = 2 := by omega

theorem c47_t48 (a b c : ℝ) (h₁ : a < b) (h₂ : b < c) : a < c := lt_trans h₁ h₂

theorem c48_t49 (s : Set ℝ) (hs : s = Set.Icc 0 1) : (1 / 2 : ℝ) ∈ s := by subst hs; constructor <;> norm_num

theorem c49_t50 (n : ℕ) : ∑ i ∈ Finset.range n, (2 * i + 1) = n ^ 2 := by induction n with | zero => simp | succ k ih => rw [Finset.sum_range_succ, ih]; ring

theorem c50_t51 (x y : ℤ) (h : x - y = 3) (h' : x + y = 7) : x = 5 := by omega

theorem c51_t52 (a : ℝ) (ha : 1 < a) : 0 < Real.log a := Real.log_pos ha

theorem c52_t53 (x : ℝ) : |x| ≥ 0 := abs_nonneg x

theorem c53_t54 (a b : ℝ) (h : |a - b| < 1) : a < b + 1 := by linarith [le_abs_self (a - b)]

theorem c54_t55 (n : ℕ) (hn : n % 4 = 3) : n % 2 = 1 := by omega

theorem c55_t56 (z : ℂ) (h : z = 1 + Complex.I) : z.re = 1 := by subst h; simp

theorem c56_t57 (x : ℝ) (hx : 0 < x) : Real.exp (Real.log x) = x := Real.exp_log hx

theorem c57_t58 (a b : ℕ) : Nat.gcd a b ∣ a := Nat.gcd_dvd_left a b

theorem c58_t59 (p q r : Prop) (hpq : p → q) (hqr : q → r) : p → r := fun hp => hqr (hpq hp)

theorem c59_t60 (x : ℝ) (h₀ : x ≠ 0) : x ^ 2 > 0 := by positivity

theorem c60_t01 (a b : ℕ) : a + b = b + a := by omega

theorem c61_t02 (a b c : ℕ) : a * (b + c) = a * b + a * c := by ring

theorem c62_t03 (x : ℝ) (h : 0 < x) : 0 < x ^ 2 := by positivity

theorem c63_t04 (x y : ℝ) (h : x < y) : x < y + 1 := by linarith

theorem c64_t05 : (2 : ℝ) + 2 = 4 := by norm_num

theorem c65_t06 (n : ℕ) (h : n % 2 = 1) : n ≠ 0 := by omega

theorem c66_t07 (x : ℝ) : x ^ 2 - 2 * x + 1 ≥ 0 := by nlinarith [sq_nonneg (x - 1)]

theorem c67_t08 (s t : Set ℕ) : s ∩ t ⊆ s := Set.inter_subset_left

theorem c68_t09 (l : List ℕ) : (l ++ []).length = l.length := by simp

theorem c69_t10 (p q : Prop) (hp : p) (hq : q) : p ∧ q := ⟨hp, hq⟩

theorem c70_t11 (a b : ℤ) (h : a = b) : a + 1 = b + 1 := by rw [h]

theorem c71_t12 : Nat.Prime 97 := by norm_num

theorem c72_t13 (x : ℝ) (hx : 2 ≤ x) : 4 ≤ x ^ 2 := by nlinarith

theorem c73_t14 (a b : ℝ) (ha : 0 ≤ a) (hb : 0 ≤ b) : 0 ≤ a * b := mul_nonneg ha hb

theorem c74_t15 (f : ℕ → ℕ) (hf : ∀ n, f n = n + 1) : f 3 = 4 := by simp [hf]

theorem c75_t16 : (Finset.range 10).sum id = 45 := by decide

theorem c76_t17 (a : ℤ) : a ^ 2 ≥ 0 := by positivity

theorem c77_t18 (x y : ℝ) (h₁ : x + y = 10) (h₂ : x - y = 2) : x = 6 := by linarith

theorem c78_t19 (n : ℕ) : n * 2 % 2 = 0 := by omega

theorem c79_t20 (a b : ℚ) (h : a < b) : (a + b) / 2 < b := by linarith

theorem c80_t21 (x : ℝ) (h : x ^ 2 = 4) (hx : 0 < x) : x = 2 := by nlinarith [sq_nonneg (x - 2), sq_nonneg (x + 2)]

theorem c81_t22 (a b c : ℝ) : a * b * c = c * b * a := by ring

theorem c82_t23 (z : ℂ) : z + 0 = z := by simp

theorem c83_t24 (n : ℕ) (hn : 0 < n) : 1 ≤ n := hn

theorem c84_t25 (x : ℝ) : Real.cos x ^ 2 + Real.sin x ^ 2 = 1 := Real.cos_sq_add_sin_sq x

theorem c85_t26 (a b : ℕ) (h : a ≤ b) : a < b + 1 := by omega

theorem c86_t27 (x : ℝ) (h : 0 ≤ x) : Real.sqrt (x ^ 2) = x := Real.sqrt_sq h

theorem c87_t28 (l : List ℕ) : l.reverse.reverse = l := by simp

theorem c88_t29 (p : Prop) : p ∨ ¬p := em p

theorem c89_t30 (a b : ℝ) (hab : a < b) : ¬ (b < a) := by linarith

theorem c90_t31 (x : ℝ) (hx : 0 < x) : x / x = 1 := div_self (ne_of_gt hx)

theorem c91_t32 (m n : ℕ) (h : m ∣ n) (hn : n ∣ m) : m = n := Nat.dvd_antisymm h hn

theorem c92_t33 (a b : ℤ) : (a + b) ^ 2 = a ^ 2 + 2 * a * b + b ^ 2 := by ring

theorem c93_t34 (s : Finset ℕ) (h : s = {1, 2, 3}) : s.card = 3 := by subst h; rfl

theorem c94_t35 (x y : ℝ) (hx : 0 < x) (hy : 0 < y) : 0 < x * y + x := by positivity

theorem c95_t36 : (7 : ℤ) ∣ 49 := by norm_num

theorem c96_t37 (n : ℕ) : (n + 1).factorial = (n + 1) * n.factorial := Nat.factorial_succ n

theorem c97_t38 (a b : ℕ) (h₁ : a + b = 7) (h₂ : a = 3) : b = 4 := by omega

theorem c98_t39 (x : ℝ) (h : 3 * x + 2 = 11) : x = 3 := by linarith

theorem c99_t40 (f : ℝ → ℝ) (hf : ∀ x, f x = 2 * x) : f 5 = 10 := by rw [hf]; norm_num
