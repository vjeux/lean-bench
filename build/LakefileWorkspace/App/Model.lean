import Util

namespace App

def quad (n : Nat) : Nat := Util.double (Util.double n)

theorem quad_eq (n : Nat) : quad n = 4 * n := by
  simp [quad, Util.double]; omega

structure Account where
  id : Nat
  balance : Int
  limits : Util.Range
  deriving Repr, DecidableEq

def Account.ok (a : Account) : Bool := a.balance ≥ 0 && a.limits.lo ≤ a.limits.hi

end App
