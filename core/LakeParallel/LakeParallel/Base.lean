/-! Definitions shared by every module of the package. -/

namespace LakeParallel

inductive Shape where
  | circle (r : Nat)
  | rect (w h : Nat)
  | tri (a b c : Nat)
  deriving Repr, BEq, DecidableEq, Hashable, Inhabited

def Shape.size : Shape → Nat
  | .circle r => 3 * r * r
  | .rect w h => w * h
  | .tri a b c => a + b + c

def sumTo : Nat → Nat
  | 0 => 0
  | n + 1 => (n + 1) + sumTo n

theorem sumTo_le (n : Nat) : sumTo n ≤ n * n := by
  induction n with
  | zero => simp [sumTo]
  | succ n ih => simp only [sumTo]; grind

def shapes (k m : Nat) : List Shape :=
  (List.range m).map fun j =>
    if j % 3 == 0 then .circle (j + k) else if j % 3 == 1 then .rect j k else .tri j k (j + k)

end LakeParallel
