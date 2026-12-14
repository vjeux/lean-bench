import App.Model

namespace App

theorem quad3_0 (x y : Nat) (h : x + 2 ≤ y) : quad x + 8 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct3_1 (a : Account) (h : a.balance = 11) : a.balance + 7 > 0 := by
  omega

theorem list3_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 3)).length = xs.length := by
  simp

theorem quad3_3 (x y : Nat) (h : x + 3 ≤ y) : quad x + 12 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct3_4 (a : Account) (h : a.balance = 6) : a.balance + 8 > 0 := by
  omega

theorem list3_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 5)).length = xs.length := by
  simp

theorem quad3_6 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct3_7 (a : Account) (h : a.balance = 7) : a.balance + 5 > 0 := by
  omega

theorem list3_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 3)).length = xs.length := by
  simp

theorem quad3_9 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

end App
