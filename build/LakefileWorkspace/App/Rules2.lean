import App.Model

namespace App

theorem quad2_0 (x y : Nat) (h : x + 8 ≤ y) : quad x + 32 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct2_1 (a : Account) (h : a.balance = 7) : a.balance + 5 > 0 := by
  omega

theorem list2_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 7)).length = xs.length := by
  simp

theorem quad2_3 (x y : Nat) (h : x + 3 ≤ y) : quad x + 12 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct2_4 (a : Account) (h : a.balance = 4) : a.balance + 6 > 0 := by
  omega

theorem list2_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 9)).length = xs.length := by
  simp

theorem quad2_6 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct2_7 (a : Account) (h : a.balance = 1) : a.balance + 3 > 0 := by
  omega

theorem list2_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 5)).length = xs.length := by
  simp

theorem quad2_9 (x y : Nat) (h : x + 8 ≤ y) : quad x + 32 ≤ quad y := by
  simp [quad_eq]; omega

end App
