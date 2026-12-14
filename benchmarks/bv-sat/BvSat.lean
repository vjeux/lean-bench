import Std.Tactic.BVDecide

/-!
# bv_decide — hard UNSAT SAT solving

Isolates the SAT-solving search phase of `bv_decide` (CaDiCaL vs Kissat / parallel seed portfolio)
on harder UNSAT bit-vector and combinatorial formulas: LNSym 64-bit wraparound inequalities,
nonlinear bit-vector multiplication & shift identities, and pigeonhole UNSAT.
-/

set_option Elab.async false
set_option maxHeartbeats 0

namespace HardInequality

variable (a1 a2 b1 b2 c1 c2 a b c d k n addr : BitVec 64)

theorem lnsym_wrap_1 :
    n < 18446744073709551615#64 - k →
    ((a + k - a < a + k + 1#64 - a ∧ a + k - a < a + k + 1#64 + n - a) ∧
        a + k + 1#64 + n - (a + k + 1#64) < a - (a + k + 1#64)) ∧
      a + k + 1#64 + n - (a + k + 1#64) < a + k - (a + k + 1#64) := by
  bv_decide (config := { timeout := 120 })

theorem lnsym_wrap_2 :
    a2 - a1 < b1 - a1 → a2 - a1 < b2 - a1 →
    b2 - b1 < a1 - b1 → b2 - b1 < a2 - b1 →
    b2 - b1 = 18446744073709551615#64 ∨ c2 - b1 ≤ b2 - b1 ∧ c1 - b1 ≤ c2 - b1 →
    ((a2 - a1 < c1 - a1 ∧ a2 - a1 < c2 - a1)
    ∧ c2 - c1 < a1 - c1)
    ∧ c2 - c1 < a2 - c1 := by
  bv_decide (config := { timeout := 120 })

end HardInequality

namespace HardMul

/-- From lean4 tests/elab_bench/bv_decide_mul.lean (InstCombine shift-mul). -/
theorem bitvec_InstCombineShift__351 (X C1 C2 : BitVec 10) :
    (X * C1) <<< C2 = X * (C1 <<< C2) := by
  bv_decide (config := { timeout := 120 })

theorem mul_comm_8 (x y : BitVec 8) : x * y = y * x := by
  bv_decide (config := { timeout := 120 })

theorem mul_distrib_6 (x y z : BitVec 6) : x * (y + z) = x * y + x * z := by
  bv_decide (config := { timeout := 120 })

theorem sq_diff_6 (x y : BitVec 6) : (x + y) * (x - y) = x * x - y * y := by
  bv_decide (config := { timeout := 120 })

theorem mul_assoc_6 (x y z : BitVec 6) : (x * y) * z = x * (y * z) := by
  bv_decide (config := { timeout := 120 })

end HardMul

namespace Pigeonhole

/-- PHP(7, 6): 7 pigeons into 6 holes (`< 6`) must collide. -/
theorem php_7_6 (p0 p1 p2 p3 p4 p5 p6 : BitVec 3)
    (h0 : p0 < 6#3) (h1 : p1 < 6#3) (h2 : p2 < 6#3) (h3 : p3 < 6#3)
    (h4 : p4 < 6#3) (h5 : p5 < 6#3) (h6 : p6 < 6#3) :
    p0 = p1 ∨ p0 = p2 ∨ p0 = p3 ∨ p0 = p4 ∨ p0 = p5 ∨ p0 = p6 ∨
    p1 = p2 ∨ p1 = p3 ∨ p1 = p4 ∨ p1 = p5 ∨ p1 = p6 ∨
    p2 = p3 ∨ p2 = p4 ∨ p2 = p5 ∨ p2 = p6 ∨
    p3 = p4 ∨ p3 = p5 ∨ p3 = p6 ∨
    p4 = p5 ∨ p4 = p6 ∨
    p5 = p6 := by
  bv_decide (config := { timeout := 120 })

end Pigeonhole
