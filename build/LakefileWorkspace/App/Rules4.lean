import App.Model

namespace App

theorem quad4_0 (x y : Nat) (h : x + 3 ≤ y) : quad x + 12 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct4_1 (a : Account) (h : a.balance = 5) : a.balance + 2 > 0 := by
  omega

theorem list4_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 2)).length = xs.length := by
  simp

theorem quad4_3 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct4_4 (a : Account) (h : a.balance = 3) : a.balance + 7 > 0 := by
  omega

theorem list4_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 3)).length = xs.length := by
  simp

theorem quad4_6 (x y : Nat) (h : x + 8 ≤ y) : quad x + 32 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct4_7 (a : Account) (h : a.balance = 11) : a.balance + 8 > 0 := by
  omega

theorem list4_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 7)).length = xs.length := by
  simp

theorem quad4_9 (x y : Nat) (h : x + 7 ≤ y) : quad x + 28 ≤ quad y := by
  simp [quad_eq]; omega

end App
