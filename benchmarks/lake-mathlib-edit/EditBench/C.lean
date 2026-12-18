import EditBench.B
import Mathlib.Data.Nat.Prime.Basic

theorem editBench_c : Nat.Prime 7 ∧ 7 ≤ 7 + 1 := ⟨by decide, editBench_b 7⟩
