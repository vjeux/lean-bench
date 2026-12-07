/-!
# omega

Stresses `omega`, the decision procedure for linear arithmetic over `Int` and `Nat`:
Fourier-Motzkin variable elimination, case splits on truncated subtraction, `min`/`max`,
`natAbs`, `/` and `%` by literals, and `bv_omega` on a goal with large `BitVec`
hypotheses that produces a big proof term.

`memcpy_extracted_2` is `tests/elab_bench/big_omega.lean` and `Hollom` is
`tests/elab_bench/omega_stress.lean` (by Bhavik Mehta, from the Lean Zulip) in the Lean 4
repository (v4.35.0; Copyright (c) the Lean FRO and Lean 4 contributors, Apache License 2.0),
with unused hypotheses renamed with a leading `_` and `Hollom.test` marked `@[reducible]` (both
only silence linter warnings); the rest is new.
-/

set_option Elab.async false
set_option maxHeartbeats 0

namespace BigOmega

theorem memcpy_extracted_2 (six0 s0x0 : BitVec 64)
(h_six0_nonzero : six0 ≠ 0)
(h_s0x1 : s0x1 + 16#64 * (s0x0 - six0) + 16#64 = s0x1 + 16#64 * (s0x0 - (six0 - 1#64)))
(h_s0x2 : s0x2 + 16#64 * (s0x0 - six0) + 16#64 = s0x2 + 16#64 * (s0x0 - (six0 - 1#64)))
(h_assert_1 : six0 ≤ s0x0)
(_h_assert_3 : six1 = s0x1 + 16#64 * (s0x0 - six0))
(h_assert_4 : six2 = s0x2 + 16#64 * (s0x0 - six0))
(n : Nat)
(addr : BitVec 64)
(_h_le : (s0x0 - (six0 - 1#64)).toNat ≤ s0x0.toNat)
(h_upper_bound : addr.toNat + n ≤ 2 ^ 64)
(h_upper_bound₂ : s0x2.toNat + s0x0.toNat * 16 ≤ 2 ^ 64)
(_h_upper_bound₃ : s0x2.toNat + (16#64 * (s0x0 - (six0 - 1#64))).toNat ≤ 2 ^ 64)
(h_width_lt : (16#64).toNat * (s0x0 - (six0 - 1#64)).toNat < 2 ^ 64)
(_hmemSeparate_omega : s0x1.toNat + s0x0.toNat * 16 ≤ 2 ^ 64 ∧
  s0x2.toNat + s0x0.toNat * 16 ≤ 2 ^ 64 ∧
    (s0x1.toNat + s0x0.toNat * 16 ≤ s0x2.toNat ∨ s0x1.toNat ≥ s0x2.toNat + s0x0.toNat * 16))
(_hmemLegal_omega : s0x1.toNat + s0x0.toNat * 16 ≤ 2 ^ 64)
(_hmemLegal_omega : s0x2.toNat + s0x0.toNat * 16 ≤ 2 ^ 64)
(hmemSeparate_omega : s0x2.toNat + 16 % 2 ^ 64 * ((2 ^ 64 - (2 ^ 64 - 1 % 2 ^ 64 + six0.toNat) % 2 ^ 64 + s0x0.toNat) % 2 ^ 64) % 2 ^ 64 ≤
    2 ^ 64 ∧
  addr.toNat + n ≤ 2 ^ 64 ∧
    (s0x2.toNat +
          16 % 2 ^ 64 * ((2 ^ 64 - (2 ^ 64 - 1 % 2 ^ 64 + six0.toNat) % 2 ^ 64 + s0x0.toNat) % 2 ^ 64) % 2 ^ 64 ≤
        addr.toNat ∨
      s0x2.toNat ≥ addr.toNat + n))
(_hmemLegal_omega : s0x2.toNat + 16 % 2 ^ 64 * ((2 ^ 64 - (2 ^ 64 - 1 % 2 ^ 64 + six0.toNat) % 2 ^ 64 + s0x0.toNat) % 2 ^ 64) % 2 ^ 64 ≤
  2 ^ 64)
(_hmemLegal_omega : addr.toNat + n ≤ 2 ^ 64) :
 s0x2.toNat + (16#64 * (s0x0 - six0)).toNat ≤ 2 ^ 64 ∧
  addr.toNat + n ≤ 2 ^ 64 ∧
    (s0x2.toNat + (16#64 * (s0x0 - six0)).toNat ≤ addr.toNat ∨ s0x2.toNat ≥ addr.toNat + n) := by
    bv_omega

end BigOmega

namespace Hollom

def Hollom : Type := Nat × Nat × Nat

def ofHollom : Hollom → Nat × Nat × Nat := id

inductive HollomOrder : Nat × Nat × Nat → Nat × Nat × Nat → Prop
  | twice {x y n u v m : Nat} : m + 2 ≤ n → HollomOrder (x, y, n) (u, v, m)
  | within {x y u v m : Nat} : x ≤ u → y ≤ v → HollomOrder (x, y, m) (u, v, m)
  | next_min {x y u v m : Nat} : min x y + 1 ≤ min u v → HollomOrder (x, y, m + 1) (u, v, m)
  | next_add {x y u v m : Nat} : x + y ≤ 2 * (u + v) → HollomOrder (x, y, m + 1) (u, v, m)

class Preorder (α : Type) extends LE α, LT α where
  le_refl : ∀ a : α, a ≤ a
  le_trans : ∀ a b c : α, a ≤ b → b ≤ c → a ≤ c
  lt := fun a b => a ≤ b ∧ ¬b ≤ a
  lt_iff_le_not_le : ∀ a b : α, a < b ↔ a ≤ b ∧ ¬b ≤ a := by intros; rfl

class PartialOrder (α : Type) extends Preorder α where
  le_antisymm : ∀ a b : α, a ≤ b → b ≤ a → a = b

@[reducible] def test : PartialOrder Hollom where
  le x y := HollomOrder (ofHollom x) (ofHollom y)
  le_refl x := .within (Nat.le_refl _) (Nat.le_refl _)
  le_trans
  | _, _, _, .twice _, .twice _ => .twice (by omega)
  | _, _, _, .twice _, .within _ _ => .twice (by omega)
  | _, _, _, .twice _, .next_min _ => .twice (by omega)
  | _, _, _, .twice _, .next_add _ => .twice (by omega)
  | _, _, _, .within _ _, .twice _ => .twice (by omega)
  | _, _, _, .within _ _, .within _ _ => .within (by omega) (by omega)
  | _, _, _, .within _ _, .next_min _ => .next_min (by omega)
  | _, _, _, .within _ _, .next_add _ => .next_add (by omega)
  | _, _, _, .next_min _, .twice _ => .twice (by omega)
  | _, _, _, .next_min _, .within _ _ => .next_min (by omega)
  | _, _, _, .next_min _, .next_min _ => .twice (by omega)
  | _, _, _, .next_min _, .next_add _ => .twice (by omega)
  | _, _, _, .next_add _, .twice _ => .twice (by omega)
  | _, _, _, .next_add _, .within _ _ => .next_add (by omega)
  | _, _, _, .next_add _, .next_min _ => .twice (by omega)
  | _, _, _, .next_add _, .next_add _ => .twice (by omega)
  le_antisymm
  | _, _, .twice _, .twice _ => by omega
  | _, (_, _, _), .twice _, .within _ _ => by omega
  | _, _, .twice _, .next_min _ => by omega
  | _, _, .twice _, .next_add _ => by omega
  | _, _, .within _ _, .twice _ => by omega
  | _, _, .within _ _, .within _ _ => by congr 3 <;> omega
  | _, _, .next_min _, .twice _ => by omega
  | _, _, .next_add _, .twice _ => by omega

end Hollom

namespace Elimination

/-- Fourier-Motzkin with many variables; most hypotheses are irrelevant. -/
theorem fm_8 (a b c d e f g h : Int)
    (h1 : 3 * a + 2 * b - c ≤ 7) (h2 : 2 * b + 5 * c - 3 * d ≤ 11) (h3 : 4 * d - e + 2 * f ≤ 9)
    (h4 : 5 * e + f - 2 * g ≤ 13) (h5 : 3 * g - 2 * h + a ≤ 8) (h6 : 2 * h + 3 * a - b ≤ 10)
    (_h7 : a + b + c + d + e + f + g + h ≥ 30) (_h8 : a ≥ 0) (_h9 : b ≥ 0) (h10 : c ≥ 0)
    (_h11 : d ≥ 0) (_h12 : e ≥ 0) (h13 : f ≥ 0) (_h14 : g ≥ 0) (_h15 : h ≥ 0)
    (_h16 : a - c + e - g ≤ 2) (_h17 : b - d + f - h ≤ 3) : 4 * a + 7 * b ≤ 90 := by
  omega

/-- Tight bounds whose rational relaxation is feasible only in a thin strip. -/
theorem tight (x y : Int) (h1 : 2 ≤ 3 * x - 7 * y) (h2 : 3 * x - 7 * y ≤ 3)
    (h3 : 5 ≤ 11 * x + 13 * y) (h4 : 11 * x + 13 * y ≤ 6) : False := by
  omega

/-- `x11 > (3/2)^11 * x0` with `x0 ≥ 1`. -/
theorem growth_12 (x0 x1 x2 x3 x4 x5 x6 x7 x8 x9 x10 x11 : Int)
    (h0 : 3 * x0 < 2 * x1) (h1 : 3 * x1 < 2 * x2) (h2 : 3 * x2 < 2 * x3) (h3 : 3 * x3 < 2 * x4)
    (h4 : 3 * x4 < 2 * x5) (h5 : 3 * x5 < 2 * x6) (h6 : 3 * x6 < 2 * x7) (h7 : 3 * x7 < 2 * x8)
    (h8 : 3 * x8 < 2 * x9) (h9 : 3 * x9 < 2 * x10) (h10 : 3 * x10 < 2 * x11)
    (hp : 0 < x0) (hq : x11 < 80) : False := by
  omega

end Elimination

namespace Splits

theorem sub_chain (a b c d e f g h : Nat) :
    a - b - c - d - e - f - g - h + (b + c + d + e + f + g + h) ≥ a := by
  omega

/-- Each truncated subtraction and each `min`/`max` is a case split. -/
theorem sub_abs_4 (a b c d e f g h : Nat) :
    (a - b) + (b - a) + (c - d) + (d - c) + (e - f) + (f - e) + (g - h) + (h - g) =
      max a b - min a b + (max c d - min c d) + (max e f - min e f) + (max g h - min g h) := by
  omega

theorem min_max (a b c d : Int) :
    max (min a b) (min c d) ≤ min (max a c) (max b d) := by
  omega

theorem min_max_6 (a b c d e f : Int) :
    min (min (max a b) (max c d)) (max e f) ≤ max (max (min a c) (min b d)) (max e f) ∨
      min a (min c e) ≤ f := by
  omega

theorem abs_tri (a b c : Int) : (a - c).natAbs ≤ (a - b).natAbs + (b - c).natAbs := by
  omega

theorem div_mod (x : Nat) : x / 2 + x / 3 + x / 7 + x % 5 ≤ x + 4 := by
  omega

theorem div_mod_2 (x y : Int) (_h : 0 ≤ x) (_h2 : 0 ≤ y) :
    (x + y) / 6 ≤ x / 6 + y / 6 + 1 ∧ x / 6 + y / 6 ≤ (x + y) / 6 := by
  omega

theorem mod_cases (n : Nat) : n % 4 = 0 ∨ n % 4 = 1 ∨ n % 4 = 2 ∨ n % 4 = 3 := by
  omega

theorem mod_sum (a b c : Nat) (ha : a % 12 = 5) (hb : b % 12 = 7) (hc : c % 6 = 4) :
    (a + b + 2 * c) % 12 = 8 := by
  omega

theorem ite_sub (a b : Nat) : (if a ≤ b then b - a else a - b) = max a b - min a b := by
  split <;> omega

theorem disj (x y z : Int) (_h1 : x < y ∨ y < z) (_h2 : y < x ∨ z < y) (h3 : x < z ∨ z < x)
    (h4 : x + y + z = 0) (h5 : x * 2 ≠ y) : x ≠ z := by
  omega

end Splits
