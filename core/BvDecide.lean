import Std.Tactic.BVDecide

/-!
# bv_decide

Stresses `bv_decide`, the bit-vector decision procedure: normalization with the `bv_normalize`
simp set, bit-blasting to an and-inverter graph, CNF generation, the external SAT solver
(CaDiCaL, shipped with the toolchain) producing an LRAT certificate, and checking that
certificate by evaluation of a reflection proof (the checker runs as compiled code through
`Lean.ofReduceBool`).

The problems are from `tests/elab_bench` in the Lean 4 repository (v4.35.0; Copyright (c) the
Lean FRO and Lean 4 contributors, Apache License 2.0): `bv_decide_inequality.lean` (from LNSym),
`bv_decide_realworld.lean` (popcount and parity from LNSym) and `bv_decide_mul.lean`.
-/

set_option Elab.async false
set_option maxHeartbeats 0

namespace Inequality


/-! Smaller real-world problems taken from https://github.com/leanprover/LNSym,
which previously had a bad interaction with the normalization pass -/

variable (a1 a2 b1 b2 a b c d k n : BitVec 64)

example :
  (!decide (b1 - a1 ≤ a2 - a1) && !decide (b2 - a1 ≤ a2 - a1) && !decide (a1 - b1 ≤ b2 - b1) &&
    !decide (a2 - b1 ≤ b2 - b1)) =
  (!decide (a1 - b1 ≤ b2 - b1) && !decide (a2 - b1 ≤ b2 - b1) && !decide (b1 - a1 ≤ a2 - a1) &&
    !decide (b2 - a1 ≤ a2 - a1)) := by
  bv_decide

example :
    a2 - a1 < b1 - a1
    → a2 - a1 < b2 - a1
    → b2 - b1 < a1 - b1
    → b2 - b1 < a2 - b1
    → ¬a1 = b1 := by
  bv_decide

example : ¬a = b ↔ 0#64 < b - a ∧ 0#64 < a - b := by
  bv_decide

example :
    b - a < c - a → b - a < d - a → d - c < a - c → d - c < b - c
    → (0#64 < c - a ∧ 0#64 < d - a) ∧ d - c < a - c := by
  bv_decide

example :
    n < 18446744073709551615#64 - k →
    ((a + k - a < a + k + 1#64 - a ∧ a + k - a < a + k + 1#64 + n - a) ∧
        a + k + 1#64 + n - (a + k + 1#64) < a - (a + k + 1#64)) ∧
      a + k + 1#64 + n - (a + k + 1#64) < a + k - (a + k + 1#64) := by
  bv_decide (config := { timeout := 120 })

example :
    n < 18446744073709551615 →
    (0#64 < addr + 1#64 - addr ∧ 0#64 < addr + 1#64 + n - addr)
    ∧ addr + 1#64 + n - (addr + 1#64) < addr - (addr + 1#64) := by
  bv_decide

example :
    a2 - a1 < b1 - a1 → a2 - a1 < b2 - a1 →
    b2 - b1 < a1 - b1 → b2 - b1 < a2 - b1 →
    b2 - b1 = 18446744073709551615#64 ∨ c2 - b1 ≤ b2 - b1 ∧ c1 - b1 ≤ c2 - b1 →
    ((a2 - a1 < c1 - a1 ∧ a2 - a1 < c2 - a1)
    ∧ c2 - c1 < a1 - c1)
    ∧ c2 - c1 < a2 - c1 := by
  bv_decide (config := { timeout := 120 })

end Inequality

namespace RealWorld


-- two hard problems from: https://github.com/leanprover/LNSym/pull/85
notation:50 x " >>>ᵤ " y => BitVec.ushiftRight x y

def popcount32_spec_rec (i : Nat) (x : BitVec 32) : (BitVec 32) :=
  match i with
  | 0 => 0#32
  | i' + 1 =>
    let bit_idx := BitVec.extractLsb i' i' x
    let bv_idx := (BitVec.zeroExtend 32 bit_idx)
    (bv_idx + (popcount32_spec_rec i' x))

def popcount32_spec (x : BitVec 32) : BitVec 32 :=
  popcount32_spec_rec 32 x

def popcount32_impl (x : BitVec 32) : BitVec 32 :=
  let x' := x - ((x >>>ᵤ 1) &&& 0x55555555#32)
  let x'' := (x' &&& 0x33333333#32) + ((x' >>>ᵤ 2) &&& 0x33333333#32)
  ((x'' + (x'' >>>ᵤ 4) &&& 0x0f0f0f0f#32) * 0x01010101#32) >>>ᵤ 24

theorem popcount32_correct (x : BitVec 32) :
  (popcount32_spec x) = (popcount32_impl x) := by
  dsimp only [popcount32_spec_rec, popcount32_spec, popcount32_impl]
  bv_decide

def parity32_spec_rec (i : Nat) (x : BitVec 32) : Bool :=
  match i with
  | 0 => false
  | i' + 1 =>
    let bit_idx := BitVec.getLsbD x i'
    bit_idx ^^ (parity32_spec_rec i' x)

def parity32_spec (x : BitVec 32) : Bool :=
  parity32_spec_rec 32 x

def parity32_impl (x : BitVec 32) : BitVec 32 :=
  let x1 := x ^^^ (x >>> 16)
  let x2 := x1 ^^^ (x1 >>> 8)
  let x3 := x2 ^^^ (x2 >>> 4)
  let x4 := x3 &&& 0x0000000f#32
  (0x00006996#32 >>> x4) &&& 1#32

theorem parity32_correct (x : BitVec 32) :
    (parity32_spec x) = ((parity32_impl x).getLsbD 0) := by
  dsimp only [parity32_spec, parity32_impl, parity32_spec_rec]
  bv_decide

end RealWorld

namespace Mul


theorem bitvec_InstCombineShift__351 :
    ∀ (X C1 C2 : BitVec 10), (X * C1) <<< C2 = X * (C1 <<< C2) := by
  intros
  bv_decide

end Mul
