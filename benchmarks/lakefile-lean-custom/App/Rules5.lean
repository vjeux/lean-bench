import App.Model

namespace App

theorem quad5_0 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct5_1 (a : Account) (h : a.balance = 7) : a.balance + 4 > 0 := by
  omega

theorem list5_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 2)).length = xs.length := by
  simp

theorem quad5_3 (x y : Nat) (h : x + 2 ≤ y) : quad x + 8 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct5_4 (a : Account) (h : a.balance = 4) : a.balance + 7 > 0 := by
  omega

theorem list5_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 6)).length = xs.length := by
  simp

theorem quad5_6 (x y : Nat) (h : x + 4 ≤ y) : quad x + 16 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct5_7 (a : Account) (h : a.balance = 1) : a.balance + 8 > 0 := by
  omega

theorem list5_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 5)).length = xs.length := by
  simp

theorem quad5_9 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

end App
