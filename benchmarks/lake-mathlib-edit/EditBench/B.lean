import EditBench.A
import Mathlib.Algebra.Group.Basic

theorem editBench_b (a : ℕ) : a ≤ a + 1 := editBench_a a a (Nat.le_refl a)
